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
        let size = 86;
        BoxHeader::new(BoxType::JpegBox, size).write(writer)?;

        // 1. VisualSampleEntry (Fixed 78 bytes payload)
        writer.write_all(&[0u8; 6])?;       // reserved
        writer.write_u16::<BigEndian>(1)?;  // data_reference_index (usually 1)

        writer.write_u16::<BigEndian>(0)?;  // pre_defined
        writer.write_u16::<BigEndian>(0)?;  // reserved
        writer.write_all(&[0u8; 12])?;      // pre_defined

        writer.write_u16::<BigEndian>(self.width)?;
        writer.write_u16::<BigEndian>(self.height)?;

        writer.write_u32::<BigEndian>(0x00480000)?; // horizresolution (72 dpi)
        writer.write_u32::<BigEndian>(0x00480000)?; // vertresolution (72 dpi)
        writer.write_u32::<BigEndian>(0)?;          // reserved
        writer.write_u16::<BigEndian>(1)?;          // frame_count (always 1 per sample)

        // 2. Compressor Name (32 bytes total)
        // Format: [1-byte length] + [string] + [padding to 31 bytes]
        let mut compressor = [0u8; 32];
        compressor[0] = 5; // length of "Photo"
        compressor[1..6].copy_from_slice(b"Photo");
        writer.write_all(&compressor)?;

        writer.write_u16::<BigEndian>(24)?; // depth (0x0018)
        writer.write_i16::<BigEndian>(-1)?; // pre_defined

        Ok(size)
    }
}
