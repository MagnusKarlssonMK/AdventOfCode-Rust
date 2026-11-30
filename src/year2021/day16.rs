//! # 2021 day 16 - Packet Decoder
use crate::aoc_util::error::AocError;
use std::{cmp::Ordering, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve()?;
    Ok((p1.to_string(), p2.to_string()))
}

enum PacketType {
    Sum,
    Product,
    Min,
    Max,
    LiteralValue,
    GreaterThan,
    LessThan,
    Equals,
}

impl TryFrom<u64> for PacketType {
    type Error = AocError;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(PacketType::Sum),
            1 => Ok(PacketType::Product),
            2 => Ok(PacketType::Min),
            3 => Ok(PacketType::Max),
            4 => Ok(PacketType::LiteralValue),
            5 => Ok(PacketType::GreaterThan),
            6 => Ok(PacketType::LessThan),
            7 => Ok(PacketType::Equals),
            _ => Err(AocError::Invalid(format!("invalid packet type: {value}"))), // should be impossible since we're decoding from 3 bits
        }
    }
}

enum Packet {
    Literal {
        version: u8,
        value: u64,
    },
    Operator {
        version: u8,
        packet_type: PacketType,
        packets: Vec<Self>,
    },
}

impl Packet {
    fn version_sum(&self) -> u64 {
        match self {
            Packet::Literal {
                version: v,
                value: _,
            } => *v as u64,
            Packet::Operator {
                version: v,
                packet_type: _,
                packets: p,
            } => *v as u64 + p.iter().map(|x| x.version_sum()).sum::<u64>(),
        }
    }

    fn comparison(packets: &[Packet], expected: Ordering) -> Result<u64, AocError> {
        let mut values = packets.iter().map(Packet::get_value);
        let missing = || {
            AocError::Invalid(
                "comparison operator needs two subpackets".to_string(),
            )
        };
        let left = values.next().ok_or_else(missing)??;
        let right = values.next().ok_or_else(missing)??;
        Ok(u64::from(left.cmp(&right) == expected))
    }

    fn get_value(&self) -> Result<u64, AocError> {
        match self {
            Packet::Literal {
                version: _,
                value: v,
            } => Ok(*v),
            Packet::Operator {
                version: _,
                packet_type,
                packets,
            } => match packet_type {
                PacketType::Sum => Ok(packets
                    .iter()
                    .map(|p| p.get_value())
                    .sum::<Result<_, _>>()?),
                PacketType::Product => Ok(packets
                    .iter()
                    .map(|p| p.get_value())
                    .product::<Result<_, _>>()?),
                PacketType::Min => packets
                    .iter()
                    .map(Packet::get_value)
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .min()
                    .ok_or_else(|| AocError::Invalid("min operator has no subpackets".to_string())),
                PacketType::Max => packets
                    .iter()
                    .map(Packet::get_value)
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .max()
                    .ok_or_else(|| AocError::Invalid("max operator has no subpackets".to_string())),
                PacketType::GreaterThan => Self::comparison(packets, Ordering::Greater),
                PacketType::LessThan => Self::comparison(packets, Ordering::Less),
                PacketType::Equals => Self::comparison(packets, Ordering::Equal),
                PacketType::LiteralValue => Err(AocError::Invalid(
                    "operator packet can't have literal packet type".to_string(),
                )),
            },
        }
    }
}

struct InputData {
    bits: Vec<u8>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bits = s
            .chars()
            .try_fold(Vec::with_capacity(s.len() * 4), |mut bits, c| {
                let v = c
                    .to_digit(16)
                    .ok_or_else(|| AocError::Invalid(format!("invalid hex digit: {c}")))?;
                for i in (0..4).rev() {
                    bits.push(((v >> i) & 1) as u8);
                }
                Ok::<_, AocError>(bits)
            })?;
        Ok(Self { bits })
    }
}

impl InputData {
    fn read_bits(&self, idx: &mut usize, len: usize) -> Result<u64, AocError> {
        let mut value = 0;
        for _ in 0..len {
            value <<= 1;
            value += *self
                .bits
                .get(*idx)
                .ok_or_else(|| AocError::Invalid("truncated packet".to_string()))?
                as u64;
            *idx += 1;
        }
        Ok(value)
    }

    fn decode_packet(&self, idx: &mut usize) -> Result<Packet, AocError> {
        let version = self.read_bits(idx, 3)? as u8;
        let packet_type = self.read_bits(idx, 3)?;
        let packet_type = PacketType::try_from(packet_type)?;

        match packet_type {
            PacketType::LiteralValue => {
                let value = self.decode_value(idx)?;
                Ok(Packet::Literal { version, value })
            }
            _ => {
                let length_type = self.read_bits(idx, 1)?;
                let mut packets = Vec::new();
                if length_type == 0 {
                    let subpacket_length = self.read_bits(idx, 15)? as usize;
                    let end_idx = *idx + subpacket_length;
                    while *idx < end_idx {
                        let subpacket = self.decode_packet(idx)?;
                        packets.push(subpacket);
                    }
                } else {
                    let subpackets = self.read_bits(idx, 11)?;
                    for _ in 0..subpackets {
                        let subpacket = self.decode_packet(idx)?;
                        packets.push(subpacket);
                    }
                }
                Ok(Packet::Operator {
                    version,
                    packet_type,
                    packets,
                })
            }
        }
    }

    fn decode_value(&self, idx: &mut usize) -> Result<u64, AocError> {
        let mut value = 0;
        let mut prefix = 1;
        while prefix > 0 {
            prefix = self.read_bits(idx, 1)?;
            value <<= 4;
            value += self.read_bits(idx, 4)?;
        }
        Ok(value)
    }

    fn solve(&self) -> Result<(u64, u64), AocError> {
        let packet = self.decode_packet(&mut 0)?;
        Ok((packet.version_sum(), packet.get_value()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part1(input: &str) -> u64 {
        input.parse::<InputData>().unwrap().solve().unwrap().0
    }

    fn part2(input: &str) -> u64 {
        input.parse::<InputData>().unwrap().solve().unwrap().1
    }

    fn bits(value: u64, width: usize) -> Vec<u8> {
        (0..width)
            .rev()
            .map(|i| ((value >> i) & 1) as u8)
            .collect()
    }

    fn literal_packet(version: u64, value: u8) -> Vec<u8> {
        let mut result = bits(version, 3);
        result.extend(bits(4, 3));
        result.push(0);
        result.extend(bits(value as u64, 4));
        result
    }

    fn operator_packet(version: u64, type_id: u64, payload: Vec<u8>, count: Option<u64>) -> Vec<u8> {
        let mut result = bits(version, 3);
        result.extend(bits(type_id, 3));
        if let Some(count) = count {
            result.push(1);
            result.extend(bits(count, 11));
        } else {
            result.push(0);
            result.extend(bits(payload.len() as u64, 15));
        }
        result.extend(payload);
        result
    }

    #[test]
    fn part1_official_1() {
        assert_eq!(part1("8A004A801A8002F478"), 16);
        assert_eq!(part1("620080001611562C8802118E34"), 12);
        assert_eq!(part1("C0015000016115A2E0802F182340"), 23);
        assert_eq!(part1("A0016C880162017C3686B18A3D4780"), 31);
    }

    #[test]
    fn part2_official_1() {
        assert_eq!(part2("C200B40A82"), 3);
        assert_eq!(part2("04005AC33890"), 54);
        assert_eq!(part2("880086C3E88112"), 7);
        assert_eq!(part2("CE00C43D881120"), 9);
        assert_eq!(part2("D8005AC2A8F0"), 1);
        assert_eq!(part2("F600BC2D8F"), 0);
        assert_eq!(part2("9C005AC2F8F0"), 0);
        assert_eq!(part2("9C0141080250320F1802104A08"), 1);
    }

    #[test]
    fn invalid_hex_digit() {
        assert!(matches!(
            "G".parse::<InputData>(),
            Err(AocError::Invalid(_))
        ));
    }

    #[test]
    fn truncated_packet_is_invalid() {
        let solution_data: InputData = "8".parse().unwrap();
        assert!(matches!(solution_data.solve(), Err(AocError::Invalid(_))));
    }

    #[test]
    fn min_max_operators_need_subpackets() {
        for type_id in [2, 3] {
            let solution_data = InputData {
                bits: operator_packet(1, type_id, Vec::new(), Some(0)),
            };
            assert!(matches!(solution_data.solve(), Err(AocError::Invalid(_))));
        }
    }

    #[test]
    fn comparison_operators_need_two_subpackets() {
        for type_id in [5, 6, 7] {
            let solution_data = InputData {
                bits: operator_packet(1, type_id, literal_packet(0, 1), Some(1)),
            };
            assert!(matches!(solution_data.solve(), Err(AocError::Invalid(_))));
        }
    }
}
