//! A sound file as the games have it (.wem): RIFF with Vorbis of Wwise or plain samples of 16 bits.
use crate::books::Library;
use crate::vorbis::{Decoder, Head};

const PLAIN: [u16; 2] = [1, 0xfffe];
const VORBIS: u16 = 0xffff;
/// The size of the format part of every Vorbis file of both games.
const VORBIS_FORMAT: usize = 0x42;

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub channels: usize,
    pub rate: u32,
    pub is_vorbis: bool,
    /// Those of all channels in turn.
    pub samples: Vec<i16>,
}

fn long(data: &[u8], at: usize) -> Option<u32> {
    data.get(at..at + 4)?.try_into().ok().map(u32::from_le_bytes)
}

fn short(data: &[u8], at: usize) -> Option<u16> {
    data.get(at..at + 2)?.try_into().ok().map(u16::from_le_bytes)
}

/// The parts "fmt " and "data". Data that is longer than the file ends with it.
fn parts(file: &[u8]) -> Option<(&[u8], &[u8])> {
    if file.get(..4)? != b"RIFF" || file.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut format, mut data) = (None, None);
    let mut at = 12;
    while at + 8 <= file.len() {
        let size = long(file, at + 4)? as usize;
        let own = &file[at + 8..(at + 8 + size).min(file.len())];
        match &file[at..at + 4] {
            b"fmt " => format = Some(own),
            b"data" => data = Some(own),
            _ => {}
        }
        at += 8 + size + size % 2;
    }
    format.zip(data)
}

impl Sound {
    pub fn read(file: &[u8], library: &Library) -> Result<Self, String> {
        let (format, data) = parts(file).ok_or("no sound file (RIFF)")?;
        let head = short(format, 0).zip(short(format, 2)).zip(long(format, 4));
        let ((kind, channels), rate) = head.ok_or("a sound file without its format")?;
        let channels = usize::from(channels);
        if channels == 0 || rate == 0 {
            return Err("a sound file without channels".into());
        }
        let samples = if kind == VORBIS {
            let head = vorbis(format, data, channels).ok_or("a Vorbis file of an unknown form")?;
            Decoder::new(head, library)?.decode()?
        } else if PLAIN.contains(&kind) {
            let bits = short(format, 14).unwrap_or(0);
            if bits != 16 {
                return Err(format!("samples of {bits} bits are not read"));
            }
            data.as_chunks::<2>().0.iter().map(|own| i16::from_le_bytes([own[0], own[1]])).collect()
        } else {
            return Err(format!("the sound format {kind:#x} is not read"));
        };
        Ok(Self { channels, rate, is_vorbis: kind == VORBIS, samples })
    }

    pub fn seconds(&self) -> f64 {
        (self.samples.len() / self.channels) as f64 / f64::from(self.rate)
    }
}

fn vorbis<'a>(format: &[u8], data: &'a [u8], channels: usize) -> Option<Head<'a>> {
    if format.len() != VORBIS_FORMAT {
        return None;
    }
    let setup = long(format, 0x28)? as usize;
    let size = usize::from(short(data, setup)?);
    let block = |at: usize| 1_usize.checked_shl(format[at].into());
    Some(Head {
        channels,
        samples: long(format, 0x18)? as usize,
        blocks: [block(0x40)?, block(0x41)?],
        setup: data.get(setup + 2..setup + 2 + size)?,
        packets: data.get(long(format, 0x2c)? as usize..)?,
    })
}
