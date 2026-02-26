use age::secrecy::SecretString;
use age::{Decryptor, Encryptor};
use std::io::{self, Read, Write};
use zeroize::Zeroizing;

/// Encrypt bytes in memory using a password
pub fn encrypt_data(plaintext: &[u8], password: &str) -> io::Result<Vec<u8>> {
    let encryptor = Encryptor::with_user_passphrase(SecretString::new(password.to_owned().into()));
    let mut encrypted = Vec::new();
    let mut writer = encryptor.wrap_output(&mut encrypted)?;
    writer.write_all(plaintext)?;
    writer.finish()?;
    Ok(encrypted)
}

/// Decrypt bytes in memory using a password
pub fn decrypt_data(ciphertext: &[u8], password: &str) -> io::Result<Zeroizing<Vec<u8>>> {
    let decryptor = Decryptor::new(std::io::BufReader::new(ciphertext))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    let identity = age::scrypt::Identity::new(SecretString::new(password.to_owned().into()));

    let mut reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

    let mut decrypted = Vec::new();
    reader.read_to_end(&mut decrypted)?;
    Ok(Zeroizing::new(decrypted))
}
