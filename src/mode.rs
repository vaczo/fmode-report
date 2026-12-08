//! Permission bit parsing, normalization, and symbolic rendering.

pub const PERM_MASK: u32 = 0o777;
pub const SPECIAL_MASK: u32 = 0o7000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    bits: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModeError {
    Empty,
    TooLong(usize),
    BadDigit(char),
    OutOfRange(u32),
}

impl std::fmt::Display for ModeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModeError::Empty => write!(f, "mode spec is empty"),
            ModeError::TooLong(len) => write!(f, "mode spec has {len} digits, expected at most 4"),
            ModeError::BadDigit(ch) => write!(f, "unexpected character in mode spec: {ch}"),
            ModeError::OutOfRange(bits) => write!(f, "mode {bits:o} exceeds 0o7777"),
        }
    }
}

impl Mode {
    pub fn from_bits(bits: u32) -> Result<Self, ModeError> {
        if bits & !(PERM_MASK | SPECIAL_MASK) != 0 {
            return Err(ModeError::OutOfRange(bits));
        }
        Ok(Mode { bits })
    }

    pub fn from_octal(raw: &str) -> Result<Self, ModeError> {
        let trimmed = raw.trim();
        let digits = trimmed.strip_prefix("0o").unwrap_or(trimmed);
        if digits.is_empty() {
            return Err(ModeError::Empty);
        }
        if digits.len() > 4 {
            return Err(ModeError::TooLong(digits.len()));
        }
        let mut bits = 0u32;
        for ch in digits.chars() {
            let value = ch.to_digit(8).ok_or(ModeError::BadDigit(ch))?;
            bits = bits * 8 + value;
        }
        Mode::from_bits(bits)
    }

    pub fn bits(&self) -> u32 {
        self.bits
    }

    pub fn permissions(&self) -> u32 {
        self.bits & PERM_MASK
    }

    pub fn normalized(&self) -> Self {
        Mode { bits: self.bits & (PERM_MASK | SPECIAL_MASK) }
    }

    pub fn apply_umask(&self, mask: u32) -> Self {
        Mode { bits: self.bits & !(mask & PERM_MASK) }
    }

    pub fn octal(&self) -> String {
        format!("{:04o}", self.bits)
    }

    pub fn symbolic(&self) -> String {
        let mut out = String::with_capacity(9);
        let triplets = [
            (0o400, 0o200, 0o100, 0o4000),
            (0o040, 0o020, 0o010, 0o2000),
            (0o004, 0o002, 0o001, 0o1000),
        ];
        for (index, (read, write, exec, special)) in triplets.iter().enumerate() {
            out.push(if self.bits & read != 0 { 'r' } else { '-' });
            out.push(if self.bits & write != 0 { 'w' } else { '-' });
            let executable = self.bits & exec != 0;
            let flagged = self.bits & special != 0;
            let is_sticky = index == 2;
            out.push(match (executable, flagged) {
                (true, true) => if is_sticky { 't' } else { 's' },
                (false, true) => if is_sticky { 'T' } else { 'S' },
                (true, false) => 'x',
                (false, false) => '-',
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_octal() {
        assert_eq!(Mode::from_octal("755").unwrap().bits(), 0o755);
        assert_eq!(Mode::from_octal("0755").unwrap().octal(), "0755");
        assert_eq!(Mode::from_octal("0o644").unwrap().bits(), 0o644);
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(Mode::from_octal(""), Err(ModeError::Empty));
        assert_eq!(Mode::from_octal("789"), Err(ModeError::BadDigit('8')));
        assert_eq!(Mode::from_octal("10000"), Err(ModeError::TooLong(5)));
        assert_eq!(Mode::from_bits(0o10000), Err(ModeError::OutOfRange(0o10000)));
    }

    #[test]
    fn renders_symbolic_triplets() {
        assert_eq!(Mode::from_octal("644").unwrap().symbolic(), "rw-r--r--");
        assert_eq!(Mode::from_octal("755").unwrap().symbolic(), "rwxr-xr-x");
        assert_eq!(Mode::from_octal("000").unwrap().symbolic(), "---------");
    }

    #[test]
    fn renders_special_bits() {
        assert_eq!(Mode::from_octal("4755").unwrap().symbolic(), "rwsr-xr-x");
        assert_eq!(Mode::from_octal("2644").unwrap().symbolic(), "rw-r-Sr--");
        assert_eq!(Mode::from_octal("1777").unwrap().symbolic(), "rwxrwxrwt");
    }

    #[test]
    fn umask_clears_permission_bits() {
        let mode = Mode::from_octal("777").unwrap();
        assert_eq!(mode.apply_umask(0o022).octal(), "0755");
        assert_eq!(mode.apply_umask(0o077).octal(), "0700");
    }
}
