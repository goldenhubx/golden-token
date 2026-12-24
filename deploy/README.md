# Déploiement sur VM Oracle

Architecture : VM Ubuntu, Caddy pour HTTPS, application Axum en `systemd` sur `127.0.0.1:3000`, SQLite sur un volume persistant et backup quotidien.

## 1. Préparer la VM Oracle

- Crée une VM Always Free en Ubuntu dans ta home region.
- Ajoute un block volume pour `/var/lib/golden-token`.
- Ouvre les ports 22, 80 et 443 dans la security list.
- Crée un enregistrement DNS `A` entre ton domaine et l’IP publique de la VM.

## 2. Installer les prérequis

```bash
sudo apt update
sudo apt install -y curl git build-essential pkg-config libssl-dev sqlite3 gnupg debian-keyring debian-archive-keyring apt-transport-https
curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/gpg.key' | sudo gpg --dearmor -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg
curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/debian/ubuntu/nomerge.list' | sudo tee /etc/apt/sources.list.d/caddy-stable.list
sudo apt update
sudo apt install -y caddy
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

### Variante Oracle Linux 9

Si tu utilises Oracle Linux 9, connecte-toi avec l’utilisateur `opc` et installe les prérequis avec :

```bash
sudo dnf update -y
sudo dnf install -y curl git gcc make openssl-devel pkgconf-pkg-config sqlite gnupg2
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
sudo dnf install -y dnf-plugins-core
sudo dnf copr enable @caddy/caddy
sudo dnf install -y caddy
```

## 3. Créer l’utilisateur et récupérer le projet

```bash
id golden-token &>/dev/null || sudo useradd --system --user-group --home-dir /opt/golden-token --create-home --shell /sbin/nologin golden-token
sudo install -d -o golden-token -g golden-token /var/lib/golden-token /var/backups/golden-token /etc/golden-token
sudo git clone https://github.com/goldenhubx/golden-token.git /opt/golden-token
sudo chown -R "$USER":"$USER" /opt/golden-token
cd /opt/golden-token
cargo build --release
sudo chown -R golden-token:golden-token /opt/golden-token
```

## 4. Configurer l’application

```bash
sudo install -m 600 -o golden-token -g golden-token /dev/null /etc/golden-token/golden-token.env
sudoedit /etc/golden-token/golden-token.env
```

Utilise le contenu de `deploy/golden-token.env.example`, avec ton domaine et ton hash Argon2id. Pour générer le hash :

```bash
cd /opt/golden-token
read -s -p "Mot de passe admin : " ADMIN_PASSWORD; echo
export ADMIN_PASSWORD
cargo run --release --bin hash-password
unset ADMIN_PASSWORD
```

Copie le hash affiché dans `ADMIN_PASSWORD_HASH`, sans le committer dans Git.

## 5. Démarrer l’application

```bash
sudo cp /opt/golden-token/deploy/golden-token.service /etc/systemd/system/golden-token.service
sudo systemctl daemon-reload
sudo systemctl enable --now golden-token
sudo systemctl status golden-token
```

## 6. Configurer Caddy

```bash
sudo cp /opt/golden-token/deploy/Caddyfile /etc/caddy/Caddyfile
sudoedit /etc/caddy/Caddyfile
sudo systemctl enable --now caddy
```

Remplace `blog.example.com` par ton domaine. Caddy génère automatiquement le certificat HTTPS.

## 7. Installer les backups

```bash
sudo install -m 755 /opt/golden-token/deploy/backup.sh /usr/local/sbin/golden-token-backup
sudo cp /opt/golden-token/deploy/golden-token-backup.service /etc/systemd/system/golden-token-backup.service
sudo cp /opt/golden-token/deploy/golden-token-backup.timer /etc/systemd/system/golden-token-backup.timer
sudo systemctl daemon-reload
sudo systemctl enable --now golden-token-backup.timer
sudo -u golden-token /usr/local/sbin/golden-token-backup
ls -l /var/backups/golden-token
```

Le timer lance une sauvegarde quotidienne et conserve 7 backups.

## 8. Vérifier le déploiement

```bash
curl -I https://ton-domaine.example
curl -I https://ton-domaine.example/admin/login
journalctl -u golden-token -f
journalctl -u caddy -f
```

Les deux URL doivent répondre en `200`. Pour l’admin, connecte-toi avec `admin` et le mot de passe utilisé pour générer le hash.

## Points de production

- Le fichier `/etc/golden-token/golden-token.env` doit rester en `600` et ne jamais être commité.
- Garde SQLite sur le block volume, pas sur le système éphémère de la VM.
- Active aussi les backups de volume OCI et conserve idéalement une copie externe.
- Oracle peut récupérer une VM Always Free après une inactivité prolongée ; prévois la recréation et la restauration depuis les backups.
