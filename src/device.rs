//! HID access, run on a background thread so the UI never blocks on report timing.

use crate::protocol::*;
use anyhow::{anyhow, bail, Result};
use hidapi::{HidApi, HidDevice};
use std::ffi::CString;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_millis(1000);

pub enum Request {
    Apply(Config),
    FactoryReset,
}

pub enum Event {
    Connected { firmware: Option<String>, config: Option<Config> },
    Disconnected,
    Applied(Result<(), String>),
    FactoryReset(Result<Option<Config>, String>),
}

pub struct DeviceHandle {
    tx: Sender<Request>,
    rx: Receiver<Event>,
}

impl DeviceHandle {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (req_tx, req_rx) = channel();
        let (ev_tx, ev_rx) = channel();
        thread::Builder::new()
            .name("op1-hid".into())
            .spawn(move || Worker::new(ev_tx, ctx).run(req_rx))
            .expect("spawn HID thread");
        DeviceHandle { tx: req_tx, rx: ev_rx }
    }

    pub fn send(&self, req: Request) {
        let _ = self.tx.send(req);
    }

    pub fn poll(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }
}

struct Worker {
    api: Option<HidApi>,
    device: Option<(HidDevice, CString)>,
    events: Sender<Event>,
    ctx: egui::Context,
}

impl Worker {
    fn new(events: Sender<Event>, ctx: egui::Context) -> Self {
        Worker { api: HidApi::new().ok(), device: None, events, ctx }
    }

    fn emit(&self, ev: Event) {
        let _ = self.events.send(ev);
        self.ctx.request_repaint();
    }

    fn run(mut self, requests: Receiver<Request>) {
        loop {
            self.check_connection();
            match requests.recv_timeout(POLL_INTERVAL) {
                Ok(req) => self.handle(req),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn handle(&mut self, req: Request) {
        match req {
            Request::Apply(cfg) => {
                let res = self.apply(&cfg).map_err(|e| e.to_string());
                self.emit(Event::Applied(res));
            }
            Request::FactoryReset => {
                let res = self.factory_reset().map_err(|e| e.to_string());
                self.emit(Event::FactoryReset(res));
            }
        }
    }

    /// Finds the vendor configuration collection, the one the original tool opens.
    fn find_path(&mut self) -> Option<CString> {
        let api = match self.api.as_mut() {
            Some(api) => api,
            None => {
                self.api = HidApi::new().ok();
                self.api.as_mut()?
            }
        };
        api.refresh_devices().ok()?;
        api.device_list()
            .find(|d| {
                d.vendor_id() == VID
                    && d.product_id() == PID
                    && d.usage_page() == USAGE_PAGE
                    && d.usage() == USAGE
            })
            .map(|d| d.path().to_owned())
    }

    fn check_connection(&mut self) {
        let path = self.find_path();
        match (&self.device, path) {
            (Some((_, cur)), Some(p)) if *cur == p => {}
            (Some(_), None) => {
                self.device = None;
                self.emit(Event::Disconnected);
            }
            (_, Some(p)) => {
                let Some(api) = self.api.as_ref() else { return };
                let Ok(dev) = api.open_path(&p) else { return };
                self.device = Some((dev, p));
                // The original waits 900 ms after arrival and retries reads up to 5 times.
                thread::sleep(Duration::from_millis(300));
                let firmware = retry(5, || self.firmware_version());
                let config = retry(5, || self.read_config());
                self.emit(Event::Connected { firmware, config });
            }
            (None, None) => {}
        }
    }

    fn dev(&self) -> Result<&HidDevice> {
        self.device.as_ref().map(|(d, _)| d).ok_or_else(|| anyhow!("mouse not connected"))
    }

    fn send_command(&self, cmd: u8) -> Result<()> {
        let dev = self.dev()?;
        let report = command_report(cmd);
        // Transient Windows HID errors are retried, as in the original.
        let mut last = None;
        for _ in 0..4 {
            match dev.send_feature_report(&report) {
                Ok(()) => return Ok(()),
                Err(e) => last = Some(e),
            }
            thread::sleep(Duration::from_millis(50));
        }
        Err(anyhow!("command 0x{cmd:02X} failed: {}", last.unwrap()))
    }

    /// Reads a report and waits while the device reports busy (status 3), up to ~1 s.
    fn get_report(&self, id: u8, len: usize) -> Result<Vec<u8>> {
        let dev = self.dev()?;
        let mut waited = 0;
        loop {
            let mut buf = vec![0u8; len];
            buf[0] = id;
            dev.get_feature_report(&mut buf)?;
            match buf[1] {
                STATUS_OK => return Ok(buf),
                STATUS_BUSY if waited < 1000 => {
                    thread::sleep(Duration::from_millis(100));
                    waited += 100;
                }
                s => bail!("device returned status 0x{s:02X}"),
            }
        }
    }

    fn firmware_version(&self) -> Result<String> {
        self.send_command(CMD_FIRMWARE_VERSION)?;
        thread::sleep(Duration::from_millis(50));
        let resp = self.get_report(CMD_REPORT_ID, CMD_REPORT_LEN)?;
        parse_firmware_version(&resp).ok_or_else(|| anyhow!("bad firmware response"))
    }

    fn read_config(&self) -> Result<Config> {
        self.send_command(CMD_READ_CONFIG)?;
        thread::sleep(Duration::from_millis(80));
        let resp = self.get_report(CFG_REPORT_ID, CFG_REPORT_LEN)?;
        Config::from_data(&resp[CFG_HEADER_LEN..]).ok_or_else(|| anyhow!("short config response"))
    }

    fn apply(&self, cfg: &Config) -> Result<()> {
        let dev = self.dev()?;
        let report = write_config_report(cfg);
        let mut last = anyhow!("no attempt made");
        for attempt in 0..3u64 {
            if let Err(e) = dev.send_feature_report(&report) {
                last = e.into();
                continue;
            }
            thread::sleep(Duration::from_millis(300 + attempt * 50));
            match self.get_report(CMD_REPORT_ID, CMD_REPORT_LEN) {
                Ok(_) => return Ok(()),
                Err(e) => last = e,
            }
        }
        Err(last.context("apply failed"))
    }

    fn factory_reset(&self) -> Result<Option<Config>> {
        self.send_command(CMD_FACTORY_RESET)?;
        thread::sleep(Duration::from_millis(1100));
        self.get_report(CMD_REPORT_ID, CMD_REPORT_LEN)?;
        Ok(retry(5, || self.read_config()))
    }
}

fn retry<T>(times: usize, mut f: impl FnMut() -> Result<T>) -> Option<T> {
    for _ in 0..times {
        if let Ok(v) = f() {
            return Some(v);
        }
        thread::sleep(Duration::from_millis(100));
    }
    None
}
