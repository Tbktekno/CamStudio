use std::{
    ffi::{c_void, CStr, CString},
    fs,
    io::Write,
    path::PathBuf,
    process::{Child, Command, Stdio},
    ptr::null_mut as nil,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
type P = *mut c_void;
type S = *const i8;
fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}
extern "C" {
    fn gtk_window_move(w: P, x: i32, y: i32);
    fn gtk_window_set_accept_focus(w: P, b: i32);
    fn gtk_widget_realize(w: P);
    fn gtk_widget_get_window(w: P) -> P;
    fn gdk_window_set_pass_through(w: P, b: i32);
    fn gtk_widget_destroy(w: P);
    fn gtk_init(a: P, b: P);
    fn gtk_main();
    fn gtk_main_quit();
    fn gtk_window_new(t: i32) -> P;
    fn gtk_window_set_title(w: P, s: S);
    fn gtk_window_set_keep_above(w: P, b: i32);
    fn gtk_window_present(w: P);
    fn gtk_container_set_border_width(w: P, n: u32);
    fn gtk_container_add(w: P, v: P);
    fn gtk_box_new(d: i32, g: i32) -> P;
    fn gtk_box_pack_start(w: P, v: P, e: i32, f: i32, p: u32);
    fn gtk_label_new(s: S) -> P;
    fn gtk_label_set_text(w: P, s: S);
    fn gtk_button_new_with_label(s: S) -> P;
    fn gtk_button_set_label(w: P, s: S);
    fn gtk_widget_set_name(w: P, s: S);
    fn gtk_widget_show_all(w: P);
    fn gtk_widget_hide(w: P);
    fn gtk_widget_set_sensitive(w: P, b: i32);
    fn gtk_widget_set_size_request(w: P, x: i32, y: i32);
    fn gtk_entry_new() -> P;
    fn gtk_entry_set_text(w: P, s: S);
    fn gtk_entry_get_text(w: P) -> S;
    fn gtk_combo_box_text_new() -> P;
    fn gtk_combo_box_text_append_text(w: P, s: S);
    fn gtk_combo_box_set_active(w: P, i: i32);
    fn gtk_combo_box_get_active(w: P) -> i32;
    fn gtk_notebook_new() -> P;
    fn gtk_notebook_append_page(w: P, v: P, l: P) -> i32;
    fn gtk_status_icon_new_from_icon_name(s: S) -> P;
    fn gtk_status_icon_set_from_icon_name(w: P, s: S);
    fn gtk_status_icon_set_tooltip_text(w: P, s: S);
    fn gtk_status_icon_is_embedded(w: P) -> i32;
    fn gtk_menu_new() -> P;
    fn gtk_menu_item_new_with_label(s: S) -> P;
    fn gtk_menu_shell_append(w: P, v: P);
    fn gtk_menu_popup_at_pointer(w: P, e: P);
    fn gtk_css_provider_new() -> P;
    fn gtk_css_provider_load_from_data(w: P, s: S, n: isize, e: P) -> i32;
    fn gtk_style_context_add_provider_for_screen(w: P, p: P, n: u32);
    fn gdk_screen_get_default() -> P;
    fn gdk_screen_width() -> i32;
    fn gdk_screen_height() -> i32;
    fn g_signal_connect_data(w: P, s: S, f: P, d: P, a: P, b: i32) -> u64;
    fn g_timeout_add(n: u32, f: extern "C" fn(P) -> i32, d: P) -> u32;
    fn XOpenDisplay(s: S) -> P;
    fn XQueryKeymap(d: P, k: *mut u8) -> i32;
    fn XKeysymToKeycode(d: P, s: u64) -> u8;
}
unsafe fn pack(w: P, v: P, e: i32) {
    gtk_box_pack_start(w, v, e, 1, 0)
}
unsafe fn label(s: &str) -> P {
    gtk_label_new(c(s).as_ptr())
}
unsafe fn signal(w: P, s: &str, f: P, i: usize) {
    g_signal_connect_data(w, c(s).as_ptr(), f, i as P, nil(), 0);
}
unsafe fn button(w: P, s: &str, i: usize) -> P {
    let b = gtk_button_new_with_label(c(s).as_ptr());
    signal(b, "clicked", click as P, i);
    pack(w, b, 1);
    b
}
struct Field {
    w: P,
    options: Vec<String>,
}
impl Field {
    unsafe fn value(&self) -> String {
        if self.options.is_empty() {
            CStr::from_ptr(gtk_entry_get_text(self.w))
                .to_string_lossy()
                .into_owned()
        } else {
            self.options[gtk_combo_box_get_active(self.w) as usize].clone()
        }
    }
}
struct App {
    main: P,
    mini: P,
    tray: P,
    menu: P,
    tabs: P,
    labels: Vec<P>,
    rec: Vec<P>,
    pause: Vec<P>,
    fields: Vec<Field>,
    config: PathBuf,
    job: Option<Child>,
    parts: Vec<PathBuf>,
    borders: Vec<P>,
    last: Option<PathBuf>,
    output: PathBuf,
    start: Instant,
    elapsed: Duration,
    msg: String,
    display: P,
    keys: [bool; 3],
    last_state: (bool, bool),
    test: u32,
}
static mut APP: *mut App = std::ptr::null_mut();
extern "C" fn click(_: P, id: P) {
    unsafe { dispatch(id as usize) }
}
extern "C" fn close(w: P, _: P, _: P) -> i32 {
    unsafe { dispatch(if w == (*APP).mini { 5 } else { 8 }) }
    1
}
extern "C" fn popup(_: P, _: u32, _: u32, _: P) {
    unsafe { gtk_menu_popup_at_pointer((*APP).menu, nil()) }
}
unsafe fn dispatch(id: usize) {
    let a = &mut *APP;
    if let Err(e) = a.action(id) {
        a.msg = e;
        gtk_window_present(a.main)
    }
}
fn stamp() -> String {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    format!(
        "{}-{}",
        Command::new("date")
            .arg("+%Y-%m-%d_%H-%M-%S")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or(t.as_secs().to_string()),
        t.subsec_millis()
    )
}
type ResultT = Result<(), String>;
fn err(e: std::io::Error) -> String {
    e.to_string()
}
fn verify(path: &std::path::Path, audio: bool) -> Result<String, String> {
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type,codec_name,width,height:format=duration",
            "-of",
            "default=nw=1",
        ])
        .arg(path)
        .output()
        .map_err(err)?;
    let data = String::from_utf8_lossy(&probe.stdout);
    let get = |key: &str| {
        data.lines()
            .find_map(|line| line.strip_prefix(key))
            .unwrap_or("")
    };
    let sec = get("duration=").parse::<f64>().unwrap_or_default();
    if !probe.status.success()
        || !data.contains("codec_type=video")
        || (audio && !data.contains("codec_type=audio"))
        || sec <= 0.0
        || !sec.is_finite()
    {
        return Err(format!(
            "Stream atau durasi tidak valid\n{data}\n{}",
            String::from_utf8_lossy(&probe.stderr)
        ));
    }
    let check = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-xerror", "-i"])
        .arg(path)
        .args([
            "-map",
            "0:v:0",
            "-frames:v",
            "1",
            "-vf",
            "scale=16:16",
            "-pix_fmt",
            "gray",
            "-f",
            "rawvideo",
            "-",
        ])
        .output()
        .map_err(err)?;
    if !check.status.success() || check.stdout.len() != 256 {
        return Err(format!(
            "Frame pertama gagal dibaca. {}",
            String::from_utf8_lossy(&check.stderr)
        ));
    }
    Ok(format!(
        "{}×{} • {} • {sec:.1} dtk",
        get("width="),
        get("height="),
        get("codec_name=")
    ))
}
impl App {
    fn v(&self, i: usize) -> String {
        unsafe { self.fields[i].value() }
    }
    fn yes(&self, i: usize) -> bool {
        self.v(i) == "Ya"
    }
    fn num(&self, i: usize, max: u32) -> Result<u32, String> {
        self.v(i)
            .parse::<u32>()
            .ok()
            .filter(|n| *n <= max)
            .ok_or(format!("Masukkan angka 0–{max} pada kolom {}", i + 1))
    }
    fn save(&self) -> ResultT {
        fs::write(
            &self.config,
            (0..self.fields.len())
                .map(|i| self.v(i))
                .collect::<Vec<_>>()
                .join("\n"),
        )
        .map_err(err)
    }
    fn region(&self) -> Result<[u32; 8], String> {
        if std::env::var("XDG_SESSION_TYPE").unwrap_or_default() == "wayland" {
            return Err("Pilih sesi X11 saat login".into());
        }
        let (sw, sh) = unsafe { (gdk_screen_width() as u32, gdk_screen_height() as u32) };
        let (x, y, w, h) = if self.v(0) == "Area" {
            (
                self.num(1, sw)?,
                self.num(2, sh)?,
                self.num(3, sw)?,
                self.num(4, sh)?,
            )
        } else {
            (0, 0, sw, sh)
        };
        if w < 16 || h < 16 || x + w > sw || y + h > sh {
            return Err("Area di luar layar atau terlalu kecil".into());
        }

        let (w, h) = (w & !1, h & !1);
        // Reserve only the sides where the X11 screen has no room outside.
        let inset = |space: u32| if self.yes(31) && space < 2 { 2 } else { 0 };
        Ok([
            x,
            y,
            w,
            h,
            inset(x),
            inset(sw - x - w),
            inset(y),
            inset(sh - y - h),
        ])
    }
    fn show_border(&mut self) -> ResultT {
        if !self.yes(31) {
            return Ok(());
        }
        let [x, y, w, h, l, r, t, b] = self.region()?.map(|n| n as i32);
        let (left, right, top, bottom) = (x + l - 2, x + w - r, y + t - 2, y + h - b);
        for (px, py, width, height) in [
            (left, top, right - left + 2, 2),
            (left, bottom, right - left + 2, 2),
            (left, top, 2, bottom - top + 2),
            (right, top, 2, bottom - top + 2),
        ] {
            unsafe {
                let bar = gtk_window_new(1);
                gtk_widget_set_name(bar, c("marker").as_ptr());
                gtk_window_set_accept_focus(bar, 0);
                gtk_window_set_keep_above(bar, 1);
                gtk_widget_set_size_request(bar, width, height);
                gtk_window_move(bar, px, py);
                gtk_widget_realize(bar);
                gdk_window_set_pass_through(gtk_widget_get_window(bar), 1);
                gtk_widget_show_all(bar);
                self.borders.push(bar);
            }
        }
        Ok(())
    }
    fn capture(&self, photo: bool) -> Result<Command, String> {
        let [x, y, w, h, mut l, mut r, mut t, mut b] = self.region()?;
        if photo && self.job.is_none() {
            (l, r, t, b) = (0, 0, 0, 0);
        }
        let (x, y) = (x + l, y + t);
        let restore = if l + r + t + b > 0 {
            format!(
                "pad={w}:{h}:{l}:{t},fillborders=left={l}:right={r}:top={t}:bottom={b}:mode=smear"
            )
        } else {
            "null".into()
        };
        let mut cmd = Command::new("ffmpeg");
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-n",
            "-thread_queue_size",
            "16",
            "-f",
            "x11grab",
            "-draw_mouse",
            if self.yes(5) { "1" } else { "0" },
            "-framerate",
            &self.v(6),
            "-video_size",
            &format!("{}x{}", w - l - r, h - t - b),
            "-i",
            &format!(
                "{}+{x},{y}",
                std::env::var("DISPLAY").map_err(|_| "X11 tidak tersedia")?
            ),
        ]);
        if photo {
            cmd.args(["-vf", &restore, "-frames:v", "1", "-threads", "1"]);
            return Ok(cmd);
        }
        let mut audio = vec![];
        for (i, j) in [(13, 14), (15, 16)] {
            if self.yes(i) {
                let mut source = self.v(j);
                if source == "auto" {
                    source = if i == 13 {
                        let out = Command::new("pactl")
                            .arg("get-default-sink")
                            .output()
                            .map_err(err)?;
                        format!("{}.monitor", String::from_utf8_lossy(&out.stdout).trim())
                    } else {
                        "default".into()
                    }
                }
                cmd.args(["-thread_queue_size", "512", "-f", "pulse", "-i", &source]);
                audio.push(self.num(if i == 13 { 17 } else { 18 }, 300)?);
            }
        }
        let mut filter = format!("[0:v]{restore}[screen];");
        for (i, gain) in audio.iter().enumerate() {
            filter += &format!("[{}:a]volume={gain}/100[a{i}];", i + 1)
        }
        if audio.len() == 2 {
            filter += "[a0][a1]amix=inputs=2:normalize=0:duration=shortest[m];"
        }
        let mut video = "screen".to_string();
        if self.yes(20) {
            cmd.args(["-f", "v4l2", "-i", &self.v(21)]);
            filter += &format!(
                "[{}:v]scale={}:-2[cam];[screen][cam]overlay={}[over];",
                audio.len() + 1,
                self.v(22),
                match self.v(23).as_str() {
                    "Kiri atas" => "12:12",
                    "Kanan atas" => "W-w-12:12",
                    "Kiri bawah" => "12:H-h-12",
                    _ => "W-w-12:H-h-12",
                }
            );
            video = "over".into()
        }
        filter += &format!(
            "[{video}]scale={}:{}:flags=bicubic,format=yuv420p[v]",
            if self.v(11) == "Asli" {
                "iw".into()
            } else {
                self.v(11)
            },
            "-2"
        );
        cmd.args(["-filter_complex", &filter, "-map", "[v]"]);
        if !audio.is_empty() {
            cmd.args([
                "-map",
                if audio.len() == 2 { "[m]" } else { "[a0]" },
                "-c:a",
                "aac",
                "-b:a",
                &self.v(19),
                "-ar",
                "48000",
            ]);
        }
        let codec = self.v(8);
        cmd.args(["-c:v", &codec]);
        if codec.ends_with("nvenc") {
            cmd.args(["-cq", &self.v(9), "-b:v", "0"]);
        } else {
            cmd.args(["-crf", &self.v(9), "-preset", &self.v(10)]);
        }
        cmd.args(["-fps_mode", "cfr", "-r", &self.v(6), "-g", &self.v(12)]);
        Ok(cmd)
    }
    fn elapsed(&self) -> Duration {
        self.elapsed
            + if self.job.is_some() {
                self.start.elapsed()
            } else {
                Duration::ZERO
            }
    }
    fn begin(&mut self) -> ResultT {
        let mut cmd = self.capture(false)?;
        let work = self
            .output
            .parent()
            .unwrap()
            .join(".camstudio")
            .join(self.output.file_stem().unwrap());
        fs::create_dir_all(&work).map_err(err)?;
        let path = work.join(format!("part{}.mkv", self.parts.len()));
        let log = fs::File::create(self.config.with_extension("log")).map_err(err)?;
        self.job = Some(
            cmd.arg(&path)
                .stdin(Stdio::piped())
                .stderr(log)
                .spawn()
                .map_err(err)?,
        );
        self.parts.push(path);
        self.start = Instant::now();
        self.show_border()?;
        self.msg.clear();
        Ok(())
    }
    fn halt(&mut self) -> ResultT {
        for bar in self.borders.drain(..) {
            unsafe { gtk_widget_destroy(bar) }
        }
        self.elapsed = self.elapsed();
        if let Some(mut p) = self.job.take() {
            if let Some(mut input) = p.stdin.take() {
                let _ = input.write_all(b"q\n");
            }
            if !p.wait().map_err(err)?.success() {
                self.parts.pop();
                return Err("FFmpeg gagal • lihat log di tab Umum".into());
            }
        }
        Ok(())
    }
    fn finish(&mut self) -> ResultT {
        let status = self.halt();
        if self.parts.is_empty() {
            return status;
        }
        let parts = std::mem::take(&mut self.parts);
        let work = parts[0].parent().unwrap().to_owned();
        let list = work.join("list.txt");
        let tmp = work.join(format!("hasil.{}", self.v(7)));
        fs::write(
            &list,
            parts
                .iter()
                .map(|p| format!("file '{}'\n", p.file_name().unwrap().to_string_lossy()))
                .collect::<String>(),
        )
        .map_err(err)?;
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-v", "error", "-n", "-f", "concat", "-safe", "0", "-i"])
            .arg(&list)
            .args([
                "-map",
                "0:v:0",
                "-map",
                "0:a?",
                "-c",
                "copy",
                "-avoid_negative_ts",
                "make_zero",
            ]);
        if self.v(7) == "mp4" {
            cmd.args([
                "-movflags",
                "+faststart",
                "-tag:v",
                if self.v(8).contains("265") || self.v(8).contains("hevc") {
                    "hvc1"
                } else {
                    "avc1"
                },
            ]);
        }
        let result = cmd.arg(&tmp).output().map_err(err)?;
        if !result.status.success() {
            let _ = fs::write(self.config.with_extension("log"), result.stderr);
            return Err("Gagal menggabungkan • segmen MKV disimpan".into());
        }
        let info = verify(&tmp, self.yes(13) || self.yes(15)).map_err(|e| {
            let _ = fs::write(self.config.with_extension("log"), e);
            "Video gagal diverifikasi • cek log dan .camstudio".to_string()
        })?;
        if self.output.exists() {
            return Err("Nama sudah dipakai • cek .camstudio".into());
        }
        fs::rename(&tmp, &self.output).map_err(err)?;
        self.last = Some(self.output.clone());
        for p in parts {
            let _ = fs::remove_file(p);
        }
        let _ = fs::remove_file(list);
        let _ = fs::remove_dir(work);
        self.msg = format!("Tersimpan • {info}");
        status
    }
    unsafe fn action(&mut self, id: usize) -> ResultT {
        let dir = PathBuf::from(self.v(24));
        match id {
            0 if self.parts.is_empty() => {
                if !dir.is_absolute() {
                    return Err("Gunakan lokasi folder absolut".into());
                }
                self.num(25, 86400)?;
                self.save()?;
                fs::create_dir_all(&dir).map_err(err)?;
                self.elapsed = Duration::ZERO;
                self.output = dir.join(format!("CamStudio-{}.{}", stamp(), self.v(7)));
                self.begin()?;
                if self.yes(26) {
                    self.action(4)?
                }
            }
            0 => self.finish()?,
            1 if !self.parts.is_empty() => {
                if self.job.is_some() {
                    self.halt()?
                } else {
                    self.begin()?
                }
            }
            2 => {
                fs::create_dir_all(&dir).map_err(err)?;
                let res = self
                    .capture(true)?
                    .arg(dir.join(format!("Foto-{}.{}", stamp(), self.v(27))))
                    .output()
                    .map_err(err)?;
                if !res.status.success() {
                    let _ = fs::write(self.config.with_extension("log"), res.stderr);
                    return Err("Screenshot gagal • lihat log".into());
                }
                self.msg = "Screenshot tersimpan".into()
            }
            11 => {
                let path = self
                    .last
                    .as_ref()
                    .ok_or("Belum ada video terverifikasi dalam sesi ini")?;
                Command::new("xdg-open").arg(path).spawn().map_err(err)?;
            }
            3 => {
                fs::create_dir_all(&dir).map_err(err)?;
                Command::new("xdg-open").arg(dir).spawn().map_err(err)?;
            }
            4 => {
                gtk_widget_hide(self.main);
                gtk_window_present(self.mini)
            }
            5 => {
                gtk_widget_hide(self.mini);
                gtk_window_present(self.main)
            }
            6 => {
                self.save()?;
                self.finish()?;
                gtk_main_quit()
            }
            7 => {
                self.save()?;
                self.msg = format!(
                    "Tersimpan • {} rekam · {} jeda · {} foto",
                    self.v(28),
                    self.v(29),
                    self.v(30)
                )
            }
            8 => {
                if gtk_status_icon_is_embedded(self.tray) != 0 {
                    gtk_widget_hide(self.main);
                    gtk_widget_hide(self.mini)
                } else if self.parts.is_empty() {
                    self.action(6)?
                } else {
                    self.action(4)?
                }
            }
            10 if self.parts.is_empty() => {
                gtk_widget_hide(self.main);
                let result = Command::new("slop").args(["-f", "%x %y %w %h"]).output();
                gtk_window_present(self.main);
                let result = result.map_err(|_| "Pasang paket slop untuk memilih area")?;
                if result.status.success() {
                    let data = String::from_utf8_lossy(&result.stdout);
                    for (i, n) in data.split_whitespace().take(4).enumerate() {
                        gtk_entry_set_text(self.fields[i + 1].w, c(n).as_ptr())
                    }
                    gtk_combo_box_set_active(self.fields[0].w, 1);
                }
            }
            9 => {
                Command::new("xdg-open")
                    .arg(self.config.with_extension("log"))
                    .spawn()
                    .map_err(err)?;
            }
            _ => (),
        }
        Ok(())
    }
}
extern "C" fn tick(_: P) -> i32 {
    unsafe {
        let a = &mut *APP;
        if a.test > 0 {
            a.test += 1;
            match a.test {
                4 | 75 => dispatch(0),
                28 | 40 => dispatch(1),
                55 => dispatch(2),
                85 => dispatch(6),
                _ => (),
            }
        }
        let a = &mut *APP;
        if !a.display.is_null() {
            let mut keys = [0; 32];
            XQueryKeymap(a.display, keys.as_mut_ptr());
            for i in 0..3 {
                let k = a.v(28 + i);
                let n = k.trim_start_matches('F').parse::<u64>().unwrap_or(0);
                let code = XKeysymToKeycode(a.display, 0xffbd + n) as usize;
                let down = n > 0 && keys[code / 8] & (1 << (code % 8)) != 0;
                let fire = down && !a.keys[i];
                a.keys[i] = down;
                if fire {
                    dispatch(i);
                    break;
                }
            }
        }
        let a = &mut *APP;
        let limit = a.num(25, 86400).unwrap_or(0) as u64;
        if a.job
            .as_mut()
            .is_some_and(|p| p.try_wait().ok().flatten().is_some())
            || (!a.parts.is_empty() && limit > 0 && a.elapsed().as_secs() >= limit)
        {
            dispatch(0)
        }
        let a = &mut *APP;
        let active = !a.parts.is_empty();
        let running = a.job.is_some();
        let t = if active { a.elapsed().as_secs() } else { 0 };
        let size = a
            .parts
            .iter()
            .filter_map(|p| p.metadata().ok())
            .map(|m| m.len())
            .sum::<u64>();
        let s = format!(
            "{}   {:02}:{:02}:{:02}   ·   {:.1} MB",
            if running {
                "REC"
            } else if active {
                "JEDA"
            } else {
                "SIAP"
            },
            t / 3600,
            t / 60 % 60,
            t % 60,
            size as f64 / 1e6
        );
        for &w in &a.labels[..2] {
            gtk_label_set_text(w, c(&s).as_ptr());
        }
        gtk_label_set_text(
            a.labels[2],
            c(&a.msg.chars().take(58).collect::<String>()).as_ptr(),
        );
        gtk_status_icon_set_tooltip_text(a.tray, c(&s).as_ptr());
        if a.last_state != (active, running) {
            a.last_state = (active, running);
            gtk_status_icon_set_from_icon_name(
                a.tray,
                c(if running {
                    "media-record"
                } else if active {
                    "media-playback-pause"
                } else {
                    "video-display"
                })
                .as_ptr(),
            );
        }
        gtk_widget_set_sensitive(a.tabs, (!active) as i32);
        for &w in &a.rec {
            gtk_button_set_label(w, c(if active { "■  Stop" } else { "●  REC" }).as_ptr())
        }
        for &w in &a.pause {
            gtk_widget_set_sensitive(w, active as i32);
            gtk_button_set_label(
                w,
                c(if running || !active {
                    "Ⅱ  Jeda"
                } else {
                    "▶  Lanjut"
                })
                .as_ptr(),
            )
        }
        1
    }
}
fn recover(input: PathBuf) -> ResultT {
    if !input.is_file() {
        return Err("Berkas tidak ditemukan".into());
    }
    let output = input.with_file_name(format!("CamStudio-pulih-{}.mp4", stamp()));
    let tmp = output.with_extension("tmp");
    let status = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "warning", "-n", "-i"])
        .arg(&input)
        .args([
            "-map",
            "0:v:0",
            "-map",
            "0:a:0?",
            "-vf",
            "pad=ceil(iw/2)*2:ceil(ih/2)*2",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-preset",
            "veryfast",
            "-crf",
            "18",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
            "-f",
            "mp4",
        ])
        .arg(&tmp)
        .status()
        .map_err(err)?;
    if !status.success() {
        return Err("FFmpeg gagal membaca atau mengonversi rekaman. Berkas asli tetap utuh.".into());
    }
    let info = verify(&tmp, false)?;
    if output.exists() {
        return Err("Nama hasil sudah ada".into());
    }
    fs::rename(tmp, &output).map_err(err)?;
    println!("{} • {info}", output.display());
    Ok(())
}
fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--recover")) {
        let result = std::env::args_os()
            .nth(2)
            .ok_or_else(|| "Gunakan camstudio --recover BERKAS".to_string())
            .and_then(|p| recover(p.into()));
        if let Err(e) = result {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    unsafe {
        std::env::set_var("GDK_SCALE", "1");
        gtk_init(nil(), nil());
        let css = gtk_css_provider_new();
        gtk_css_provider_load_from_data(css,c("window#marker {background:#00ff66;min-width:0;min-height:0;border:none;box-shadow:none;} window {background:#141923;color:#edf3ff;} label {color:#e2e8f5;} menu, menuitem, treeview, notebook stack, entry, button, notebook, notebook header, combobox button {background:#212937;color:#edf3ff;border-color:#354054;box-shadow:none;text-shadow:none;} button {padding:7px 12px;border-radius:7px;} menuitem:hover, button:hover {background:#394962;} button:disabled label {color:#8792a2;} #rec {background:#d92e48;border-color:#ff5667;font-weight:bold;} #clock {font: bold 16px monospace;color:#7be2d0;} #brand {font:bold 19px sans-serif;} notebook tab:checked {box-shadow:inset 0 -3px #73dfca;} notebook tab {padding:6px;}").as_ptr(),-1,nil());
        gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), css, 800);
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        let config = home.join(".config/camstudio/settings");
        fs::create_dir_all(config.parent().unwrap()).expect("Folder konfigurasi");
        let saved = fs::read_to_string(&config).unwrap_or_default();
        let mut a = Box::new(App {
            main: gtk_window_new(0),
            mini: gtk_window_new(0),
            tray: gtk_status_icon_new_from_icon_name(c("video-display").as_ptr()),
            menu: gtk_menu_new(),
            tabs: gtk_notebook_new(),
            labels: vec![],
            rec: vec![],
            pause: vec![],
            fields: vec![],
            config,
            job: None,
            parts: vec![],
            borders: vec![],
            last: None,
            output: PathBuf::new(),
            start: Instant::now(),
            elapsed: Duration::ZERO,
            msg: "F12 rekam   ·   F11 jeda   ·   F10 foto".into(),
            display: XOpenDisplay(std::ptr::null()),
            keys: [false; 3],
            last_state: (false, false),
            test: if std::env::args().any(|s| s == "--test-record") {
                1
            } else {
                0
            },
        });
        for w in [a.main, a.mini] {
            let mini = w == a.mini;
            gtk_window_set_title(
                w,
                c(if mini {
                    "CamStudio Mini"
                } else {
                    "CamStudio   •   Perekam layar"
                })
                .as_ptr(),
            );
            gtk_window_set_keep_above(w, mini as i32);
            signal(w, "delete-event", close as P, 0);
            let root = gtk_box_new(1, 14);
            gtk_container_add(w, root);
            gtk_container_set_border_width(root, if mini { 6 } else { 18 });
            let bar = gtk_box_new(0, 8);
            pack(root, bar, 0);
            if !mini {
                let name = label("CamStudio");
                gtk_widget_set_name(name, c("brand").as_ptr());
                pack(bar, name, 0)
            }
            let l = label("");
            gtk_widget_set_name(l, c("clock").as_ptr());
            pack(bar, l, 1);
            a.labels.push(l);
            let rec = button(bar, "●  REC", 0);
            gtk_widget_set_name(rec, c("rec").as_ptr());
            a.rec.push(rec);
            a.pause.push(button(bar, "Ⅱ  Jeda", 1));
            button(bar, "Foto", 2);
            button(
                bar,
                if mini { "Buka" } else { "Mini" },
                if mini { 5 } else { 4 },
            );
            if !mini {
                pack(root, a.tabs, 1);
                let bottom = gtk_box_new(0, 8);
                pack(root, bottom, 0);
                let msg = label("");
                pack(bottom, msg, 1);
                a.labels.push(msg);
                button(bottom, "Putar", 11);
                button(bottom, "Folder", 3);
                button(bottom, "Simpan", 7);
                button(bottom, "Keluar", 6);
            }
        }
        a.labels.swap(1, 2);
        let folder = home.join("Videos/CamStudio");
        let key = "F12|F11|F10|F9|F8|F7|F6|F5|Mati";
        let yn = "Ya|Tidak";
        for (title, rows) in [
            (
                "Layar",
                vec![
                    ("Mode", "Layar penuh", "Layar penuh|Area"),
                    ("Posisi X", "0", ""),
                    ("Posisi Y", "0", ""),
                    ("Lebar (px)", "960", ""),
                    ("Tinggi (px)", "540", ""),
                    ("Tampilkan kursor", "Ya", yn),
                ],
            ),
            (
                "Video",
                vec![
                    ("Frame per detik", "30", "10|15|24|25|30|50|60|90|120"),
                    ("Format", "mp4", "mp4|mkv"),
                    (
                        "Encoder",
                        "libx264",
                        "libx264|libx265|h264_nvenc|hevc_nvenc",
                    ),
                    (
                        "CRF / CQ • kecil lebih tajam",
                        "23",
                        "14|16|18|20|22|23|25|28|32|36",
                    ),
                    (
                        "Preset CPU",
                        "ultrafast",
                        "ultrafast|superfast|veryfast|faster|fast|medium|slow",
                    ),
                    (
                        "Lebar hasil • rasio tetap",
                        "Asli",
                        "Asli|640|854|1280|1920|2560|3840",
                    ),
                    ("Interval keyframe", "60", "15|30|60|120|240"),
                ],
            ),
            (
                "Audio",
                vec![
                    ("Suara sistem", "Tidak", yn),
                    ("Sumber monitor", "auto", ""),
                    ("Mikrofon", "Tidak", yn),
                    ("Sumber mikrofon", "auto", ""),
                    ("Volume sistem (%)", "100", ""),
                    ("Volume mikrofon (%)", "100", ""),
                    ("AAC • 48 kHz", "192k", "64k|96k|128k|160k|192k|256k|320k"),
                ],
            ),
            (
                "Webcam",
                vec![
                    ("Overlay kamera", "Tidak", yn),
                    ("Perangkat", "/dev/video0", ""),
                    ("Lebar (px)", "320", "160|240|320|480|640"),
                    (
                        "Posisi",
                        "Kanan bawah",
                        "Kanan bawah|Kiri bawah|Kanan atas|Kiri atas",
                    ),
                ],
            ),
            (
                "Umum",
                vec![
                    ("Folder hasil", folder.to_str().unwrap(), ""),
                    ("Stop otomatis • detik (0 = mati)", "0", ""),
                    ("Buka mini saat merekam", "Tidak", yn),
                    ("Format foto", "png", "png|jpg|bmp"),
                    ("Rekam / berhenti", "F12", key),
                    ("Jeda / lanjut", "F11", key),
                    ("Screenshot", "F10", key),
                    ("Garis hijau saat merekam", "Ya", yn),
                ],
            ),
        ] {
            let page = gtk_box_new(1, 7);
            gtk_container_set_border_width(page, 14);
            gtk_notebook_append_page(a.tabs, page, label(title));
            for (name, default, choices) in rows {
                let row = gtk_box_new(0, 12);
                pack(page, row, 0);
                let l = label(name);
                gtk_widget_set_size_request(l, 240, -1);
                pack(row, l, 0);
                let val = saved.lines().nth(a.fields.len()).unwrap_or(default);
                let mut options = vec![];
                let w = if choices.is_empty() {
                    let w = gtk_entry_new();
                    gtk_entry_set_text(w, c(val).as_ptr());
                    w
                } else {
                    let w = gtk_combo_box_text_new();
                    for item in choices.split('|') {
                        options.push(item.to_owned());
                        gtk_combo_box_text_append_text(w, c(item).as_ptr());
                    }
                    gtk_combo_box_set_active(
                        w,
                        options.iter().position(|s| s == val).unwrap_or(0) as i32,
                    );
                    w
                };
                pack(row, w, 1);
                a.fields.push(Field { w, options });
            }
            if title == "Layar" {
                button(page, "Pilih area dengan mouse", 10);
            }
            if title == "Umum" {
                button(page, "Buka log FFmpeg", 9);
            }
        }
        for (id, s) in [
            (5, "Tampilkan CamStudio"),
            (4, "Panel mini"),
            (0, "Rekam / Stop"),
            (1, "Jeda / Lanjut"),
            (2, "Screenshot"),
            (3, "Folder hasil"),
            (6, "Keluar"),
        ] {
            let item = gtk_menu_item_new_with_label(c(s).as_ptr());
            signal(item, "activate", click as P, id);
            gtk_menu_shell_append(a.menu, item);
        }

        a.msg = format!(
            "{} rekam   ·   {} jeda   ·   {} foto",
            a.v(28),
            a.v(29),
            a.v(30)
        );
        gtk_widget_show_all(a.menu);
        signal(a.tray, "activate", click as P, 5);
        signal(a.tray, "popup-menu", popup as P, 0);
        gtk_widget_show_all(a.mini);
        gtk_widget_hide(a.mini);
        gtk_widget_show_all(a.main);
        APP = &mut *a;
        g_timeout_add(100, tick, nil());
        gtk_main();
    }
}
