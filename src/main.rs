use sigmaos_disk_encryption::{Cipher, DiskEncryptionManager, EncryptedVolume, KeySlot, Keyfile};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/disk-encryption.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/disk-encryption.json"))
}

fn parse_cipher(s: &str) -> Cipher {
    match s {
        "aes-xts" => Cipher::AesXts,
        "aes-cbc" => Cipher::AesCbc,
        "twofish" => Cipher::Twofish,
        "serpent" => Cipher::Serpent,
        _ => Cipher::AesXts,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!(
            "Commands: add-volume, remove-volume, list-volumes, add-keyfile, list-keyfiles, path"
        );
        process::exit(1);
    }

    let mut mgr = DiskEncryptionManager::new(state_path())?;

    match args[1].as_str() {
        "add-volume" => {
            if args.len() < 7 {
                eprintln!(
                    "Usage: {} add-volume <id> <device> <mapper> <cipher> <key-size>",
                    args[0]
                );
                process::exit(1);
            }
            let volume = EncryptedVolume {
                id: args[2].clone(),
                device_path: PathBuf::from(&args[3]),
                mapper_name: args[4].clone(),
                cipher: parse_cipher(&args[5]),
                key_size: args[6].parse()?,
                key_slots: vec![],
                auto_unlock: false,
                created_at: chrono::Utc::now(),
            };
            mgr.add_volume(volume);
            mgr.save()?;
            println!("Volume added");
        }
        "remove-volume" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-volume <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_volume(&args[2])?;
            mgr.save()?;
            println!("Volume removed");
        }
        "list-volumes" => {
            for v in mgr.volumes.values() {
                println!(
                    "{} {} - {:?} - key-size: {} - auto-unlock: {}",
                    v.id,
                    v.device_path.display(),
                    v.cipher,
                    v.key_size,
                    v.auto_unlock
                );
            }
        }
        "add-keyfile" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add-keyfile <id> <path> <volume>", args[0]);
                process::exit(1);
            }
            mgr.add_keyfile(Keyfile {
                id: args[2].clone(),
                path: PathBuf::from(&args[3]),
                volume_id: args[4].clone(),
                permissions: "600".to_string(),
            });
            mgr.save()?;
            println!("Keyfile added");
        }
        "list-keyfiles" => {
            for k in &mgr.keyfiles {
                println!(
                    "{} {} - volume: {} - perms: {}",
                    k.id,
                    k.path.display(),
                    k.volume_id,
                    k.permissions
                );
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
