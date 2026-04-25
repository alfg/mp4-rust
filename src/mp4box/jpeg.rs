use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};

use std::io::{Read, Seek, Write};

use crate::mp4box::*;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JpegBox {
    pub width: u16,
    pub height: u16,
}

impl JpegBox {
    pub fn new(config: &VisualConfig) -> Self {
        Self {
            width: config.width,
            height: config.height,
        }
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for JpegBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        reader.read_u32::<BigEndian>()?; // skip reserved
        reader.read_u32::<BigEndian>()?; // skip data_ref
        reader.read_exact(&mut [0u8; 16])?; // Fixed: use read_exact

        let width = reader.read_u16::<BigEndian>()?;
        let height = reader.read_u16::<BigEndian>()?;

        skip_bytes_to(reader, start + size)?;
        Ok(JpegBox { width, height })
    }
}

impl<W: Write> WriteBox<&mut W> for JpegBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = 86;
        BoxHeader::new(BoxType::JpegBox, size).write(writer)?;
        writer.write_all(&[0u8; 24])?;
        writer.write_u16::<BigEndian>(self.width)?;
        writer.write_u16::<BigEndian>(self.height)?;
        writer.write_all(&[0u8; 46])?;
        Ok(size)
    }
}
