//! Pure, versioned payload contract for encrypted Through the Days backups.

use zeroize::Zeroizing;

const MAGIC: &[u8] = b"THROUGH-THE-DAYS\0BACKUP\0";
const FORMAT_VERSION: u8 = 1;
const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";
const MINIMUM_PASSPHRASE_CHARACTERS: usize = 12;
pub const MAXIMUM_WORK_FACTOR: u8 = 22;
pub const MAXIMUM_IMAGE_BYTES: u64 = 1 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatError {
    Passphrase,
    Envelope,
    SqliteImage,
}

pub fn validate_passphrase(passphrase: &str) -> Result<(), FormatError> {
    if passphrase.chars().count() < MINIMUM_PASSPHRASE_CHARACTERS {
        Err(FormatError::Passphrase)
    } else {
        Ok(())
    }
}

pub fn maximum_plaintext_bytes() -> u64 {
    MAXIMUM_IMAGE_BYTES + MAGIC.len() as u64 + 1
}

pub fn wrap_image(image: &[u8]) -> Result<Zeroizing<Vec<u8>>, FormatError> {
    if !is_sqlite_image(image) {
        return Err(FormatError::SqliteImage);
    }
    let mut plaintext = Zeroizing::new(Vec::with_capacity(MAGIC.len() + 1 + image.len()));
    plaintext.extend_from_slice(MAGIC);
    plaintext.push(FORMAT_VERSION);
    plaintext.extend_from_slice(image);
    normalise_file_format(&mut plaintext[MAGIC.len() + 1..]);
    Ok(plaintext)
}

pub fn unwrap_image(plaintext: &[u8]) -> Result<&[u8], FormatError> {
    let image = match plaintext.strip_prefix(MAGIC).and_then(<[u8]>::split_first) {
        Some((&FORMAT_VERSION, image)) => image,
        _ => return Err(FormatError::Envelope),
    };
    if !is_sqlite_image(image) {
        return Err(FormatError::SqliteImage);
    }
    Ok(image)
}

pub fn is_sqlite_image(image: &[u8]) -> bool {
    image.len() >= 100 && image.starts_with(SQLITE_HEADER)
}

pub fn normalise_file_format(image: &mut [u8]) {
    image[18] = 1;
    image[19] = 1;
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "failed fixtures are failed tests")]
mod tests {
    use super::*;

    #[test]
    fn wrap_and_unwrap_preserve_the_sqlite_image_layout() {
        let mut image = vec![0; 100];
        image[..SQLITE_HEADER.len()].copy_from_slice(SQLITE_HEADER);
        image[18] = 2;
        image[19] = 2;
        let plaintext = wrap_image(&image).unwrap();
        let restored = unwrap_image(&plaintext).unwrap();
        assert_eq!(&restored[..18], &image[..18]);
        assert_eq!(restored[18], 1);
        assert_eq!(restored[19], 1);
    }

    #[test]
    fn rejects_short_passphrases_and_unknown_envelopes() {
        assert_eq!(
            validate_passphrase("too short"),
            Err(FormatError::Passphrase)
        );
        assert!(validate_passphrase("a portable synthetic passphrase").is_ok());
        assert_eq!(unwrap_image(b"unknown"), Err(FormatError::Envelope));
    }
}
