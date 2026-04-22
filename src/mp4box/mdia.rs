// Removed use serde::Serialize;
use std::io::{Read, Seek, Write};

use crate::mp4box::*;
use crate::mp4box::{hdlr::HdlrBox, mdhd::MdhdBox, minf::MinfBox};

#[derive(Debug, Clone, PartialEq, Eq, Default)] // Removed Serialize
pub struct MdiaBox {
    pub mdhd: MdhdBox,
    pub hdlr: HdlrBox,
    pub minf: MinfBox,
}

impl MdiaBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::MdiaBox
    }

    pub fn get_size(&self) -> u64 {
        HEADER_SIZE + self.mdhd.box_size() + self.hdlr.box_size() + self.minf.box_size()
    }
}

impl Mp4Box for MdiaBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        // Build JSON manually by parsing the JSON strings from sub-boxes
        // to avoid double-escaping.
        let j = serde_json::json!({
            "mdhd": serde_json::from_str::<serde_json::Value>(&self.mdhd.to_json()?).unwrap_or_default(),
            "hdlr": serde_json::from_str::<serde_json::Value>(&self.hdlr.to_json()?).unwrap_or_default(),
            "minf": serde_json::from_str::<serde_json::Value>(&self.minf.to_json()?).unwrap_or_default(),
        });
        Ok(j.to_string())
    }

    fn summary(&self) -> Result<String> {
        Ok(String::new())
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for MdiaBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let mut mdhd = None;
        let mut hdlr = None;
        let mut minf = None;

        let mut current = reader.stream_position()?;
        let end = start + size;
        while current < end {
            let header = BoxHeader::read(reader)?;
            let BoxHeader { name, size: s } = header;
            if s > size {
                return Err(Error::InvalidData(
                    "mdia box contains a box with a larger size than it",
                ));
            }

            match name {
                BoxType::MdhdBox => {
                    mdhd = Some(MdhdBox::read_box(reader, s)?);
                }
                BoxType::HdlrBox => {
                    hdlr = Some(HdlrBox::read_box(reader, s)?);
                }
                BoxType::MinfBox => {
                    minf = Some(MinfBox::read_box(reader, s)?);
                }
                _ => {
                    skip_box(reader, s)?;
                }
            }
            current = reader.stream_position()?;
        }

        // Use ok_or for cleaner error handling
        let mdhd = mdhd.ok_or(Error::BoxNotFound(BoxType::MdhdBox))?;
        let hdlr = hdlr.ok_or(Error::BoxNotFound(BoxType::HdlrBox))?;
        let minf = minf.ok_or(Error::BoxNotFound(BoxType::MinfBox))?;

        skip_bytes_to(reader, start + size)?;

        Ok(MdiaBox {
            mdhd,
            hdlr,
            minf,
        })
    }
}

impl<W: Write> WriteBox<&mut W> for MdiaBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        self.mdhd.write_box(writer)?;
        self.hdlr.write_box(writer)?;
        self.minf.write_box(writer)?;

        Ok(size)
    }
}
