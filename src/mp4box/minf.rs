use std::io::{Read, Seek, Write};

use crate::mp4box::*;
use crate::mp4box::{dinf::DinfBox, smhd::SmhdBox, stbl::StblBox, vmhd::VmhdBox};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MinfBox {
    pub vmhd: Option<VmhdBox>,
    pub smhd: Option<SmhdBox>,
    pub dinf: DinfBox,
    pub stbl: StblBox,
}

impl MinfBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::MinfBox
    }

    pub fn get_size(&self) -> u64 {
        let mut size = HEADER_SIZE;
        if let Some(ref vmhd) = self.vmhd {
            size += vmhd.box_size();
        }
        if let Some(ref smhd) = self.smhd {
            size += smhd.box_size();
        }
        size += self.dinf.box_size();
        size += self.stbl.box_size();
        size
    }
}

impl Mp4Box for MinfBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        // Build base object with mandatory fields
        let mut j = serde_json::json!({
            "dinf": serde_json::from_str::<serde_json::Value>(&self.dinf.to_json()?).unwrap_or_default(),
            "stbl": serde_json::from_str::<serde_json::Value>(&self.stbl.to_json()?).unwrap_or_default(),
        });

        // Add optional boxes if they exist (mimicking skip_serializing_if)
        let obj = j.as_object_mut().unwrap();
        if let Some(ref v) = self.vmhd {
            obj.insert(
                "vmhd".to_string(),
                serde_json::from_str(&v.to_json()?).unwrap_or_default(),
            );
        }
        if let Some(ref s) = self.smhd {
            obj.insert(
                "smhd".to_string(),
                serde_json::from_str(&s.to_json()?).unwrap_or_default(),
            );
        }

        Ok(j.to_string())
    }

    fn summary(&self) -> Result<String> {
        Ok(String::new())
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for MinfBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let mut vmhd = None;
        let mut smhd = None;
        let mut dinf = None;
        let mut stbl = None;

        let mut current = reader.stream_position()?;
        let end = start + size;
        while current < end {
            let header = BoxHeader::read(reader)?;
            let BoxHeader { name, size: s } = header;
            if s > size {
                return Err(Error::InvalidData(
                    "minf box contains a box with a larger size than it",
                ));
            }

            match name {
                BoxType::VmhdBox => vmhd = Some(VmhdBox::read_box(reader, s)?),
                BoxType::SmhdBox => smhd = Some(SmhdBox::read_box(reader, s)?),
                BoxType::DinfBox => dinf = Some(DinfBox::read_box(reader, s)?),
                BoxType::StblBox => stbl = Some(StblBox::read_box(reader, s)?),
                _ => skip_box(reader, s)?,
            }
            current = reader.stream_position()?;
        }

        let dinf = dinf.ok_or(Error::BoxNotFound(BoxType::DinfBox))?;
        let stbl = stbl.ok_or(Error::BoxNotFound(BoxType::StblBox))?;

        skip_bytes_to(reader, start + size)?;

        Ok(MinfBox {
            vmhd,
            smhd,
            dinf,
            stbl,
        })
    }
}

impl<W: Write> WriteBox<&mut W> for MinfBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        if let Some(ref vmhd) = self.vmhd {
            vmhd.write_box(writer)?;
        }
        if let Some(ref smhd) = self.smhd {
            smhd.write_box(writer)?;
        }
        self.dinf.write_box(writer)?;
        self.stbl.write_box(writer)?;

        Ok(size)
    }
}
