use anyhow::{bail, Result};
use argon2::{password_hash::PasswordHasher, Argon2};

fn main() -> Result<()> {
    let password = std::env::var("ADMIN_PASSWORD")?;
    if password.len() < 16 {
        bail!("Le mot de passe doit faire au moins 16 caractères.");
    }
    let hash = Argon2::default()
        .hash_password(password.as_bytes())?
        .to_string();
    println!("{hash}");
    Ok(())
}
