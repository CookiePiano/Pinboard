<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <b>Français</b> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Icône de l’application Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>Des notes adhésives translucides qui restent sur votre bureau</b><br>
Enregistrées sur ce PC sans compte, avec dossier cloud, sauvegarde ZIP et connexion IA (MCP) en option<br>
pour Windows 11 et Ubuntu Linux</p>

<div align="center">

| Élément | Détails |
| :---: | :---: |
| Dernière version | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| Plateformes | Windows 11 x64 · Linux (Ubuntu 24.04 / 26.04 LTS x64) |
| Téléchargement Windows | [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) |
| Téléchargement Linux | [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| Licence | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## Pourquoi Pinboard

Une tâche rapide ou une idée fugitive disparaît dès qu’il faut trop de clics pour la noter. Les grandes applications de notes et les onglets de navigateur ralentissent le geste et demandent souvent un compte avant même d’écrire. **Pinboard reste directement posé sur votre bureau sous forme de note translucide**, enregistre sur ce PC par défaut et ne se connecte au cloud ou à une IA que si vous l’activez.

## Aperçu

Captures réalisées directement depuis l’interface de Pinboard, uniquement avec des exemples fictifs.

**Note** — La première ligne s’affiche comme un titre et l’enregistrement est automatique. La barre supérieure donne accès à une nouvelle note, au calendrier, à l’apparence et à l’épinglage.

![Une note Pinboard avec quelques projets fictifs pour la journée](docs/images/guide/fr/note.png)

**Calendrier des notes** — Sélectionnez une date de création pour voir les notes de ce jour, en ouvrir une seule ou en cocher plusieurs pour les supprimer ensemble.

![Une date sélectionnée et les exemples de notes créées ce jour-là](docs/images/guide/fr/calendar.png)

<details>
<summary>Voir d’autres écrans (Couleur et transparence, Position de la note, Paramètres généraux, Sauvegarde ZIP)</summary>

<div align="center">

| Couleur et transparence · Police | Position de la note |
| :---: | :---: |
| ![Les réglages de couleur, de transparence, de police et de taille](docs/images/guide/fr/appearance.png) | ![Les modes Normal, Toujours au premier plan et Bureau](docs/images/guide/fr/pin.png) |

</div>

<div align="center">

| Paramètres généraux (Langue · Apparence · Raccourcis) | Synchronisation et sauvegarde ZIP |
| :---: | :---: |
| ![Les paramètres généraux : langue, apparence, démarrage et raccourcis](docs/images/guide/fr/settings.png) | ![Les boutons Exporter et Importer dans les paramètres de synchronisation](docs/images/guide/fr/backup.png) |

</div>

Toutes les captures utilisent uniquement des données fictives. Le pas-à-pas complet se trouve dans le [guide illustré](docs/user-guide.fr.md).

</details>

## Flux d’utilisation

<div align="center">

| Quand | Ce que fait Pinboard |
| :---: | :---: |
| Premier lancement | S’ouvre en mode **Ce PC**, sans connexion ni réglage IA, prêt à recevoir vos notes |
| Écriture | Met la première ligne en titre et enregistre en continu. **＋** crée une nouvelle note en reprenant couleur, transparence, taille et image d’arrière-plan |
| Style et position | Permet de choisir 6 teintes, transparence, police et photo de fond, puis de fixer la note en **Normal**, **Toujours au premier plan** ou **Bureau** |
| Recherche par date | Ouvre le **Calendrier des notes** par date de création et supprime plusieurs notes cochées d’un coup |
| Sauvegarde, sync et IA | Active l’export ZIP ou un dossier cloud dans **Synchronisation**, et la connexion MCP locale dans **Travailler avec l’IA** uniquement sur demande |

</div>

## Fonctions principales

### 1. Notes translucides sur le bureau

Chaque note propose six teintes (**Givre**, **Sauge**, **Lilas**, **Ambre**, **Rose**, **Encre**) et une **Transparence** réglable. Sous Windows, le flou acrylique se désactive à partir de 70 % de transparence et un léger contour de texte préserve la lisibilité.

<div align="center">

| Position de la note | Comportement |
| :---: | :---: |
| **Normal** | Se superpose comme une fenêtre ordinaire |
| **Toujours au premier plan** | Reste au-dessus des autres fenêtres |
| **Bureau** | Reste sur le bureau, derrière les autres fenêtres |

</div>

Cliquer sur une note la place brièvement au premier plan tant qu’elle a le focus, puis elle retrouve son mode choisi dès que vous changez de fenêtre.

### 2. Édition rapide et mise en forme

- **Enregistrement automatique et titre en première ligne** : aucune action Enregistrer n’est nécessaire, et la première ligne adopte un style de titre. **×** (**Masquer**) masque la note sans la supprimer (retrouvez-la depuis la zone de notification → **Afficher toutes les notes**). **Supprimer la note** demande un second clic de confirmation.
- **Listes Markdown et liens cliquables** : prend en charge les listes Markdown et les liens `http://`, `https://` et `www.` qui s’ouvrent dans le navigateur par défaut au clic. Sélectionnez par glisser ou utilisez les flèches pour modifier un lien.
- **Outils de sélection de texte** : sélectionner du texte affiche la barre **B / I / − / + / H** pour **Gras**, **Italique**, **Taille du texte** et **Surligneur** (6 couleurs prédéfinies + couleur libre, pas réglable en pt), compatibles avec annuler, rétablir et la synchronisation.
- **Police et image d’arrière-plan** : définissez la police par défaut (Pretendard) dans **Police** ou par note. Ajoutez une photo JPG, PNG ou WebP dans **Design → Image d’arrière-plan** : elle garde ses proportions avec un recadrage centré et une **Transparence de l’image** indépendante.

### 3. Calendrier des notes par date de création

- **Calendrier des notes** compte et affiche l’aperçu des notes selon leur **date de création**. Un clic sur une carte ouvre uniquement cette note.
- Cochez plusieurs cartes puis cliquez deux fois sur la corbeille (**Supprimer les notes sélectionnées**) pour les supprimer en lot ; la suppression se synchronise comme depuis une note.
- La **Position du calendrier** est mémorisée séparément sur ce PC.

### 4. Synchronisation cloud et sauvegarde ZIP

- L’emplacement par défaut est **Ce PC**, sans trafic réseau cloud.
- Dans **Paramètres → Synchronisation**, passez à **Cloud externe** pour connecter un dossier synchronisé (Google Drive for Desktop sous Windows ; rclone ou Insync sous Linux — voir le [guide dossier cloud en anglais](docs/google-drive-setup.md)). Les notes passent par `Pinboard/notes`, tandis que la position des fenêtres et le mode d’épinglage restent locaux à chaque PC.
- **Gestion des conflits** : une modification l’emporte toujours sur une suppression ; deux modifications simultanées sur deux PC conservent l’autre version dans une copie de conflit distincte.
- **Sauvegarde ZIP** : **Paramètres → Synchronisation → Exporter les paramètres et les notes** (**Exporter** / **Importer**) crée `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip` dans Téléchargements avec notes, images de fond, mise en forme, paramètres et positions. L’importation sauvegarde d’abord l’état précédent automatiquement.

### 5. Collaboration IA facultative (MCP)

- Désactivée par défaut et strictement locale à ce PC (**Configurer MCP** → **Autoriser les connexions MCP**). Le démarrage, l’ouverture des paramètres et l’import ZIP ne configurent jamais MCP et ne modifient aucun fichier d’application IA en silence.
- Dans **Paramètres → Travailler avec l’IA**, choisissez **ChatGPT** (Codex), **Claude** ou **Gemini** (Antigravity) puis cliquez sur **Connecter automatiquement** pour configurer MCP, autoriser les connexions et enregistrer `pinboard` en un clic. Les fichiers existants sont sauvegardés en `*.pinboard.bak` tout en préservant les autres réglages et commentaires TOML. **Configurer manuellement** reste disponible pour copier-coller la configuration.
- Tant que les connexions sont autorisées, l’IA peut appeler cinq outils MCP stdio locaux : `list_notes`, `read_note`, `create_note`, `update_note` et `delete_note`. Aucun fichier ou réglage hors des notes n’est accessible ([documentation IA en anglais](docs/ai-collaboration.md)).

### 6. Confidentialité et fiabilité

- Aucun compte, aucune télémétrie, aucune statistique d’usage ni envoi automatique de rapports de plantage.
- **Protection contre les erreurs d’enregistrement** : si le disque est plein ou un dossier inaccessible, la note garde le texte non enregistré à l’écran pour réessayer et bloque le masquage silencieux, la fermeture et l’export ZIP tant que l’écriture n’a pas réussi.
- **Six langues et thèmes** : basculez instantanément entre 한국어, English, 简体中文, 日本語, Français et Español dans **Général → Langue**, sans traduire vos notes. **Apparence** propose **Système**, **Mode clair** et **Mode sombre**.
- Les notes et archives ZIP ne sont pas chiffrées : n’y conservez pas de mots de passe ni de secrets.

## Installation et exécution

### Windows 11 x64

1. Programme d’installation : téléchargez et exécutez [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe), puis lancez **Pinboard** depuis le menu Démarrer.
2. Version portable (sans installation) : décompressez [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) et lancez `Pinboard.exe` (ne le lancez pas directement depuis le ZIP).

### Linux (Ubuntu 24.04 / 26.04 LTS x64)

Téléchargez [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) et installez le paquet :

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard
```

Utilisez `pinboard --settings` pour ouvrir directement les paramètres ; lancer `pinboard` alors que l’application tourne déjà ouvre une nouvelle note.

Au premier lancement, l’interface démarre en coréen : cliquez sur la roue dentée d’une note puis **일반 → 언어 (Language Setting) → Français**. Le lancement à l’ouverture de session (**Général → Lancer Pinboard à l’ouverture de session**) et les raccourcis globaux (**Activer les raccourcis**) sont désactivés par défaut.

> Cette première version publique 0.1.0 (`v0.1.0-r3`) n’est pas signée Authenticode : Windows peut afficher un avertissement d’éditeur inconnu. Vérifiez la [version officielle](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), les [conseils de téléchargement](docs/user-guide.fr.md#download-safety) et le [guide de vérification en anglais](docs/download-verification.md), et gardez les protections Windows activées.

**[Voir le guide illustré →](docs/user-guide.fr.md)**

Langues du guide : [한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)

## Différences entre Windows et Linux

<div align="center">

| Fonction | Windows 11 x64 | Linux (Ubuntu 24.04 / 26.04 LTS) |
| :---: | :---: | :---: |
| Fond translucide | Translucide + flou acrylique Windows 11 (flou désactivé à ≥ 70 % de transparence) | Translucide sans flou acrylique |
| Déplacement et aimantation | Aimantation aux bords de l’écran et aux autres notes sans changer la taille | Déplacement libre et restauration de position sous X11/XWayland (sans aimantation ; Wayland pur limite la position) |
| Redimensionnement | Bordure native + poignée en bas à droite sur les notes | Poignées dans 8 directions (4 bords + 4 coins) sur les fenêtres sans bordure (notes, calendrier, paramètres) |
| Raccourcis globaux | Actifs dans toutes les applications (Ctrl / Alt / Windows) | Actifs dans les fenêtres X11/XWayland actives ; sous GNOME Wayland, associez un raccourci système personnalisé à `pinboard` |
| Icône de notification | Zone de notification native (clic droit pour le menu, double-clic gauche pour une nouvelle note) | StatusNotifier/AppIndicator (la barre supérieure GNOME d’Ubuntu nécessite une extension AppIndicator) |
| Lancement au démarrage | Entrée de démarrage de session Windows (facultatif) | Fichier `~/.config/autostart/Pinboard.desktop` (facultatif) |
| Stockage des identifiants | Gestionnaire d’identifiants Windows (`keyring`) | Linux Secret Service (`keyring`) |

</div>

## Compiler depuis les sources

Nécessite Node.js (20.19+ ou 22.12+), npm et Rust stable compatibles avec `package-lock.json` et `src-tauri/Cargo.lock`. Windows requiert la chaîne MSVC et WebView2 ; sous Ubuntu Linux, `bash scripts/setup-linux.sh` installe les paquets de développement GTK3/WebKitGTK.

**Windows (PowerShell)**

```powershell
npm ci
npm run check
node scripts/test-links.mjs
node scripts/test-formatting.mjs
node scripts/test-calendar-dates.mjs
node scripts/test-i18n.mjs
node scripts/test-save-queue.mjs
node scripts/test-shortcut-capture.mjs
node scripts/test-window-drag.mjs
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
npm run tauri build
```

**Linux (Ubuntu 24.04 / 26.04 LTS)**

```bash
bash scripts/setup-linux.sh
bash scripts/build-linux.sh
```

`build-linux.sh` compile le frontend, génère les mentions légales, exécute les vérifications de sécurité et du correctif GLib (`node scripts/test-security.mjs` et `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant`), puis produit `Pinboard_0.1.0_amd64.deb`.

<div align="center">

| Couche | Technologies |
| :---: | :---: |
| Coquille bureau et backend | Tauri 2 · Rust (Edition 2021) |
| Frontend et éditeur | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| Icônes et police par défaut | Lucide (`@lucide/svelte`) · Pretendard 1.3.9 |
| Dossier de données par défaut | Windows `%APPDATA%\dev.pinboard.notes` · Linux `~/.local/share/dev.pinboard.notes` (isolable via `PINBOARD_DATA_DIR`) |

</div>

```text
src/
  lib/note/       Interface des notes, éditeur CodeMirror, mise en forme, liens et file d’enregistrement
  lib/calendar/   Interface du calendrier des notes et logique de dates
  lib/settings/   Panneaux Général, Police, Design, Synchronisation, IA et À propos
  lib/mcp/        Interface de collaboration IA (MCP) et génération de configuration client
  lib/locales/    Catalogues en 6 langues (avec i18n.ts : ko, en, zh, ja, fr, es)

src-tauri/src/
  model.rs        Schéma JSON des notes et hachages de synchronisation rétrocompatibles
  store.rs        Stockage local des notes et état des fenêtres par appareil (local-state.json)
  sync/           Synchronisation à trois voies, copies de conflit, tâche de fond et trousseau OS
  platform/       Windows (acrylique, aimantation, épinglage) et Linux (indications X11/Wayland)
  windows.rs      Cycle de vie des fenêtres et placement propre à chaque PC
  transfer.rs     Export/import ZIP, validation, sauvegarde automatique et annulation en cas d’erreur
  mcp/            Serveur MCP stdio local, mise en place explicite et inscription des clients IA
```

## Limites connues

- **Binaires 0.1.0 non signés** : la première version publique 0.1.0 n’a pas de signature Authenticode, ce qui peut déclencher un avertissement sous Windows. Les versions signées porteront un numéro `0.1.1` ou ultérieur ([politique de signature en anglais](docs/code-signing-policy.md)).
- **Portée des raccourcis globaux sous GNOME Wayland** : dans la session XWayland par défaut sous Linux, les raccourcis globaux X11 (`XGrabKey`) ne se déclenchent que lorsqu’une fenêtre XWayland a le focus. Pour créer une note depuis toute application Wayland, associez un raccourci personnalisé GNOME (**Paramètres → Clavier → Afficher et personnaliser les raccourcis → Raccourcis personnalisés**) à la commande `pinboard`.
- **Pas de flou acrylique sous Linux** : Linux gère la transparence sans flou acrylique ni aimantation de bord Windows 11. En Wayland pur (`GDK_BACKEND=wayland`), la politique du compositeur empêche aussi la restauration de position et l’épinglage sur le bureau.
- **Icône dans la barre supérieure GNOME d’Ubuntu** : le paquet `.deb` recommande la prise en charge AppIndicator, mais l’icône n’apparaît pas si l’extension AppIndicator (`ubuntu-appindicators@ubuntu.com` ou équivalent) est désactivée. Exécutez `pinboard --settings` pour ouvrir directement les paramètres.

## Licence et documentation

Le code de Pinboard est publié sous [licence MIT](LICENSE). L’icône de l’application est un pixel art original dessiné pour ce projet ; les icônes d’interface proviennent de Lucide (ISC) et la police par défaut est Pretendard (OFL-1.1). Toutes les mentions des tiers et l’avis de modification du rétroportage GLib Linux figurent dans [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

[Guide d’utilisation](docs/user-guide.fr.md) · [Signaler un problème](https://github.com/CookiePiano/Pinboard/issues) · [Référence technique (English)](docs/technical-reference.md) · [Guide Ubuntu Linux (English)](docs/linux-ubuntu-26.04.md)

[Confidentialité (English)](docs/privacy.md) · [Sécurité (English)](SECURITY.md) · [Signature de code (English)](docs/code-signing-policy.md) · [Licence MIT](LICENSE) · [Mentions des tiers](THIRD-PARTY-NOTICES.txt)

<details>
<summary>Vous cherchez l’ancienne présentation détaillée ?</summary>

<a id="behavior-and-invariants"></a><a id="keyboard-shortcuts"></a><a id="development"></a><a id="source-map"></a><a id="data-and-synchronization"></a><a id="linux-ubuntu-2604"></a><a id="security"></a><a id="license"></a><a id="third-party-notices"></a>

Le fonctionnement détaillé, le stockage et les instructions de compilation figurent dans la [référence technique en anglais](docs/technical-reference.md).

</details>
