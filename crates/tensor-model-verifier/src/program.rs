//! The guest program an accepted proof must be about: the tracked file `program.txt`, which records build B's
//! guest of a whole request, `crates/tensor-model-guest`, as it was built for milestone M33 (one program for every
//! model a description names since milestone M28, with the draws and the proofs of work of M33; M27's, recorded on
//! 9 Dec 2026, is at commit `a7ec9be`) and is tracked in `programs/tensor-model-guest`.
//!
//! A copy of crates/verifier/src/program.rs with another header for the file: a change to one is made in the
//! other. SP1 identifies a program by its verifying key, and a compressed proof carries the hash of that key:
//! eight elements of SP1's 31-bit field. The file holds that hash, in SP1's two ways of writing it, beside the
//! size and the SHA-256 of the guest's ELF file that the key was made from. `tensor model-program`
//! (crates/tensor-host) prints the size, the SHA-256 and the second way, and crates/tensor-host/tests/program.rs
//! requires the tracked file to be what that build gives, so the two cannot drift apart.
//!
//! The verifier cannot see the ELF file: a proof does not contain it. The SHA-256 is here so that a reader can
//! tell which build of the guest the key belongs to (the records of milestones M20 to M28 print it in their
//! line `RESULT model_program`).

/// The tracked file.
pub const PROGRAM_FILE: &str = include_str!("../program.txt");

/// What the tracked file says about the recorded guest program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Release of SP1 the key was made with.
    pub sp1: String,
    /// SP1's name for the version of its circuits; every proof file carries it.
    pub circuit: String,
    /// Size of the guest's ELF file in bytes.
    pub elf_bytes: u64,
    /// SHA-256 of the guest's ELF file, hexadecimal.
    pub elf_sha256: String,
    /// The hash of the verifying key: eight field elements, in canonical form.
    pub vkey: [u32; 8],
    /// The same hash as SP1's tools print it.
    pub vkey_bytes32: String,
}

/// The modulus of SP1's field, 2^31 - 2^24 + 1.
pub const FIELD_MODULUS: u32 = 0x7f00_0001;

/// The hash of a verifying key as SP1's tools print it (`HashableKey::bytes32`): the eight
/// elements, each in 31 bits, as one big-endian integer of 32 bytes.
pub fn bytes32(words: &[u32; 8]) -> String {
    // 8 * 31 = 248 bits; the top byte is always zero.
    let mut bytes = [0u8; 32];
    for (w, word) in words.iter().enumerate() {
        for bit in 0..31 {
            if word >> (30 - bit) & 1 == 1 {
                let at = 8 + w * 31 + bit;
                bytes[at / 8] |= 0x80 >> (at % 8);
            }
        }
    }
    let mut out = String::from("0x");
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

impl Program {
    /// Reads the file: lines starting with '#' are comments; every other line is a name and a
    /// value, each name exactly once.
    pub fn parse(text: &str) -> Result<Self, String> {
        let names = [
            "sp1",
            "circuit",
            "elf_bytes",
            "elf_sha256",
            "vkey_hash",
            "vkey_bytes32",
        ];
        let mut values: [Option<String>; 6] = Default::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (name, value) = line
                .split_once(' ')
                .ok_or_else(|| format!("program file: {line:?}"))?;
            let at = names
                .iter()
                .position(|n| *n == name)
                .ok_or_else(|| format!("program file: unknown line {name:?}"))?;
            if values[at].replace(value.to_string()).is_some() {
                return Err(format!("program file: {name} given twice"));
            }
        }
        let mut take = |at: usize| {
            values[at]
                .take()
                .ok_or_else(|| format!("program file: no {} line", names[at]))
        };
        let (sp1, circuit) = (take(0)?, take(1)?);
        let elf_bytes = take(2)?
            .parse()
            .map_err(|e| format!("program file: elf_bytes: {e}"))?;
        let elf_sha256 = take(3)?;
        if elf_sha256.len() != 64 || !elf_sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("program file: elf_sha256 is not 64 hexadecimal digits".to_string());
        }
        let words: Vec<u32> = take(4)?
            .split(' ')
            .map(|w| {
                u32::from_str_radix(w, 16).map_err(|e| format!("program file: vkey_hash: {e}"))
            })
            .collect::<Result<_, _>>()?;
        let vkey: [u32; 8] = words
            .try_into()
            .map_err(|_| "program file: vkey_hash is not eight words".to_string())?;
        if vkey.iter().any(|w| *w >= FIELD_MODULUS) {
            return Err("program file: vkey_hash holds a word outside the field".to_string());
        }
        let vkey_bytes32 = take(5)?;
        if vkey_bytes32 != bytes32(&vkey) {
            return Err("program file: vkey_bytes32 is not vkey_hash".to_string());
        }
        Ok(Program {
            sp1,
            circuit,
            elf_bytes,
            elf_sha256,
            vkey,
            vkey_bytes32,
        })
    }

    /// The recorded program: the tracked file this crate was built with.
    pub fn recorded() -> Self {
        Self::parse(PROGRAM_FILE).expect("the tracked program.txt is well formed (a test reads it)")
    }

    /// The text of the tracked file for a program.
    pub fn format(&self) -> String {
        let words: Vec<String> = self.vkey.iter().map(|w| format!("{w:08x}")).collect();
        format!(
            "# The guest program that an accepted proof must be about: build B's verifier of a whole request,\n\
             # crates/tensor-model-guest (crates/tensor-model-verifier/src/program.rs), one program for every model a\n\
             # description names, of GPT-2's template and of the rotated decoders', in Gemma 3's form (milestone M29) and,\n\
             # since milestone M30 (11 Dec 2026), in Llama 3's; since milestone M33 (13 Dec 2026) with the whole request's\n\
             # draws, three words a coordinate, and its proofs of work (crates/tensor/model/src/draw.rs); since milestone M37\n\
             # (18 Dec 2026) with the request's columns laid out block by block (crates/tensor/model/src/layout.rs) and\n\
             # RMSNorm's quotient held by form. M33's program, which M34 proved and the release v0.2.0 names, is at commit\n\
             # 580aee0 (and at the tag v0.2.0); M30's at 61a87bc, M29's at 65cc899, M28's at 72f5df1; M27's, recorded on\n\
             # 9 Dec 2026, at commit a7ec9be.\n\
             # elf_bytes, elf_sha256: its ELF file, programs/tensor-model-guest, as `tensor model-program` prints them.\n\
             # vkey_hash: SP1's hash of the program's verifying key, eight field elements in hexadecimal;\n\
             # vkey_bytes32: the same hash as SP1's own tools print it (`tensor model-program`, vkey=).\n\
             # crates/tensor-host/tests/program.rs requires this file to be what that build gives.\n\
             sp1 {}\ncircuit {}\nelf_bytes {}\nelf_sha256 {}\nvkey_hash {}\nvkey_bytes32 {}\n",
            self.sp1,
            self.circuit,
            self.elf_bytes,
            self.elf_sha256,
            words.join(" "),
            self.vkey_bytes32
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tracked_file_reads_back_as_it_is() {
        let program = Program::recorded();
        assert_eq!(program.format(), PROGRAM_FILE);
        assert_eq!(program.sp1, "6.10.0");
    }

    #[test]
    fn bytes32_packs_31_bits_per_word() {
        let mut words = [0u32; 8];
        words[7] = 1;
        assert_eq!(bytes32(&words), format!("0x{:064x}", 1));
        words = [0; 8];
        words[6] = 1;
        assert_eq!(bytes32(&words), format!("0x{:064x}", 1u64 << 31));
        words = [0; 8];
        words[5] = 3;
        assert_eq!(bytes32(&words), format!("0x{:064x}", 3u128 << 62));
        // The first word ends at bit 217: 2^30 in it is bit 247, the top bit of the second byte.
        words = [0; 8];
        words[0] = 1 << 30;
        assert_eq!(bytes32(&words), format!("0x0080{}", "0".repeat(60)));
    }

    #[test]
    fn a_damaged_file_is_refused() {
        let good = Program::recorded().format();
        let line = |name: &str| {
            good.lines()
                .find(|l| l.starts_with(&format!("{name} ")))
                .unwrap()
                .to_string()
        };
        // A missing line, a line twice, an unknown line.
        for name in [
            "sp1",
            "circuit",
            "elf_bytes",
            "elf_sha256",
            "vkey_hash",
            "vkey_bytes32",
        ] {
            let without = good.replace(&format!("{}\n", line(name)), "");
            assert!(Program::parse(&without).is_err(), "{name} missing");
            let twice = format!("{good}{}\n", line(name));
            assert!(Program::parse(&twice).is_err(), "{name} twice");
        }
        assert!(Program::parse(&format!("{good}other 1\n")).is_err());
        // A changed word no longer agrees with the other way of writing the hash.
        let vkey = line("vkey_hash");
        let changed = if vkey.ends_with('0') {
            format!("{}1", &vkey[..vkey.len() - 1])
        } else {
            format!("{}0", &vkey[..vkey.len() - 1])
        };
        assert!(Program::parse(&good.replace(&vkey, &changed)).is_err());
        // Seven words; a word outside the field.
        let seven = vkey.rsplit_once(' ').unwrap().0.to_string();
        assert!(Program::parse(&good.replace(&vkey, &seven)).is_err());
        let wide = format!("{seven} ffffffff");
        assert!(Program::parse(&good.replace(&vkey, &wide)).is_err());
    }
}
