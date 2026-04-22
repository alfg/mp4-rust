use byteorder::{BigEndian, ReadBytesExt, WriteBytesExt};
use std::{
    convert::TryFrom,
    io::{Read, Seek, Write},
};

use crate::mp4box::*;

#[derive(Debug, Clone, PartialEq, Eq, Default)] // Removed Serialize
pub struct DataBox {
    pub data: Vec<u8>,
    pub data_type: DataType,
}

impl DataBox {
    pub fn get_type(&self) -> BoxType {
        BoxType::DataBox
    }

    pub fn get_size(&self) -> u64 {
        let mut size = HEADER_SIZE;
        size += 4; // data_type
        size += 4; // reserved
        size += self.data.len() as u64;
        size
    }
}

impl Mp4Box for DataBox {
    fn box_type(&self) -> BoxType {
        self.get_type()
    }

    fn box_size(&self) -> u64 {
        self.get_size()
    }

    fn to_json(&self) -> Result<String> {
        // Manually construct JSON to avoid needing Serialize trait on the struct
        let j = serde_json::json!({
            "data_type": format!("{:?}", self.data_type),
            "data_len": self.data.len(),
        });
        Ok(j.to_string())
    }

    fn summary(&self) -> Result<String> {
        let s = format!("type={:?} len={}", self.data_type, self.data.len());
        Ok(s)
    }
}

impl<R: Read + Seek> ReadBox<&mut R> for DataBox {
    fn read_box(reader: &mut R, size: u64) -> Result<Self> {
        let start = box_start(reader)?;

        let data_type = DataType::try_from(reader.read_u32::<BigEndian>()?)?;

        reader.read_u32::<BigEndian>()?; // reserved = 0

        let current = reader.stream_position()?;
        let remaining = (start + size).saturating_sub(current);
        let mut data = vec![0u8; remaining as usize];
        reader.read_exact(&mut data)?;

        Ok(DataBox { data, data_type })
    }
}

impl<W: Write> WriteBox<&mut W> for DataBox {
    fn write_box(&self, writer: &mut W) -> Result<u64> {
        let size = self.box_size();
        BoxHeader::new(self.box_type(), size).write(writer)?;

        writer.write_u32::<BigEndian>(self.data_type.clone() as u32)?;
        writer.write_u32::<BigEndian>(0)?; // reserved = 0
        writer.write_all(&self.data)?;

        Ok(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mp4box::BoxHeader;
    use std::io::Cursor;

    #[test]
    fn test_data() {
        let src_box = DataBox {
            data_type: DataType::Text,
            data: b"test_data".to_vec(),
        };
        let mut buf = Vec::new();
        src_box.write_box(&mut buf).unwrap();
        assert_eq!(buf.len(), src_box.box_size() as usize);

        let mut reader = Cursor::new(&buf);
        let header = BoxHeader::read(&mut reader).unwrap();
        assert_eq!(header.name, BoxType::DataBox);
        assert_eq!(src_box.box_size(), header.size);

        let dst_box = DataBox::read_box(&mut reader, header.size).unwrap();
        assert_eq!(src_box, dst_box);
    }

    #[test]
    fn test_data_empty() {
        let src_box = DataBox::default();
        let mut buf = Vec::new();
        src_box.write_box(&mut buf).unwrap();
        assert_eq!(buf.len(), src_box.box_size() as usize);

        let mut reader = Cursor::new(&buf);
        let header = BoxHeader::read(&mut reader).unwrap();
        assert_eq!(header.name, BoxType::DataBox);
        assert_eq!(src_box.box_size(), header.size);

        let dst_box = DataBox::read_box(&mut reader, header.size).unwrap();
        assert_eq!(src_box, dst_box);
    }
}
