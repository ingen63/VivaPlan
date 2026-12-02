//! #270: `beta-token`, the developer tool for the beta tokens: creates the key pair and issues tokens. It is not part of
//! the installation packages (`tools/cli-sidecar.mjs` copies only `vivaplan`). Instructions: `docs/ENTWICKLUNG.md`,
//! section «Beta-Token».

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use engine::beta;

const USAGE: &str = "beta-token – key pair and beta tokens of VivaPlan (developer tool, not shipped)

  beta-token keygen --out <file>
      creates a new key pair: writes the private key into <file> (outside the repository, never shared) and prints the
      public key for PUBLIC_KEY in crates/engine/src/beta.rs
  beta-token issue --key <file> --who <initials> --until <YYYY-MM-DD> [--id <id>]
      prints a token for the tester with the initials, redeemable until the date (inclusive); without --id a random one
  beta-token check <token> [--public <key>] [--today <YYYY-MM-DD>]
      checks a token against the built-in public key (or <key>) and shows its content
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args, &repo_root()) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Root of the repository the tool was built from; the private key must not be written below it.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs a command; the text for the standard output.
fn run(args: &[String], repo: &Path) -> Result<String, String> {
    let opt = |name: &str| args.windows(2).find(|w| w[0] == name).map(|w| w[1].as_str());
    match args.first().map(String::as_str) {
        Some("keygen") => {
            let out = opt("--out").ok_or("keygen needs --out <file>")?;
            keygen(Path::new(out), repo, &random_bytes()?)
        }
        Some("issue") => {
            let key = opt("--key").ok_or("issue needs --key <file>")?;
            let who = opt("--who").ok_or("issue needs --who <initials>")?;
            let until = opt("--until").ok_or("issue needs --until <YYYY-MM-DD>")?;
            let text = std::fs::read_to_string(key).map_err(|e| format!("{key}: {e}"))?;
            let seed =
                beta::parse_private_key(&text).ok_or(format!("{key}: not a private key of beta-token keygen"))?;
            let id = match opt("--id") {
                Some(id) => id.to_string(),
                None => random_id(&random_bytes()?),
            };
            let token = beta::issue(&seed, &id, who, until).map_err(|m| m.text().to_string())?;
            Ok(format!("{token}\n"))
        }
        Some("check") => {
            let token = args.get(1).ok_or("check needs a token")?;
            let key = match opt("--public") {
                Some(hex) => {
                    Some(beta::parse_key(hex).ok_or("--public: not a public key (64 hexadecimal characters)")?)
                }
                None => beta::key(),
            };
            let today = opt("--today").map_or_else(beta::today, str::to_string);
            let claims = beta::verify(token, key.as_ref()).map_err(|m| m.text().to_string())?;
            let redeemable = match beta::redeem(token, key.as_ref(), &today) {
                Ok(_) => "yes".to_string(),
                Err(m) => format!("no – {}", m.text()),
            };
            Ok(format!(
                "valid: id {}, initials {}, redeemable until {} (inclusive)\nredeemable on {today}: {redeemable}\n",
                claims.id,
                claims.who,
                beta::swiss_date(&claims.until)
            ))
        }
        Some("--help" | "-h" | "help") => Ok(USAGE.to_string()),
        _ => Err(format!("unknown command\n\n{USAGE}")),
    }
}

/// Writes a new private key into `out` (not below `repo`, never over an existing file) and returns the instructions
/// with the public key.
fn keygen(out: &Path, repo: &Path, seed: &[u8; 32]) -> Result<String, String> {
    if out.exists() {
        return Err(format!("{} exists already; it is not replaced", out.display()));
    }
    let folder = match out.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(p) => p.to_path_buf(),
        None => std::env::current_dir().map_err(|e| e.to_string())?,
    };
    let folder = std::fs::canonicalize(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    if let Ok(repo) = std::fs::canonicalize(repo) {
        if folder.starts_with(&repo) {
            return Err(format!(
                "{} is inside the repository {}; keep the private key outside of it",
                out.display(),
                repo.display()
            ));
        }
    }
    let (private, public) = beta::key_pair(seed);
    let text = format!("# VivaPlan beta tokens: private key. Never into the repository, never share it.\n{private}\n");
    write_private(out, &text).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(format!(
        "Private key written to {}.\nPublic key (put it into PUBLIC_KEY in crates/engine/src/beta.rs):\n{public}\n",
        out.display()
    ))
}

/// Writes the key file, readable only by its owner where the system knows that.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    std::io::Write::write_all(&mut options.open(path)?, text.as_bytes())
}

/// 32 random bytes of the operating system (`/dev/urandom`; macOS and Linux only, the tool is not shipped).
#[cfg(not(unix))]
fn random_bytes() -> Result<[u8; 32], String> {
    Err("no random numbers: keygen and issue without --id need /dev/urandom (macOS or Linux)".into())
}

/// 32 random bytes of the operating system (`/dev/urandom`; macOS and Linux only, the tool is not shipped).
#[cfg(unix)]
fn random_bytes() -> Result<[u8; 32], String> {
    let mut b = [0; 32];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .map_err(|e| format!("no random numbers (/dev/urandom): {e}"))?;
    Ok(b)
}

/// Identifier of a token from random bytes: 6 upper case hexadecimal characters.
fn random_id(bytes: &[u8; 32]) -> String {
    bytes[..3].iter().map(|b| format!("{b:02X}")).collect()
}

#[cfg(test)]
// Crate root of its own binary: without the path, `mod tests;` would look for src/tests.rs.
#[path = "beta_token/tests.rs"]
mod tests;
