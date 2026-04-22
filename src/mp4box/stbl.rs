use std::io::{Read, Seek, Write};

use crate::mp4box::*;
use crate::mp4box::{
    co64::Co64Box, ctts::CttsBox, stco::StcoBox, stsc::StscBox, stsd::StsdBox, stss::StssBox,
    stsz::StszBox, stts::SttsBox,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StblBox {
    pub stsd: StsdBox,
    pub stts: SttsBox,
    pub ctts: Option<CttsBox>,
    pub stss: Option<StssBox>,
    pub stsc: StscBox,
    pub stsz: StszBox,
    pub stco: Option<StcoBox>,
    pub co64: Option<Co64Box>,
}

impl StblBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::StblBox
    }

    pub fn get_size(&self) -> u64 {
        let mut size = HEADER_SIZE;
        size += self.stsd.box_size();
        size += self.stts.box_size();
        if let Some(ref ctts) = self.ctts {
            size += ctts.box_size();
        }
        if let Some(ref stss) = self.stss {
            size += stss.box_size();
        }
        size += self.stsc.box_size();
        size += self.stsz.box_size();
        if let Some(ref stco) = self.stco {
            size += stco.box_size();
        }
        if let Some(ref co64) = self.co64 {
            size += co64.box_size();
        }
        size
    }
}

impl Mp4Box for StblBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        // Manually build the JSON object.
        // We call .to_json() on child boxes and parse them back into Value
        // to avoid double-escaping strings.
        let mut j = serde_json::json!({
            "stsd": serde_json::from_str::<serde_json::Value>(&self.stsd.to_json()?).unwrap_or_default(),
            "stts": serde_json::from_str::<serde_json::Value>(&self.stts.to_json()?).unwrap_or_default(),
            "stsc": serde_json::from_str::<serde_json::Value>(&self.stsc.to_json()?).unwrap_or_default(),
            "stsz": serde_json::from_str::<serde_json::Value>(&self.stsz.to_json()?).unwrap_or_default(),
        });

        // Replicate skip_serializing_if = "Option::is_none"
        let obj = j.as_object_mut().unwrap();
        if let Some(ref c) = self.ctts {
            obj.insert(
                "ctts".to_string(),
                serde_json::from_str(&c.to_json()?).unwrap_or_default(),
            );
        }
        if let Some(ref s) = self.stss {
            obj.insert(
                "stss".to_string(),
                serde_json::from_str(&s.to_json()?).unwrap_or_default(),
            );
        }
        if let Some(ref s) = self.stco {
            obj.insert(
                "stco".to_string(),
                serde_json::from_str(&s.to_json()?).unwrap_or_default(),
            );
        }
        if let Some(ref c) = self.co64 {
            obj.insert(
                "co64".to_string(),
                serde_json::from_str(&c.to_json()?).unwrap_or_default(),
            );
        }

        Ok(j.to_string())
    }

    fn summary(&self) -> Result<String> {
        Ok(String::new())
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for StblBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let mut stsd = None;
        let mut stts = None;
        let mut ctts = None;
        let mut stss = None;
        let mut stsc = None;
        let mut stsz = None;
        let mut stco = None;
        let mut co64 = None;

        let mut current = reader.stream_position()?;
        let end = start + size;
        while current < end {
            let header = BoxHeader::read(reader)?;
            let BoxHeader { name, size: s } = header;
            if s > size {
                return Err(Error::InvalidData(
                    "stbl box contains a box with a larger size than it",
                ));
            }

            match name {
                BoxType::StsdBox => stsd = Some(StsdBox::read_box(reader, s)?),
                BoxType::SttsBox => stts = Some(SttsBox::read_box(reader, s)?),
                BoxType::CttsBox => ctts = Some(CttsBox::read_box(reader, s)?),
                BoxType::StssBox => stss = Some(StssBox::read_box(reader, s)?),
                BoxType::StscBox => stsc = Some(StscBox::read_box(reader, s)?),
                BoxType::StszBox => stsz = Some(StszBox::read_box(reader, s)?),
                BoxType::StcoBox => stco = Some(StcoBox::read_box(reader, s)?),
                BoxType::Co64Box => co64 = Some(Co64Box::read_box(reader, s)?),
                _ => skip_box(reader, s)?,
            }
            current = reader.stream_position()?;
        }

        let stsd = stsd.ok_or(Error::BoxNotFound(BoxType::StsdBox))?;
        let stts = stts.ok_or(Error::BoxNotFound(BoxType::SttsBox))?;
        let stsc = stsc.ok_or(Error::BoxNotFound(BoxType::StscBox))?;
        let stsz = stsz.ok_or(Error::BoxNotFound(BoxType::StszBox))?;

        if stco.is_none() && co64.is_none() {
            return Err(Error::Box2NotFound(BoxType::StcoBox, BoxType::Co64Box));
        }

        skip_bytes_to(reader, start + size)?;

        Ok(StblBox {
            stsd,
            stts,
            ctts,
            stss,
            stsc,
            stsz,
            stco,
            co64,
        })
    }
}

impl<W: Write> WriteBox<&mut W> for StblBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        self.stsd.write_box(writer)?;
        self.stts.write_box(writer)?;
        if let Some(ref ctts) = self.ctts {
            ctts.write_box(writer)?;
        }
        if let Some(ref stss) = self.stss {
            stss.write_box(writer)?;
        }
        self.stsc.write_box(writer)?;
        self.stsz.write_box(writer)?;
        if let Some(ref stco) = self.stco {
            stco.write_box(writer)?;
        }
        if let Some(ref co64) = self.co64 {
            co64.write_box(writer)?;
        }

        Ok(size)
    }
}
