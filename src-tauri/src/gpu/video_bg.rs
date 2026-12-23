use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Condvar, Mutex,
};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Media::MediaFoundation::{
    MFCreateAttributes, MFCreateMediaType, MFCreateSourceReaderFromURL, MFStartup, MFVideoFormat_RGB32,
    MFMediaType_Video, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE,
    MF_MT_SUBTYPE, MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, MF_SOURCE_READERF_ENDOFSTREAM,
    MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_VERSION,
    IMFSourceReader,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

pub struct SharedVideoFrame {
    pub width: u32,
    pub height: u32,
    pub generation: u64,
    pub source_rev: u64,
    pub bgra: Vec<u8>,
}

struct ControlState {
    desired_path: Option<PathBuf>,
    paused: bool,
    stop: bool,
    revision: u64,
}

pub struct VideoBgDecoder {
    ctrl: Arc<(Mutex<ControlState>, Condvar)>,
    frame_lock: Arc<Mutex<SharedVideoFrame>>,
    pub is_playing: Arc<AtomicBool>,
    pub frame_seq: Arc<AtomicU64>,
    pub failed_rev: Arc<AtomicU64>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl VideoBgDecoder {
    pub fn new() -> Self {
        let ctrl = Arc::new((
            Mutex::new(ControlState {
                desired_path: None,
                paused: false,
                stop: false,
                revision: 0,
            }),
            Condvar::new(),
        ));
        let frame_lock = Arc::new(Mutex::new(SharedVideoFrame {
            width: 0,
            height: 0,
            generation: 0,
            source_rev: 0,
            bgra: Vec::new(),
        }));
        Self {
            ctrl,
            frame_lock,
            is_playing: Arc::new(AtomicBool::new(false)),
            frame_seq: Arc::new(AtomicU64::new(0)),
            failed_rev: Arc::new(AtomicU64::new(0)),
            thread: Mutex::new(None),
        }
    }

    fn ensure_worker_started(&self) {
        if let Ok(mut guard) = self.thread.lock() {
            if guard.is_none() {
                unsafe {
                    let _ = MFStartup(MF_VERSION, 0);
                }
                let ctrl_w = Arc::clone(&self.ctrl);
                let frame_w = Arc::clone(&self.frame_lock);
                let play_w = Arc::clone(&self.is_playing);
                let seq_w = Arc::clone(&self.frame_seq);
                let fail_w = Arc::clone(&self.failed_rev);
                *guard = Some(std::thread::spawn(move || {
                    unsafe {
                        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                    }
                    decoder_loop(ctrl_w, frame_w, play_w, seq_w, fail_w);
                    unsafe {
                        CoUninitialize();
                    }
                }));
            }
        }
    }

    pub fn has_source(&self) -> bool {
        let (lock, _) = &*self.ctrl;
        lock.lock().map(|g| g.desired_path.is_some()).unwrap_or(false)
    }

    pub fn set_source(&self, path: Option<PathBuf>) {
        if path.is_some() {
            self.ensure_worker_started();
        }
        let (lock, cv) = &*self.ctrl;
        if let Ok(mut g) = lock.lock() {
            if g.desired_path != path {
                self.is_playing.store(false, Ordering::Relaxed);
                g.desired_path = path;
                g.revision = g.revision.wrapping_add(1);
                let new_rev = g.revision;
                // Invalidate any buffered frame from the previous video immediately so
                // switching to a photo or another video can never be overwritten by stale frames.
                if let Ok(mut dst) = self.frame_lock.lock() {
                    dst.width = 0;
                    dst.height = 0;
                    dst.source_rev = new_rev;
                    dst.bgra.clear();
                    let next_gen = self.frame_seq.fetch_add(1, Ordering::Relaxed) + 1;
                    dst.generation = next_gen;
                }
                cv.notify_all();
            }
        }
    }

    pub fn take_decode_failed(&self, seen_rev: &mut u64) -> bool {
        let cur = self.failed_rev.load(Ordering::Relaxed);
        if cur > *seen_rev {
            *seen_rev = cur;
            true
        } else {
            false
        }
    }

    pub fn set_paused(&self, paused: bool) {
        let (lock, cv) = &*self.ctrl;
        if let Ok(mut g) = lock.lock() {
            if g.paused != paused {
                g.paused = paused;
                cv.notify_all();
            }
        }
    }

    pub fn read_latest_if_newer<F: FnMut(u32, u32, &[u8])>(&self, last_seen: &mut u64, mut f: F) {
        let cur_rev = {
            let (lock, _) = &*self.ctrl;
            let Ok(g) = lock.lock() else {
                return;
            };
            if g.desired_path.is_none() {
                return;
            }
            g.revision
        };
        let cur_seq = self.frame_seq.load(Ordering::Relaxed);
        if cur_seq == *last_seen {
            return;
        }
        if let Ok(guard) = self.frame_lock.lock() {
            if guard.source_rev == cur_rev
                && guard.generation != *last_seen
                && guard.width > 0
                && guard.height > 0
            {
                f(guard.width, guard.height, &guard.bgra);
                *last_seen = guard.generation;
            }
        }
    }
}

impl Drop for VideoBgDecoder {
    fn drop(&mut self) {
        let (lock, cv) = &*self.ctrl;
        if let Ok(mut g) = lock.lock() {
            g.stop = true;
            g.desired_path = None;
            cv.notify_all();
        }
        if let Ok(mut guard) = self.thread.lock() {
            if let Some(t) = guard.take() {
                let _ = t.join();
            }
        }
    }
}

fn open_video_reader(path: &Path) -> Option<(IMFSourceReader, u32, u32, i32, Duration)> {
    unsafe {
        let mut attrs = None;
        let _ = MFCreateAttributes(&mut attrs, 2);
        if let Some(a) = attrs.as_ref() {
            let _ = a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1);
            let _ = a.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1);
        }
        let h_path = HSTRING::from(path.as_os_str());
        let reader = MFCreateSourceReaderFromURL(&h_path, attrs.as_ref()).ok()?;
        let _ = reader.SetStreamSelection(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, true);

        let media_type = MFCreateMediaType().ok()?;
        media_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).ok()?;
        media_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).ok()?;
        reader
            .SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, None, &media_type)
            .ok()?;

        let out_mt = reader
            .GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32)
            .ok()?;
        let packed_size = out_mt.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or((1920u64 << 32) | 1080);
        let width = ((packed_size >> 32) as u32).max(1);
        let height = ((packed_size & 0xFFFF_FFFF) as u32).max(1);

        let raw_stride = out_mt
            .GetUINT32(&MF_MT_DEFAULT_STRIDE)
            .map(|u| u as i32)
            .unwrap_or((width * 4) as i32);
        let stride = if raw_stride == 0 {
            (width * 4) as i32
        } else {
            raw_stride
        };

        let fps_packed = out_mt.GetUINT64(&MF_MT_FRAME_RATE).unwrap_or((30u64 << 32) | 1);
        let num = ((fps_packed >> 32) as u32).max(1);
        let den = ((fps_packed & 0xFFFF_FFFF) as u32).max(1);
        let fps = (num as f64 / den as f64).clamp(10.0, 60.0);
        let frame_dur = Duration::from_secs_f64(1.0 / fps);

        Some((reader, width, height, stride, frame_dur))
    }
}

fn decoder_loop(
    ctrl: Arc<(Mutex<ControlState>, Condvar)>,
    frame_lock: Arc<Mutex<SharedVideoFrame>>,
    is_playing: Arc<AtomicBool>,
    frame_seq: Arc<AtomicU64>,
    failed_rev: Arc<AtomicU64>,
) {
    let mut reader_state: Option<(IMFSourceReader, u32, u32, i32, Duration)> = None;
    let mut loaded_rev: u64 = u64::MAX;
    let mut loaded_path: Option<PathBuf> = None;
    let mut scratch: Vec<u8> = Vec::new();
    let mut next_tick = Instant::now();

    loop {
        let (path_opt, paused, stop, rev) = {
            let (lock, cv) = &*ctrl;
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            while !g.stop && (g.paused || g.desired_path.is_none()) {
                is_playing.store(false, Ordering::Relaxed);
                if g.desired_path.is_none() {
                    reader_state = None;
                    loaded_path = None;
                }
                g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            (g.desired_path.clone(), g.paused, g.stop, g.revision)
        };
        if stop {
            break;
        }
        if paused {
            continue;
        }
        let Some(path) = path_opt else {
            continue;
        };

        if rev != loaded_rev || loaded_path.as_ref() != Some(&path) {
            reader_state = open_video_reader(&path);
            loaded_rev = rev;
            loaded_path = Some(path.clone());
            next_tick = Instant::now();
            if reader_state.is_none() {
                is_playing.store(false, Ordering::Relaxed);
                failed_rev.store(rev.max(1), Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(250));
                continue;
            }
        }

        let Some((reader, width, height, stride, frame_dur)) = reader_state.as_ref() else {
            continue;
        };
        let (w, h, strd, dur) = (*width, *height, *stride, *frame_dur);

        let mut flags: u32 = 0;
        let mut sample = None;
        let read_res = unsafe {
            reader.ReadSample(
                MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
                0,
                None,
                Some(&mut flags),
                None,
                Some(&mut sample),
            )
        };

        if read_res.is_err() || (flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
            // Loop cleanly by reopening source reader
            reader_state = open_video_reader(&path);
            next_tick = Instant::now();
            continue;
        }
        let Some(smp) = sample else {
            continue;
        };

        if let Ok(buf) = unsafe { smp.ConvertToContiguousBuffer() } {
            let mut ptr = std::ptr::null_mut();
            let mut cur_len: u32 = 0;
            if unsafe { buf.Lock(&mut ptr, None, Some(&mut cur_len)) }.is_ok() && !ptr.is_null() {
                let row_bytes = (w as usize) * 4;
                let total_needed = row_bytes * (h as usize);
                if scratch.len() != total_needed {
                    scratch.resize(total_needed, 255);
                }
                let src_slice = unsafe { std::slice::from_raw_parts(ptr, cur_len as usize) };
                let abs_stride = (strd.unsigned_abs() as usize).max(row_bytes);
                if strd >= 0 && abs_stride == row_bytes && total_needed <= src_slice.len() {
                    scratch.copy_from_slice(&src_slice[..total_needed]);
                } else {
                    for y in 0..h as usize {
                        let src_row = if strd < 0 { h as usize - 1 - y } else { y };
                        let s_off = src_row * abs_stride;
                        let d_off = y * row_bytes;
                        if s_off + row_bytes <= src_slice.len() {
                            scratch[d_off..d_off + row_bytes]
                                .copy_from_slice(&src_slice[s_off..s_off + row_bytes]);
                        }
                    }
                }
                let _ = unsafe { buf.Unlock() };

                let still_current = {
                    let (lock, _) = &*ctrl;
                    lock.lock().map(|g| g.revision == rev && g.desired_path.is_some()).unwrap_or(false)
                };
                if still_current {
                    if let Ok(mut dst) = frame_lock.lock() {
                        dst.width = w;
                        dst.height = h;
                        dst.source_rev = rev;
                        std::mem::swap(&mut dst.bgra, &mut scratch);
                        let next_gen = frame_seq.fetch_add(1, Ordering::Relaxed) + 1;
                        dst.generation = next_gen;
                    }
                    is_playing.store(true, Ordering::Relaxed);
                }
            }
        }

        next_tick += dur;
        let now = Instant::now();
        if next_tick > now {
            std::thread::sleep(next_tick - now);
        } else {
            next_tick = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_video_bg_mp4_decode() {
        let vid = crate::data::resolve_assets_root()
            .join("assets")
            .join("backgrounds")
            .join("videos")
            .join("city_lighthouse_beam.mp4");
        assert!(vid.exists(), "missing bundled video {:?}", vid);
        let dec = VideoBgDecoder::new();
        dec.set_source(Some(vid));
        let deadline = Instant::now() + Duration::from_millis(2500);
        while Instant::now() < deadline {
            if dec.frame_seq.load(Ordering::Relaxed) >= 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            dec.frame_seq.load(Ordering::Relaxed) >= 2,
            "VideoBgDecoder failed to decode >= 2 frames within 2.5s"
        );
        let mut got_w = 0u32;
        let mut got_h = 0u32;
        let mut last = 0u64;
        dec.read_latest_if_newer(&mut last, |w, h, _| {
            got_w = w;
            got_h = h;
        });
        assert!(got_w > 0 && got_h > 0, "decoded frame had 0 size");

        // Switching to None must immediately invalidate buffered frames so a photo is never overwritten
        dec.set_source(None);
        let mut got_stale = false;
        let mut reset_last = 0u64;
        dec.read_latest_if_newer(&mut reset_last, |_, _, _| {
            got_stale = true;
        });
        assert!(!got_stale, "stale video frame leaked after set_source(None)");
    }
}
