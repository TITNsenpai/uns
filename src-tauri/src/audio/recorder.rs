//! Zero-dependency Windows `winmm.dll` PCM WAV recorder & playback helper
//! for Hifz recitation self-comparison (16 kHz, 16-bit mono).

use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const SAMPLE_RATE: u32 = 16_000;
const CHANNELS: u16 = 1;
const BITS_PER_SAMPLE: u16 = 16;
const MAX_RECORD_SECS: usize = 60;

/// Builds a valid standard RIFF/WAVE PCM header + samples buffer.
pub fn build_wav_bytes(pcm_samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (pcm_samples.len() * 2) as u32;
    let byte_rate = sample_rate * (CHANNELS as u32) * (BITS_PER_SAMPLE as u32 / 8);
    let block_align = CHANNELS * (BITS_PER_SAMPLE / 8);
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&CHANNELS.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&BITS_PER_SAMPLE.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for s in pcm_samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

pub fn recording_path(data_dir: &Path, surah: u16, ayah: u16) -> PathBuf {
    data_dir
        .join("hifz_recordings")
        .join(format!("take_{surah:03}_{ayah:03}.wav"))
}

pub struct HifzRecorder {
    stop_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<PathBuf, String>>>,
    pub last_path: Option<PathBuf>,
    pub is_recording: bool,
    pub is_playing_back: bool,
    playback_end_at: Option<Instant>,
}

impl Default for HifzRecorder {
    fn default() -> Self {
        Self::new()
    }
}

impl HifzRecorder {
    pub fn new() -> Self {
        Self {
            stop_flag: Arc::new(AtomicBool::new(false)),
            worker: None,
            last_path: None,
            is_recording: false,
            is_playing_back: false,
            playback_end_at: None,
        }
    }

    pub fn poll_playback(&mut self) -> bool {
        if self.is_playing_back {
            if let Some(end) = self.playback_end_at {
                if Instant::now() >= end {
                    self.is_playing_back = false;
                    self.playback_end_at = None;
                    return true;
                }
            }
        }
        false
    }

    #[cfg(target_os = "windows")]
    pub fn start(&mut self, target_path: PathBuf) -> Result<(), String> {
        self.stop_playback();
        if self.is_recording {
            let _ = self.stop();
        }
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("فشل إنشاء مجلد التسجيل: {e}"))?;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.stop_flag = Arc::clone(&stop);
        let save_path = target_path.clone();
        self.last_path = Some(target_path);
        self.is_recording = true;
        self.worker = Some(std::thread::spawn(move || {
            record_winmm_wav(&save_path, stop)
        }));
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    pub fn start(&mut self, _target_path: PathBuf) -> Result<(), String> {
        Err("التسجيل الصوتي غير مدعوم على هذه المنصة بعد".into())
    }

    pub fn stop(&mut self) -> Result<Option<PathBuf>, String> {
        if !self.is_recording {
            return Ok(self.last_path.clone());
        }
        self.stop_flag.store(true, Ordering::Relaxed);
        self.is_recording = false;
        if let Some(handle) = self.worker.take() {
            match handle.join() {
                Ok(Ok(p)) => {
                    self.last_path = Some(p.clone());
                    return Ok(Some(p));
                }
                Ok(Err(e)) => return Err(e),
                Err(_) => return Err("انقطع تسجيل الصوت بشكل غير متوقع".into()),
            }
        }
        Ok(None)
    }

    #[cfg(target_os = "windows")]
    pub fn play_recording(&mut self, path: &Path) -> Result<(), String> {
        use std::os::windows::ffi::OsStrExt;
        if !path.exists() {
            return Err("لا يوجد تسجيل لهذه الآية بعد".into());
        }
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        const SND_FILENAME: u32 = 0x0002_0000;
        const SND_ASYNC: u32 = 0x0001;
        const SND_NODEFAULT: u32 = 0x0002;
        let ok = unsafe { PlaySoundW(wide.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
        if ok == 0 {
            return Err("تعذر تشغيل ملف التسجيل".into());
        }
        let est_secs = std::fs::metadata(path)
            .ok()
            .map(|m| m.len().saturating_sub(44) as f64 / (SAMPLE_RATE as f64 * CHANNELS as f64 * (BITS_PER_SAMPLE as f64 / 8.0)))
            .unwrap_or(0.0);
        self.is_playing_back = true;
        self.playback_end_at = Some(Instant::now() + Duration::from_secs_f64((est_secs + 0.25).max(0.3)));
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    pub fn play_recording(&mut self, _path: &Path) -> Result<(), String> {
        Err("تشغيل التسجيل غير مدعوم على هذه المنصة بعد".into())
    }

    #[cfg(target_os = "windows")]
    pub fn stop_playback(&mut self) {
        if self.is_playing_back {
            unsafe {
                let _ = PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0);
            }
            self.is_playing_back = false;
        }
        self.playback_end_at = None;
    }

    #[cfg(not(target_os = "windows"))]
    pub fn stop_playback(&mut self) {
        self.is_playing_back = false;
        self.playback_end_at = None;
    }
}

impl Drop for HifzRecorder {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.stop_playback();
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
struct WaveFormatEx {
    w_format_tag: u16,
    n_channels: u16,
    n_samples_per_sec: u32,
    n_avg_bytes_per_sec: u32,
    n_block_align: u16,
    w_bits_per_sample: u16,
    cb_size: u16,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct WaveHdr {
    lp_data: *mut u8,
    dw_buffer_length: u32,
    dw_bytes_recorded: u32,
    dw_user: usize,
    dw_flags: u32,
    dw_loops: u32,
    lp_next: *mut WaveHdr,
    reserved: usize,
}

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
unsafe extern "system" {
    fn waveInOpen(
        phwi: *mut *mut std::ffi::c_void,
        u_device_id: u32,
        pwfx: *const WaveFormatEx,
        dw_callback: usize,
        dw_instance: usize,
        fdw_open: u32,
    ) -> u32;
    fn waveInPrepareHeader(hwi: *mut std::ffi::c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
    fn waveInUnprepareHeader(hwi: *mut std::ffi::c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
    fn waveInAddBuffer(hwi: *mut std::ffi::c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
    fn waveInStart(hwi: *mut std::ffi::c_void) -> u32;
    fn waveInReset(hwi: *mut std::ffi::c_void) -> u32;
    fn waveInClose(hwi: *mut std::ffi::c_void) -> u32;
    fn PlaySoundW(psz_sound: *const u16, hmod: *mut std::ffi::c_void, fdw_sound: u32) -> i32;
}

#[cfg(target_os = "windows")]
fn record_winmm_wav(out_path: &Path, stop_flag: Arc<AtomicBool>) -> Result<PathBuf, String> {
    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const CALLBACK_NULL: u32 = 0;
    const WHDR_DONE: u32 = 0x0000_0001;
    const CHUNK_SAMPLES: usize = (SAMPLE_RATE as usize) / 4; // 250ms chunks
    const CHUNK_BYTES: usize = CHUNK_SAMPLES * 2;
    const MAX_SAMPLES: usize = (SAMPLE_RATE as usize) * MAX_RECORD_SECS;

    let fmt = WaveFormatEx {
        w_format_tag: WAVE_FORMAT_PCM,
        n_channels: CHANNELS,
        n_samples_per_sec: SAMPLE_RATE,
        n_avg_bytes_per_sec: SAMPLE_RATE * (CHANNELS as u32) * 2,
        n_block_align: CHANNELS * 2,
        w_bits_per_sample: BITS_PER_SAMPLE,
        cb_size: 0,
    };

    let mut hwi: *mut std::ffi::c_void = std::ptr::null_mut();
    let res = unsafe { waveInOpen(&mut hwi, WAVE_MAPPER, &fmt, 0, 0, CALLBACK_NULL) };
    if res != 0 || hwi.is_null() {
        return Err("تعذر فتح الميكروفون — تأكد من توصيله والسماح بالوصول".into());
    }

    let mut bufs: Vec<Vec<u8>> = (0..4).map(|_| vec![0u8; CHUNK_BYTES]).collect();
    let mut hdrs: Vec<WaveHdr> = bufs
        .iter_mut()
        .map(|b| WaveHdr {
            lp_data: b.as_mut_ptr(),
            dw_buffer_length: CHUNK_BYTES as u32,
            dw_bytes_recorded: 0,
            dw_user: 0,
            dw_flags: 0,
            dw_loops: 0,
            lp_next: std::ptr::null_mut(),
            reserved: 0,
        })
        .collect();

    let hdr_sz = std::mem::size_of::<WaveHdr>() as u32;
    unsafe {
        for hdr in &mut hdrs {
            waveInPrepareHeader(hwi, hdr, hdr_sz);
            waveInAddBuffer(hwi, hdr, hdr_sz);
        }
        waveInStart(hwi);
    }

    let mut samples: Vec<i16> = Vec::with_capacity(SAMPLE_RATE as usize * 10);
    while !stop_flag.load(Ordering::Relaxed) && samples.len() < MAX_SAMPLES {
        let mut got_any = false;
        for (i, hdr) in hdrs.iter_mut().enumerate() {
            if (hdr.dw_flags & WHDR_DONE) != 0 {
                got_any = true;
                let n_bytes = (hdr.dw_bytes_recorded as usize).min(CHUNK_BYTES);
                for chunk in bufs[i][..n_bytes].chunks_exact(2) {
                    samples.push(i16::from_le_bytes([chunk[0], chunk[1]]));
                }
                hdr.dw_bytes_recorded = 0;
                unsafe {
                    waveInAddBuffer(hwi, hdr, hdr_sz);
                }
            }
        }
        if !got_any {
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    unsafe {
        waveInReset(hwi);
        for (i, hdr) in hdrs.iter_mut().enumerate() {
            if hdr.dw_bytes_recorded > 0 && samples.len() < MAX_SAMPLES {
                let n_bytes = (hdr.dw_bytes_recorded as usize).min(CHUNK_BYTES);
                for chunk in bufs[i][..n_bytes].chunks_exact(2) {
                    samples.push(i16::from_le_bytes([chunk[0], chunk[1]]));
                }
            }
            waveInUnprepareHeader(hwi, hdr, hdr_sz);
        }
        waveInClose(hwi);
    }

    let wav = build_wav_bytes(&samples, SAMPLE_RATE);
    std::fs::write(out_path, wav).map_err(|e| format!("فشل حفظ التسجيل الصوتي: {e}"))?;
    Ok(out_path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wav_header_structure() {
        let samples = vec![0i16, 1200, -1200, 3276];
        let wav = build_wav_bytes(&samples, 16_000);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + samples.len() * 2);
        let data_sz = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(data_sz, 8);
    }
}
