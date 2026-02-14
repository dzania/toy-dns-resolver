use rand;

use crate::types::{DNSHeader, DNSQuestion, ToBytes};

const TYPE_A: u8 = 1;
const CLASS_IN: u8 = 1;

fn encode_dns_name(domain_name: &str) -> Vec<u8> {
    let mut result = domain_name
        .split('.')
        .flat_map(|part| std::iter::once(part.len() as u8).chain(part.bytes()))
        .collect::<Vec<u8>>();
    result.push(0);
    result
}

pub fn build_query(domain_name: &str, record_type: u16) -> Vec<u8> {
    let name = encode_dns_name(domain_name);
    let id = rand::random_range(0..65535);
    // Set the flags to recursion desried
    let flags = 1 << 8;

    let num_questions = 1;
    let header = DNSHeader::new(id, flags, num_questions);
    let question = DNSQuestion::new(&name, record_type, CLASS_IN.into());
    let mut buf = header.to_bytes();
    buf.extend(question.to_bytes());
    buf
}
