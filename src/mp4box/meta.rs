use std::io::{Read, Seek, SeekFrom, Write};

use crate::mp4box::hdlr::HdlrBox;
use crate::mp4box::ilst::IlstBox;
use crate::mp4box::*;

#[derive(Debug, Clone, PartialEq, Eq)] // Removed Serialize and attributes
pub enum MetaBox {
    Mdir {
        ilst: Option<IlstBox>,
    },

    Unknown {
        hdlr: HdlrBox,
        data: Vec<(BoxType, Vec<u8>)>,
    },
}

const MDIR: FourCC = FourCC { value: *b"mdir" };

impl MetaBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::MetaBox
    }

    pub fn get_size(&self) -> u64 {
        let mut size = HEADER_SIZE + HEADER_EXT_SIZE;
        match self {
            Self::Mdir { ilst } => {
                size += HdlrBox::default().box_size();
                if let Some(ilst) = ilst {
                    size += ilst.box_size();
                }
            }
            Self::Unknown { hdlr, data } => {
                size += hdlr.box_size()
                    + data
                        .iter()
                        .map(|(_, data)| data.len() as u64 + HEADER_SIZE)
                        .sum::<u64>()
            }
        }
        size
    }
}

impl Mp4Box for MetaBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        match self {
            Self::Mdir { ilst } => {
                let mut j = serde_json::json!({
                    "hdlr": "mdir"
                });
                if let Some(ilst) = ilst {
                    // Convert inner ilst to Value to avoid string escaping
                    j["ilst"] = serde_json::from_str::<serde_json::Value>(&ilst.to_json()?).unwrap_or_default();
                }
                Ok(j.to_string())
            }
            Self::Unknown { hdlr, data } => {
                // Replicating #[serde(skip)] behavior by only showing minimal info or an empty object
                let j = serde_json::json!({
                    "hdlr": "unknown",
                    "handler_type": format!("{}", hdlr.handler_type),
                    "data_count": data.len()
                });
                Ok(j.to_string())
            }
        }
    }

    fn summary(&self) -> Result<String> {
        let s = match self {
            Self::Mdir { .. } => "hdlr=ilst".to_string(),
            Self::Unknown { hdlr, data } => {
                format!("hdlr={} data_len={}", hdlr.handler_type, data.len())
            }
        };
        Ok(s)
    }
}

impl Default for MetaBox {
    fn default() -> Self {
        Self::Unknown {
            hdlr: Default::default(),
            data: Default::default(),
        }
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for MetaBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let extended_header = reader.read_u32::<BigEndian>()?;
        if extended_header != 0 {
            let possible_hdlr = BoxType::from(reader.read_u32::<BigEndian>()?);
            if possible_hdlr == BoxType::HdlrBox {
                reader.seek(SeekFrom::Current(-8))?;
            } else {
                let v = (extended_header >> 24) as u8;
                return Err(Error::UnsupportedBoxVersion(BoxType::MetaBox, v));
            }
        }

        let mut current = reader.stream_position()?;
        let end = start + size;
        let content_start = current;

        let mut hdlr = None;
        while current < end {
            let header = BoxHeader::read(reader)?;
            let BoxHeader { name, size: s } = header;

            match name {
                BoxType::HdlrBox => {
                    hdlr = Some(HdlrBox::read_box(reader, s)?);
                }
                _ => {
                    skip_box(reader, s)?;
                }
            }
            current = reader.stream_position()?;
        }

        let hdlr = hdlr.ok_or(Error::BoxNotFound(BoxType::HdlrBox))?;

        reader.seek(SeekFrom::Start(content_start))?;
        current = reader.stream_position()?;

        let mut ilst = None;
        match hdlr.handler_type {
            MDIR => {
                while current < end {
                    let header = BoxHeader::read(reader)?;
                    let BoxHeader { name, size: s } = header;
                    match name {
                        BoxType::IlstBox => {
                            ilst = Some(IlstBox::read_box(reader, s)?);
                        }
                        _ => {
                            skip_box(reader, s)?;
                        }
                    }
                    current = reader.stream_position()?;
                }
                Ok(MetaBox::Mdir { ilst })
            }
            _ => {
                let mut data = Vec::new();
                while current < end {
                    let header = BoxHeader::read(reader)?;
                    let BoxHeader { name, size: s } = header;
                    match name {
                        BoxType::HdlrBox => {
                            skip_box(reader, s)?;
                        }
                        _ => {
                            let mut box_data = vec![0; (s - HEADER_SIZE) as usize];
                            reader.read_exact(&mut box_data)?;
                            data.push((name, box_data));
                        }
                    }
                    current = reader.stream_position()?;
                }
                Ok(MetaBox::Unknown { hdlr, data })
            }
        }
    }
}

impl<W: Write> WriteBox<&mut W> for MetaBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        write_box_header_ext(writer, 0, 0)?;

        let hdlr = match self {
            Self::Mdir { .. } => HdlrBox {
                handler_type: MDIR,
                ..Default::default()
            },
            Self::Unknown { hdlr, .. } => hdlr.clone(),
        };
        hdlr.write_box(writer)?;

        match self {
            Self::Mdir { ilst } => {
                if let Some(ilst) = ilst {
                    ilst.write_box(writer)?;
                }
            }
            Self::Unknown { data, .. } => {
                for (box_type, data) in data {
                    BoxHeader::new(*box_type, data.len() as u64 + HEADER_SIZE).write(writer)?;
                    writer.write_all(data)?;
                }
            }
        }
        Ok(size)
    }
}
