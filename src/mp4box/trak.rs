use std::io::{Read, Seek, Write};

use crate::meta::MetaBox;
use crate::mp4box::*;
use crate::mp4box::{edts::EdtsBox, mdia::MdiaBox, tkhd::TkhdBox};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrakBox {
    pub tkhd: TkhdBox,
    pub edts: Option<EdtsBox>,
    pub meta: Option<MetaBox>,
    pub mdia: MdiaBox,
}

impl TrakBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::TrakBox
    }

    pub fn get_size(&self) -> u64 {
        let mut size = HEADER_SIZE;
        size += self.tkhd.box_size();
        if let Some(ref edts) = self.edts {
            size += edts.box_size();
        }
        size += self.mdia.box_size();
        // Note: meta size was missing from your get_size logic,
        // but included in the struct. Adding it here for consistency:
        if let Some(ref meta) = self.meta {
            size += meta.box_size();
        }
        size
    }
}

impl Mp4Box for TrakBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        let mut j = serde_json::json!({
            "tkhd": serde_json::from_str::<serde_json::Value>(&self.tkhd.to_json()?).unwrap_or_default(),
            "mdia": serde_json::from_str::<serde_json::Value>(&self.mdia.to_json()?).unwrap_or_default(),
        });

        let obj = j.as_object_mut().unwrap();
        if let Some(ref e) = self.edts {
            obj.insert(
                "edts".to_string(),
                serde_json::from_str(&e.to_json()?).unwrap_or_default(),
            );
        }
        if let Some(ref m) = self.meta {
            obj.insert(
                "meta".to_string(),
                serde_json::from_str(&m.to_json()?).unwrap_or_default(),
            );
        }

        Ok(j.to_string())
    }

    fn summary(&self) -> Result<String> {
        Ok(String::new())
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for TrakBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let mut tkhd = None;
        let mut edts = None;
        let mut meta = None;
        let mut mdia = None;

        let mut current = reader.stream_position()?;
        let end = start + size;
        while current < end {
            let header = BoxHeader::read(reader)?;
            let BoxHeader { name, size: s } = header;
            if s > size {
                return Err(Error::InvalidData(
                    "trak box contains a box with a larger size than it",
                ));
            }

            match name {
                BoxType::TkhdBox => tkhd = Some(TkhdBox::read_box(reader, s)?),
                BoxType::EdtsBox => edts = Some(EdtsBox::read_box(reader, s)?),
                BoxType::MetaBox => meta = Some(MetaBox::read_box(reader, s)?),
                BoxType::MdiaBox => mdia = Some(MdiaBox::read_box(reader, s)?),
                _ => skip_box(reader, s)?,
            }
            current = reader.stream_position()?;
        }

        let tkhd = tkhd.ok_or(Error::BoxNotFound(BoxType::TkhdBox))?;
        let mdia = mdia.ok_or(Error::BoxNotFound(BoxType::MdiaBox))?;

        skip_bytes_to(reader, start + size)?;

        Ok(TrakBox {
            tkhd,
            edts,
            meta,
            mdia,
        })
    }
}

impl<W: Write> WriteBox<&mut W> for TrakBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        self.tkhd.write_box(writer)?;
        if let Some(ref edts) = self.edts {
            edts.write_box(writer)?;
        }
        // Metadata is often written before or after media info depending on spec
        if let Some(ref meta) = self.meta {
            meta.write_box(writer)?;
        }
        self.mdia.write_box(writer)?;

        Ok(size)
    }
}
