use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};

use std::io::{Read, Seek, Write};

use crate::mp4box::*;
use crate::mp4box::{
    avc1::Avc1Box, hev1::Hev1Box, jpeg::JpegBox, mp4a::Mp4aBox, tx3g::Tx3gBox, vp09::Vp09Box,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StsdBox {
    pub version: u8,
    pub flags: u32,
    pub avc1: Option<Avc1Box>,
    pub hev1: Option<Hev1Box>,
    pub vp09: Option<Vp09Box>,
    pub mp4a: Option<Mp4aBox>,
    pub tx3g: Option<Tx3gBox>,
    pub jpeg: Option<JpegBox>,
}

impl StsdBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::StsdBox
    }

    pub fn get_size(&self) -> u64 {
        let mut size = HEADER_SIZE + HEADER_EXT_SIZE + 4;
        if let Some(ref avc1) = self.avc1 {
            size += avc1.box_size();
        } else if let Some(ref hev1) = self.hev1 {
            size += hev1.box_size();
        } else if let Some(ref vp09) = self.vp09 {
            size += vp09.box_size();
        } else if let Some(ref mp4a) = self.mp4a {
            size += mp4a.box_size();
        } else if let Some(ref tx3g) = self.tx3g {
            size += tx3g.box_size();
        } else if let Some(ref jpeg) = self.jpeg {
            size += jpeg.box_size();
        }
        size
    }
}

impl Mp4Box for StsdBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        let mut j = serde_json::json!({
            "version": self.version,
            "flags": self.flags,
        });

        // Manually check each Option.
        // We call to_json() on the concrete type, then parse it back
        // to a serde_json::Value to ensure it is nested correctly.
        if let Some(ref b) = self.avc1 {
            j["avc1"] = serde_json::from_str(&b.to_json()?).unwrap_or(serde_json::Value::Null);
        }
        if let Some(ref b) = self.hev1 {
            j["hev1"] = serde_json::from_str(&b.to_json()?).unwrap_or(serde_json::Value::Null);
        }
        if let Some(ref b) = self.vp09 {
            j["vp09"] = serde_json::from_str(&b.to_json()?).unwrap_or(serde_json::Value::Null);
        }
        if let Some(ref b) = self.mp4a {
            j["mp4a"] = serde_json::from_str(&b.to_json()?).unwrap_or(serde_json::Value::Null);
        }
        if let Some(ref b) = self.tx3g {
            j["tx3g"] = serde_json::from_str(&b.to_json()?).unwrap_or(serde_json::Value::Null);
        }

        Ok(j.to_string())
    }

    fn summary(&self) -> Result<String> {
        Ok(String::new())
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for StsdBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let (version, flags) = read_box_header_ext(reader)?;

        reader.read_u32::<BigEndian>()?; // entry_count

        let mut avc1 = None;
        let mut hev1 = None;
        let mut vp09 = None;
        let mut mp4a = None;
        let mut tx3g = None;
        let mut jpeg = None;

        let header = BoxHeader::read(reader)?;
        let BoxHeader { name, size: s } = header;
        if s > size {
            return Err(Error::InvalidData(
                "stsd box contains a box with a larger size than it",
            ));
        }

        match name {
            BoxType::Avc1Box => {
                avc1 = Some(Avc1Box::read_box(reader, s)?);
            }
            BoxType::Hev1Box => {
                hev1 = Some(Hev1Box::read_box(reader, s)?);
            }
            BoxType::Vp09Box => {
                vp09 = Some(Vp09Box::read_box(reader, s)?);
            }
            BoxType::Mp4aBox => {
                mp4a = Some(Mp4aBox::read_box(reader, s)?);
            }
            BoxType::Tx3gBox => {
                tx3g = Some(Tx3gBox::read_box(reader, s)?);
            }
            BoxType::JpegBox => {
                jpeg = Some(JpegBox::read_box(reader, s)?);
            }
            _ => {}
        }

        skip_bytes_to(reader, start + size)?;

        Ok(StsdBox {
            version,
            flags,
            avc1,
            hev1,
            vp09,
            mp4a,
            tx3g,
            jpeg,
        })
    }
}

impl<W: Write> WriteBox<&mut W> for StsdBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        write_box_header_ext(writer, self.version, self.flags)?;

        writer.write_u32::<BigEndian>(1)?; // entry_count

        if let Some(ref avc1) = self.avc1 {
            avc1.write_box(writer)?;
        } else if let Some(ref hev1) = self.hev1 {
            hev1.write_box(writer)?;
        } else if let Some(ref vp09) = self.vp09 {
            vp09.write_box(writer)?;
        } else if let Some(ref mp4a) = self.mp4a {
            mp4a.write_box(writer)?;
        } else if let Some(ref tx3g) = self.tx3g {
            tx3g.write_box(writer)?;
        } else if let Some(ref jpeg) = self.jpeg {
            jpeg.write_box(writer)?;
        }

        Ok(size)
    }
}
