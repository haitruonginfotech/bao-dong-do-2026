//! Hai Truong IT: the opening video. `scripts/make-intro.py` turns the source
//! video into `intro.htv` beside the engine: JPEG frames at a fixed rate plus
//! 16-bit PCM, so the engine needs no video codec. Without the file the sprite
//! opening (`branded_intro`) plays instead.
//!
//! Layout, little-endian: `HTIVID01`, then u32 width, height, fps numerator,
//! fps denominator, sample rate, channels, frame count, audio byte length;
//! one u32 byte length per frame; the PCM; the frames back to back.
use std::cell::Cell;
use std::ops::Range;
use std::path::PathBuf;

use anyhow::{Context, Result, bail, ensure};

use crate::app::frontend::shell_pass::TexturedDraw;
use crate::render::batch::{BatchRenderer, BatchTexture, SpriteInstance};
use crate::render::gpu::GpuContext;
use crate::ui::shell::geom::RectPx;
use crate::util::time::Duration;

const MAGIC: &[u8; 8] = b"HTIVID01";
pub(crate) const FILE_NAME: &str = "intro.htv";

#[derive(Debug)]
pub(super) struct IntroPack {
    bytes: Vec<u8>,
    width: u32,
    height: u32,
    fps_num: u32,
    fps_den: u32,
    sample_rate: u32,
    channels: u16,
    audio: Range<usize>,
    frames: Vec<Range<usize>>,
}

impl IntroPack {
    pub(super) fn parse(bytes: Vec<u8>) -> Result<Self> {
        ensure!(bytes.starts_with(MAGIC), "not a Hai Truong IT intro pack");
        let mut at = MAGIC.len();
        let mut word = || -> Result<u32> {
            let raw = bytes.get(at..at + 4).context("intro pack header is truncated")?;
            at += 4;
            Ok(u32::from_le_bytes(raw.try_into().expect("four bytes")))
        };
        let width = word()?;
        let height = word()?;
        let fps_num = word()?;
        let fps_den = word()?;
        let sample_rate = word()?;
        let channels = word()?;
        let frame_count = word()? as usize;
        let audio_len = word()? as usize;
        let mut lengths = Vec::with_capacity(frame_count.min(100_000));
        for _ in 0..frame_count {
            lengths.push(word()? as usize);
        }
        ensure!(
            (1..=4096).contains(&width) && (1..=4096).contains(&height),
            "intro pack frame size {width}x{height} is out of range"
        );
        ensure!(fps_num > 0 && fps_den > 0, "intro pack frame rate is zero");
        ensure!(frame_count > 0, "intro pack has no frames");
        if !(1..=2).contains(&channels) || (audio_len > 0 && sample_rate == 0) {
            bail!("intro pack audio must be mono or stereo 16-bit PCM");
        }
        let audio = at..at + audio_len;
        let mut cursor = audio.end;
        let frames = lengths
            .into_iter()
            .map(|len| {
                let range = cursor..cursor + len;
                cursor = range.end;
                range
            })
            .collect();
        ensure!(cursor <= bytes.len(), "intro pack is truncated");
        Ok(Self {
            bytes,
            width,
            height,
            fps_num,
            fps_den,
            sample_rate,
            channels: channels as u16,
            audio,
            frames,
        })
    }

    /// How long the picture runs, or the sound if that is longer.
    pub(super) fn duration(&self) -> Duration {
        let picture = self.frames.len() as f64 * f64::from(self.fps_den) / f64::from(self.fps_num);
        let samples = self.audio.len() / 2 / usize::from(self.channels);
        let sound = if self.sample_rate == 0 {
            0.0
        } else {
            samples as f64 / f64::from(self.sample_rate)
        };
        Duration::from_secs_f64(picture.max(sound))
    }

    /// The frame on screen `seconds` in; the last one holds after the end.
    pub(super) fn frame_index(&self, seconds: f32) -> usize {
        let frame = f64::from(seconds.max(0.0)) * f64::from(self.fps_num) / f64::from(self.fps_den);
        (frame as usize).min(self.frames.len() - 1)
    }

    fn decode(&self, index: usize) -> Result<Vec<u8>> {
        let jpeg = &self.bytes[self.frames[index].clone()];
        let image = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)?;
        let image = image.to_rgba8();
        ensure!(
            image.dimensions() == (self.width, self.height),
            "intro frame {index} is {:?}, not {}x{}",
            image.dimensions(),
            self.width,
            self.height
        );
        Ok(image.into_raw())
    }

    /// The soundtrack as interleaved stereo, or `None` for a silent pack.
    pub(super) fn sound(&self) -> Option<crate::audio::theme::PreparedTrack> {
        if self.audio.is_empty() {
            return None;
        }
        let pcm = self.bytes[self.audio.clone()]
            .chunks_exact(2)
            .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])) / 32768.0);
        let samples = if self.channels == 1 {
            pcm.flat_map(|sample| [sample, sample]).collect()
        } else {
            pcm.collect()
        };
        Some(crate::audio::theme::PreparedTrack::decoded(
            "Hai Truong IT opening video".to_owned(),
            samples,
            self.sample_rate,
        ))
    }
}

/// `intro.htv` beside the running engine.
fn pack_path() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join(FILE_NAME))
}

pub(super) struct IntroVideo {
    pack: IntroPack,
    texture: wgpu::Texture,
    page: BatchTexture,
    shown: Cell<Option<usize>>,
}

impl IntroVideo {
    /// The video beside the engine, `None` when there is none, an error when
    /// it is there but unusable.
    pub(super) fn load(gpu: &GpuContext, batch: &BatchRenderer) -> Result<Option<Self>> {
        let Some(path) = pack_path() else {
            return Ok(None);
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err).with_context(|| format!("read {}", path.display())),
        };
        let pack = IntroPack::parse(bytes).with_context(|| format!("parse {}", path.display()))?;
        let first = pack.decode(0).context("decode the first intro frame")?;
        let (texture, page) = batch.create_streaming_texture(gpu, pack.width, pack.height);
        BatchRenderer::write_streaming_texture(gpu, &texture, &first, pack.width, pack.height);
        log::info!(
            "Opening video {}: {} frames {}x{}, {:.1}s",
            path.display(),
            pack.frames.len(),
            pack.width,
            pack.height,
            pack.duration().as_secs_f32()
        );
        Ok(Some(Self {
            pack,
            texture,
            page,
            shown: Cell::new(Some(0)),
        }))
    }

    pub(super) fn duration(&self) -> Duration {
        self.pack.duration()
    }

    pub(super) fn sound(&self) -> Option<crate::audio::theme::PreparedTrack> {
        self.pack.sound()
    }

    /// The frame due at `seconds`, fitted into `placement` and kept 4:3.
    pub(super) fn draws(
        &self,
        gpu: &GpuContext,
        placement: RectPx,
        seconds: f32,
    ) -> Vec<TexturedDraw<'_>> {
        let index = self.pack.frame_index(seconds);
        if self.shown.get() != Some(index) {
            match self.pack.decode(index) {
                Ok(rgba) => BatchRenderer::write_streaming_texture(
                    gpu,
                    &self.texture,
                    &rgba,
                    self.pack.width,
                    self.pack.height,
                ),
                Err(err) => log::warn!("Opening video frame {index}: {err:#}"),
            }
            self.shown.set(Some(index));
        }
        let fit = (placement.w as f32 / self.pack.width as f32)
            .min(placement.h as f32 / self.pack.height as f32);
        let size = [self.pack.width as f32 * fit, self.pack.height as f32 * fit];
        vec![TexturedDraw {
            texture: &self.page,
            instances: vec![SpriteInstance {
                position: [
                    placement.x as f32 + (placement.w as f32 - size[0]) * 0.5,
                    placement.y as f32 + (placement.h as f32 - size[1]) * 0.5,
                ],
                size,
                uv_size: [1.0, 1.0],
                tint: [1.0, 1.0, 1.0],
                alpha: 1.0,
                ..SpriteInstance::default()
            }],
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(frames: &[&[u8]], audio: &[u8], channels: u32) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for word in [2, 2, 30, 1, 48_000, channels, frames.len() as u32, audio.len() as u32] {
            bytes.extend(word.to_le_bytes());
        }
        for frame in frames {
            bytes.extend((frame.len() as u32).to_le_bytes());
        }
        bytes.extend(audio);
        for frame in frames {
            bytes.extend(*frame);
        }
        bytes
    }

    #[test]
    fn parses_layout_and_clamps_to_the_last_frame() {
        let parsed = IntroPack::parse(pack(&[b"ab", b"cde", b"f"], &[0; 8], 2)).unwrap();
        assert_eq!(parsed.frames.len(), 3);
        assert_eq!(&parsed.bytes[parsed.frames[1].clone()], b"cde");
        assert_eq!(parsed.frame_index(0.0), 0);
        assert_eq!(parsed.frame_index(1.0 / 30.0 + 0.001), 1);
        assert_eq!(parsed.frame_index(60.0), 2);
        assert!((parsed.duration().as_secs_f32() - 0.1).abs() < 1e-4);
    }

    #[test]
    fn rejects_truncated_or_foreign_files() {
        let mut bytes = pack(&[b"abc"], &[], 2);
        bytes.pop();
        assert!(IntroPack::parse(bytes).is_err());
        assert!(IntroPack::parse(b"RIFF....".to_vec()).is_err());
        assert!(IntroPack::parse(pack(&[], &[], 2)).is_err());
    }

    #[test]
    fn mono_sound_is_upmixed() {
        let parsed = IntroPack::parse(pack(&[b"a"], &[0, 64, 0, 192], 1)).unwrap();
        assert!(parsed.sound().is_some());
        assert!(IntroPack::parse(pack(&[b"a"], &[], 2)).unwrap().sound().is_none());
    }
}
