//! Split a legacy or v0 transaction into borrowed slices in wire order.

#[derive(Debug, PartialEq, Eq)]
pub enum Field {
    Signatures,
    AccountKeys,
    Blockhash,
    InstructionData,
    // Keep lengths, headers, indices and lookups for exact reconstruction.
    Other,
}

type Result<T> = std::result::Result<T, &'static str>;

fn compact_u16(input: &[u8]) -> Result<(usize, usize)> {
    let mut value = 0;
    for i in 0..3 {
        let byte = *input.get(i).ok_or("truncated compact-u16")?;
        if i > 0 && byte == 0 {
            return Err("noncanonical compact-u16");
        }
        value |= usize::from(byte & 0x7f) << (7 * i);
        if byte < 128 && value <= u16::MAX as usize {
            return Ok((value, i + 1));
        }
    }
    Err("compact-u16 overflow")
}

struct Parser<'a> {
    rest: &'a [u8],
    fields: Vec<(Field, &'a [u8])>,
}

impl Parser<'_> {
    fn take(&mut self, kind: Field, size: usize) -> Result<()> {
        let (bytes, rest) = self
            .rest
            .split_at_checked(size)
            .ok_or("truncated transaction")?;
        self.fields.push((kind, bytes));
        self.rest = rest;
        Ok(())
    }

    fn count(&mut self) -> Result<usize> {
        let (count, size) = compact_u16(self.rest)?;
        self.take(Field::Other, size)?;
        Ok(count)
    }

    fn vector(&mut self, kind: Field, width: usize) -> Result<()> {
        let count = self.count()?;
        self.take(kind, count * width)
    }
}

pub fn parse(bytes: &[u8]) -> Result<Vec<(Field, &[u8])>> {
    use Field::*;
    let mut p = Parser {
        rest: bytes,
        fields: Vec::new(),
    };
    p.vector(Signatures, 64)?;
    let v0 = match p.rest.first().ok_or("missing message header")? {
        0..=127 => false,
        128 => true,
        _ => return Err("unsupported message version"),
    };
    p.take(Other, 3 + usize::from(v0))?; // optional version and message header
    p.vector(AccountKeys, 32)?;
    p.take(Blockhash, 32)?;
    for _ in 0..p.count()? {
        p.take(Other, 1)?; // program index
        p.vector(Other, 1)?; // account indices
        p.vector(InstructionData, 1)?;
    }
    if v0 {
        for _ in 0..p.count()? {
            p.take(Other, 32)?; // lookup table key
            p.vector(Other, 1)?; // writable indices
            p.vector(Other, 1)?; // readonly indices
        }
    }
    if !p.rest.is_empty() {
        return Err("trailing transaction bytes");
    }
    Ok(p.fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_lengths() {
        for (bytes, expected) in [
            (&[0x7f][..], 127),
            (&[0x80, 1], 128),
            (&[0x80, 0x80, 1], 16384),
            (&[0xff, 0xff, 3], 65535),
        ] {
            assert_eq!(compact_u16(bytes), Ok((expected, bytes.len())));
        }
        for bytes in [
            &[0x80][..],
            &[0x80, 0],
            &[0xff, 0xff, 4],
            &[0xff, 0xff, 0x80],
        ] {
            assert!(compact_u16(bytes).is_err());
        }
    }

    // Mainnet slot 300000000, transaction 2052
    // 65GkpbZgekh242wECrLKkQE6L8wtQckJYjGuC1tBAokEPnhFFWjeHWigm2aC2uYrZ9WU1E8zfYT49znvL32k3iCk
    const LEGACY: &str = concat!(
        "01fdc4c967488b51d01f9c4143897ea591c5fdfdee8e16df54b5b9340fd7b33be7b4b40c16009f15",
        "e94f422c0fbf4ef653f5b0138f5dc40c175536b85bd166080d01000103e5a16b6b0aec573a71851a",
        "aef0a92f8405ed3044228786434739d562af6b8194b14e0de55e9fba86396ebfd548cff8c92011ea",
        "c7b75baa9b2d9c6a86f5a17141000000000000000000000000000000000000000000000000000000",
        "000000000034f2c0a55c2ea4e09bf0ea3109b5254d200bac3447882122fbd4eae3c5c0a366010202",
        "00010c020000000852000000000000",
    );

    // Mainnet slot 300000000, transaction 2092
    // 4WpXcqDn34o726Lw3dMxEc33A39eCXJM81tw2hc4iiRB7Srbyfx8LLnHsveCFJtNU2ecDkgTnRvHNUxn498fNFsu
    const V0: &str = concat!(
        "01afc422a868c6d5d1387514b309573d44be949e6060d11eb2a869980ce4de1200054feaf6de6804",
        "fe6c7a92c4a2ab93a8d7f10ecd53f4c4b1e24fe6c9a7c55908800100020465e1e594f56f8b6f31e4",
        "632e5eaeadf6f8ad0aa7493080a5042dc301aff9b021e2f45df2db1130e615cfc5deb7ea943714b3",
        "c4fb713522f02a01171df519c5730306466fe5211732ffecadba72c39be7bc8ce5bbc5f7126b2c43",
        "9b3a4000000007673c8163838f14bae206c18c919e04216d0c2818edf25631c1ba229e8499af30cb",
        "ecae26080d39e67028f7176d3c970dfe8b9a351400bf4f3aa102237b6fe80302000502400d030002",
        "000903a086010000000000030b00090b050c040706080a0169c4000c97d24df1b0550000003d1a6e",
        "431ae3c1e959f6bdeb21378b856081812e218302cc814d0b9a02a681794ea002ae16851677b0020b",
        "8408860622c102856381816e208302cd8121069a02a7813447a002a533843e6ab002408323853e0b",
        "c102fca2e11100000000011253ca4b4396a2ecf0fc08da32ea16b0e5e140b1e7cd47d8a1ede3589e",
        "edf8ac0509060b080a0401030207",
    );

    fn check_fixture(hex: &str, keys: std::ops::Range<usize>, data_lengths: &[usize]) {
        let bytes = hex::decode(hex).unwrap();
        let fields = parse(&bytes).unwrap();
        let rebuilt: Vec<u8> = fields
            .iter()
            .flat_map(|(_, bytes)| bytes.iter().copied())
            .collect();
        assert_eq!(rebuilt, bytes);
        let samples = |kind| {
            fields
                .iter()
                .filter_map(|(k, b)| (*k == kind).then_some(*b))
                .collect::<Vec<_>>()
        };
        assert_eq!(samples(Field::Signatures), [&bytes[1..65]]);
        assert_eq!(samples(Field::AccountKeys), [&bytes[keys.clone()]]);
        assert_eq!(samples(Field::Blockhash), [&bytes[keys.end..keys.end + 32]]);
        assert_eq!(
            samples(Field::InstructionData)
                .iter()
                .map(|b| b.len())
                .collect::<Vec<_>>(),
            data_lengths
        );
    }

    #[test]
    fn legacy() {
        check_fixture(LEGACY, 69..165, &[12]);
    }

    #[test]
    fn v0_with_lookup() {
        check_fixture(V0, 70..198, &[5, 9, 105]);
    }

    #[test]
    fn rejects_truncation_and_trailing_bytes() {
        for fixture in [LEGACY, V0] {
            let mut bytes = hex::decode(fixture).unwrap();
            for end in 0..bytes.len() {
                assert!(
                    parse(&bytes[..end]).is_err(),
                    "accepted prefix of length {end}"
                );
            }
            bytes.push(0);
            assert!(parse(&bytes).is_err());
        }
    }
}
