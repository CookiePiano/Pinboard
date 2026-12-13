<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <b>Français</b> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>Des notes adhésives translucides qui restent sur votre bureau</b><br>
Locales sans compte, avec dossier cloud, sauvegarde ZIP et connexion IA (MCP) en option<br>
pour Windows 11 et Ubuntu Linux</p>

<div align="center">

| Élément | Détails |
| :---: | :---: |
| Dernière version | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| Plateformes | Windows 11 x64 · Ubuntu 24.04 / 26.04 LTS x64 |
| Téléchargement | [Installateur Windows](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [Windows portable](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) · [Ubuntu `.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| Licence | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## Pourquoi Pinboard

Une note rapide disparaît le temps d’ouvrir une application lourde ou de se connecter. **Pinboard reste posé sur le bureau en note translucide** : écrivez tout de suite, et activez le cloud ou l’IA seulement si vous en avez besoin.

## Aperçu

**Note** — La première ligne s’affiche comme un titre et l’enregistrement est immédiat.

![Écran Note](docs/images/guide/fr/note.png)

**Calendrier des notes** — Choisissez une date de création pour ouvrir les notes du jour ou en supprimer plusieurs ensemble.

![Écran Calendrier des notes](docs/images/guide/fr/calendar.png)

<details>
<summary>Voir d’autres écrans (Couleur et transparence · Position de la note · Paramètres généraux · Sauvegarde ZIP)</summary>

<div align="center">

| Couleur et transparence · Police | Position de la note |
| :---: | :---: |
| ![Couleur et transparence · Police](docs/images/guide/fr/appearance.png) | ![Position de la note](docs/images/guide/fr/pin.png) |

</div>

<div align="center">

| Paramètres généraux | Synchronisation · Sauvegarde ZIP |
| :---: | :---: |
| ![Paramètres généraux](docs/images/guide/fr/settings.png) | ![Synchronisation · Sauvegarde ZIP](docs/images/guide/fr/backup.png) |

</div>

</details>

## Fonctions principales

### 1. Notes translucides et épinglage

Six teintes (**Givre**, **Sauge**, **Lilas**, **Ambre**, **Rose**, **Encre**) et une **Transparence** réglable par note. **＋** crée une nouvelle note en reprenant teinte, transparence, taille et image d’arrière-plan.

<div align="center">

| Position de la note | Comportement |
| :---: | :---: |
| **Normal** | Se superpose comme une fenêtre ordinaire |
| **Toujours au premier plan** | Reste au-dessus des autres fenêtres |
| **Bureau** | Reste sur le bureau, derrière les autres fenêtres |

</div>

### 2. Édition et apparence

- **Enregistrement automatique** : sauvegarde continue. **×** (**Masquer**) se restaure via la zone de notification → **Afficher toutes les notes** ; **Supprimer la note** demande deux clics.
- **Mise en forme et liens** : listes Markdown et liens `http://`, `https://`, `www.` cliquables. Sélectionner du texte affiche **Gras**, **Italique**, **Taille du texte** et **Surligneur**.
- **Police et fond** : police par défaut (Pretendard) ou par note dans **Police**, photo JPG/PNG/WebP avec **Transparence de l’image** dans **Design → Image d’arrière-plan**.
- **Langues et thèmes** : 6 langues dans **Général → Langue**, **Apparence** en **Système**, **Mode clair** ou **Mode sombre**.

### 3. Calendrier des notes

Parcourez et ouvrez vos notes par date de création dans **Calendrier des notes**, ou cochez plusieurs cartes puis cliquez deux fois sur **Supprimer les notes sélectionnées**. La **Position du calendrier** est mémorisée par PC.

### 4. Stockage local, synchronisation et sauvegarde ZIP

- **Local par défaut** : mode **Ce PC**, sans compte ni trafic réseau.
- **Dossier cloud** : connectez un dossier **Cloud externe** (Google Drive for Desktop, rclone, Insync…) dans **Paramètres → Synchronisation** pour synchroniser via `Pinboard/notes` ([guide](docs/google-drive-setup.md)). Position et épinglage restent locaux ; une édition l’emporte sur une suppression et les conflits gardent une copie séparée.
- **Sauvegarde ZIP** : **Exporter** dans **Exporter les paramètres et les notes** crée `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`. **Importer** sauvegarde automatiquement l’état précédent.
- **Sécurité d’enregistrement** : en cas d’échec disque, le texte reste visible pour réessayer. Les notes et ZIP ne sont pas chiffrés : n’y stockez pas de mots de passe.

### 5. Collaboration IA facultative (MCP)

Désactivée par défaut, active uniquement après configuration manuelle dans **Paramètres → Travailler avec l’IA**. Propose **Connecter automatiquement** (sauvegarde `*.pinboard.bak`) ou **Configurer manuellement** pour **ChatGPT** (Codex), **Claude** et **Gemini** (Antigravity), via cinq outils MCP stdio locaux (`list_notes`, `read_note`, `create_note`, `update_note`, `delete_note`) ([documentation IA](docs/ai-collaboration.md)).

## Installation et exécution

**Windows 11 x64**
- Installateur : lancez [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe), puis ouvrez **Pinboard** depuis Démarrer
- Portable : extrayez [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) et lancez `Pinboard.exe`

**Linux (Ubuntu 24.04 / 26.04 LTS x64)**

Téléchargez [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) et installez :

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard          # nouvelle note (paramètres : pinboard --settings)
```

Premier lancement en coréen (**일반 → 언어 (Language Setting) → Français** pour changer). **Général → Lancer Pinboard à l’ouverture de session** et **Activer les raccourcis** sont désactivés par défaut.

> `0.1.0` (`v0.1.0-r3`) n’est pas signée : Windows peut afficher un avertissement d’éditeur inconnu. Voir la [version officielle](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), les [conseils de téléchargement](docs/user-guide.fr.md#download-safety) et la [vérification (English)](docs/download-verification.md).

**[Guide d’utilisation →](docs/user-guide.fr.md)** ([한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Español](docs/user-guide.es.md))

## Différences Windows · Linux

<div align="center">

| Domaine | Windows 11 x64 | Ubuntu 24.04 / 26.04 LTS x64 |
| :---: | :---: | :---: |
| Transparence | Translucide + flou acrylique (désactivé à ≥ 70 %) | Translucide (sans flou acrylique) |
| Déplacement | Aimantation aux bords et aux notes | Libre + restauration X11/XWayland (sans aimantation) |
| Redimensionnement | Bordure native + poignée bas-droite | Poignées 8 directions sur toutes les fenêtres |
| Raccourcis globaux | Globaux dans toutes les applications | Fenêtres XWayland actives (associer `pinboard` aux raccourcis système sous Wayland) |
| Zone de notification | Icône native | Extension AppIndicator requise (sinon `pinboard --settings`) |
| Démarrage | Entrée de session Windows | `~/.config/autostart/Pinboard.desktop` |
| Dossier de données | `%APPDATA%\dev.pinboard.notes` | `~/.local/share/dev.pinboard.notes` |

</div>

> Sous Wayland pur (`GDK_BACKEND=wayland`), le compositeur limite la restauration de position et l’épinglage sur le bureau.

## Compiler depuis les sources

Requiert Node.js (20.19+ ou 22.12+), npm et Rust stable. Windows demande MSVC et WebView2 ; sous Ubuntu, `scripts/setup-linux.sh` installe les paquets GTK3/WebKitGTK.

**Windows (PowerShell)**

```powershell
npm ci
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
npm run tauri build
```

**Linux (Ubuntu 24.04 / 26.04 LTS)**

```bash
bash scripts/setup-linux.sh
bash scripts/build-linux.sh
```

<div align="center">

| Couche | Technologies |
| :---: | :---: |
| Bureau et backend | Tauri 2 · Rust (Edition 2021) |
| Frontend et éditeur | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| Icônes et police | Lucide · Pretendard 1.3.9 |

</div>

```text
src/lib/        note (éditeur, format, file) · calendar · settings · mcp · locales (6 langues)
src-tauri/src/  model · store · sync · platform (Windows/Linux) · windows · transfer · mcp
```

## Documentation et licence

Publié sous [licence MIT](LICENSE). Les mentions des tiers et l’avis du rétroportage GLib Linux figurent dans [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

[Guide d’utilisation](docs/user-guide.fr.md) · [Signaler un problème](https://github.com/CookiePiano/Pinboard/issues) · [Référence technique (English)](docs/technical-reference.md) · [Guide Ubuntu (English)](docs/linux-ubuntu-26.04.md) · [Confidentialité](docs/privacy.md) · [Sécurité](SECURITY.md) · [Signature de code](docs/code-signing-policy.md)
