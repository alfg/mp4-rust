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

impl Mp4Box for JpegBox {
    fn box_type(&self) -> BoxType {
        BoxType::JpegBox
    }

    fn box_size(&self) -> u64 {
        86
    }

    fn to_json(&self) -> Result<String> {
        Ok(serde_json::json!({
            "width": self.width,
            "height": self.height,
        })
        .to_string())
    }

    fn summary(&self) -> Result<String> {
        Ok(format!("{}x{}", self.width, self.height))
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for JpegBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        // VisualSampleEntry header (part of stsd entry)
        reader.read_exact(&mut [0u8; 6])?; // reserved
        let _data_ref_index = reader.read_u16::<BigEndian>()?;

        reader.read_u16::<BigEndian>()?; // pre_defined
        reader.read_u16::<BigEndian>()?; // reserved
        reader.read_exact(&mut [0u8; 12])?; // pre_defined

        let width = reader.read_u16::<BigEndian>()?;
        let height = reader.read_u16::<BigEndian>()?;

        skip_bytes_to(reader, start + size)?;
        Ok(JpegBox { width, height })
    }
}

impl<W: Write> WriteBox<&mut W> for JpegBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        // BoxHeader (8 bytes) + VisualSampleEntry (78 bytes) = 86 bytes total
        let size = 86;
        BoxHeader::new(BoxType::JpegBox, size).write(writer)?;

        // --- Start of VisualSampleEntry (78 bytes) ---

        // 1. Reserved & Data Reference Index (8 bytes)
        writer.write_all(&[0u8; 6])?; // 6 bytes reserved
        writer.write_u16::<BigEndian>(1)?; // 2 bytes dref index

        // 2. Pre-defined & Reserved (16 bytes)
        writer.write_u16::<BigEndian>(0)?; // 2 bytes pre_defined
        writer.write_u16::<BigEndian>(0)?; // 2 bytes reserved
        writer.write_all(&[0u8; 12])?; // 12 bytes pre_defined (3x4)

        // 3. Dimensions (4 bytes)
        writer.write_u16::<BigEndian>(self.width)?;
        writer.write_u16::<BigEndian>(self.height)?;

        // 4. Resolution (8 bytes)
        writer.write_u32::<BigEndian>(0x00480000)?; // horizresolution
        writer.write_u32::<BigEndian>(0x00480000)?; // vertresolution

        // 5. Reserved & Frame Count (6 bytes)
        writer.write_u32::<BigEndian>(0)?; // 4 bytes reserved
        writer.write_u16::<BigEndian>(1)?; // 2 bytes frame_count (1 frame per sample)

        // 6. Compressor Name (32 bytes)
        let mut compressor = [0u8; 32];
        let label = b"Photo - JPEG";
        compressor[0] = label.len() as u8;
        compressor[1..1 + label.len()].copy_from_slice(label);
        writer.write_all(&compressor)?;

        // 7. Depth & Pre-defined (4 bytes)
        writer.write_u16::<BigEndian>(0x0018)?; // depth
        writer.write_i16::<BigEndian>(-1)?; // pre_defined

        Ok(size)
    }
}
