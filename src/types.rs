pub trait ToBytes {
    fn to_bytes(&self) -> Vec<u8>;
}

pub struct DNSHeader {
    id: u16,
    flags: u16,
    num_questions: u16,
    num_answers: u16,
    num_authorities: u16,
    num_additionals: u16,
}

impl DNSHeader {
    pub fn new(id: u16, flags: u16, num_questions: u16) -> Self {
        Self {
            id,
            flags,
            num_questions,
            num_answers: 0,
            num_authorities: 0,
            num_additionals: 0,
        }
    }
}

impl ToBytes for DNSHeader {
    fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(12);
        buf.extend_from_slice(&self.id.to_be_bytes());
        buf.extend_from_slice(&self.flags.to_be_bytes());
        buf.extend_from_slice(&self.num_questions.to_be_bytes());
        buf.extend_from_slice(&self.num_answers.to_be_bytes());
        buf.extend_from_slice(&self.num_authorities.to_be_bytes());
        buf.extend_from_slice(&self.num_additionals.to_be_bytes());
        buf
    }
}

pub struct DNSQuestion<'a> {
    name: &'a [u8],
    // Use underscore for keyword
    type_: u16,
    class: u16,
}

impl<'a> DNSQuestion<'a> {
    pub fn new(name: &'a [u8], type_: u16, class: u16) -> Self {
        Self { name, type_, class }
    }
}

impl<'a> ToBytes for DNSQuestion<'a> {
    fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.name.len() + 4);
        buf.extend_from_slice(self.name);
        buf.extend_from_slice(&self.type_.to_be_bytes());
        buf.extend_from_slice(&self.class.to_be_bytes());
        buf
    }
}
