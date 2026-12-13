//! Keys for local builds and tests, made once under out/keys/ and never
//! committed.
//!
//! - `release`: signs update manifests. Its public half goes into every image
//!   as the keyring systemd-pull trusts. It is a development key: release
//!   builds must sign with a key kept off developer machines, and ship its
//!   public half instead.
//! - `untrusted`: a key no image trusts, for the scenario that must refuse.
//! - `tls`: a test CA and a certificate for the test update server
//!   (10.0.2.2, the host as QEMU's user network shows it).

use crate::build::Layout;
use crate::util::run;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Keys {
    /// Key material, on the host: out/keys/.
    dir: PathBuf,
    /// gpg's working folders, in the work tmpfs: gpg-agent puts a socket
    /// there, and the host volume may not take sockets.
    work: PathBuf,
}

pub struct Tls {
    pub ca: PathBuf,
    pub cert: PathBuf,
    pub key: PathBuf,
}

impl Keys {
    pub fn new(layout: &Layout) -> Result<Self> {
        let dir = layout.out.join("keys");
        fs::create_dir_all(&dir)?;
        restrict(&dir)?;
        Ok(Keys {
            dir,
            work: layout.work.clone(),
        })
    }

    /// A gpg home holding key `name`, made on first use and kept as
    /// out/keys/<name>.secret.pgp.
    fn gpg_home(&self, name: &str) -> Result<PathBuf> {
        let home = self.work.join(format!("gpg-{name}"));
        if home.join("pubring.kbx").exists() {
            return Ok(home);
        }
        fs::create_dir_all(&home)?;
        restrict(&home)?;
        let secret = self.dir.join(format!("{name}.secret.pgp"));
        if secret.exists() {
            run(gpg(&home).arg("--import").arg(&secret))?;
        } else {
            println!("  key     {name} (new OpenPGP key in {})", secret.display());
            run(gpg(&home)
                .args(["--passphrase", ""])
                .arg("--quick-generate-key")
                .arg(format!("eQuanticOS {name} key (development) <dev@equantic.tech>"))
                .args(["ed25519", "sign", "never"]))?;
            let output = gpg(&home).arg("--export-secret-keys").output()?;
            if !output.status.success() || output.stdout.is_empty() {
                bail!("could not export the new {name} key");
            }
            fs::write(&secret, output.stdout)?;
            restrict_file(&secret)?;
        }
        Ok(home)
    }

    /// The public half of `name`, as the binary keyring systemd-pull reads.
    pub fn public_keyring(&self, name: &str) -> Result<PathBuf> {
        let home = self.gpg_home(name)?;
        let keyring = self.dir.join(format!("{name}.pgp"));
        let output = gpg(&home).arg("--export").output()?;
        if !output.status.success() || output.stdout.is_empty() {
            bail!("could not export the {name} key");
        }
        fs::write(&keyring, output.stdout)?;
        Ok(keyring)
    }

    /// Writes `<file>.gpg`, a detached binary signature by key `name`.
    pub fn sign(&self, name: &str, file: &Path) -> Result<PathBuf> {
        let home = self.gpg_home(name)?;
        let signature = PathBuf::from(format!("{}.gpg", file.display()));
        run(gpg(&home)
            .arg("--yes")
            .arg("--output")
            .arg(&signature)
            .arg("--detach-sign")
            .arg(file))?;
        Ok(signature)
    }

    pub fn tls(&self) -> Result<Tls> {
        let dir = self.dir.join("tls");
        let tls = Tls {
            ca: dir.join("ca.pem"),
            cert: dir.join("server.pem"),
            key: dir.join("server.key"),
        };
        if tls.cert.exists() {
            return Ok(tls);
        }
        println!("  key     test CA and update server certificate");
        fs::create_dir_all(&dir)?;
        restrict(&dir)?;
        let ca_key = dir.join("ca.key");
        let csr = dir.join("server.csr");
        let ext = dir.join("server.ext");
        run(Command::new("openssl")
            .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256"])
            .args(["-nodes", "-days", "3650", "-subj", "/CN=eQuanticOS test CA"])
            .arg("-keyout")
            .arg(&ca_key)
            .arg("-out")
            .arg(&tls.ca))?;
        run(Command::new("openssl")
            .args(["req", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256"])
            .args(["-nodes", "-subj", "/CN=10.0.2.2"])
            .arg("-keyout")
            .arg(&tls.key)
            .arg("-out")
            .arg(&csr))?;
        fs::write(
            &ext,
            "subjectAltName = IP:10.0.2.2\nextendedKeyUsage = serverAuth\n",
        )?;
        run(Command::new("openssl")
            .args(["x509", "-req", "-days", "3650"])
            .arg("-in")
            .arg(&csr)
            .arg("-CA")
            .arg(&tls.ca)
            .arg("-CAkey")
            .arg(&ca_key)
            .arg("-CAcreateserial")
            .arg("-extfile")
            .arg(&ext)
            .arg("-out")
            .arg(&tls.cert))
        .context("sign the update server certificate")?;
        Ok(tls)
    }
}

fn gpg(home: &Path) -> Command {
    let mut cmd = Command::new("gpg");
    cmd.arg("--homedir")
        .arg(home)
        .args(["--batch", "--quiet", "--pinentry-mode", "loopback"]);
    cmd
}

fn restrict(dir: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    Ok(())
}

fn restrict_file(file: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o600))?;
    Ok(())
}
