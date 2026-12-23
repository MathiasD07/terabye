<div align="center">

<img src="docs/images/banner-fr.png" alt="Terabye : dis au revoir aux téras dont ton Mac n’a pas besoin." width="100%">

[![version](https://img.shields.io/github/v/release/MathiasD07/terabye?label=version&color=74bfb0)](https://github.com/MathiasD07/terabye/releases/latest)
[![Check](https://github.com/MathiasD07/terabye/actions/workflows/check.yml/badge.svg)](https://github.com/MathiasD07/terabye/actions/workflows/check.yml)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-17191a)
[![licence](https://img.shields.io/badge/licence-MIT-17191a)](LICENSE)

**[Télécharger](https://github.com/MathiasD07/terabye/releases/latest)** · [Ce qu’il trouve](#ce-quil-trouve) · [Comment il évite la casse](#comment-il-évite-la-casse) · [Contribuer](CONTRIBUTING.md) · [English](README.md)

</div>

Chaque build Rust, worktree git oublié, image Docker ou `node_modules` reste sur ton Mac tant que tu ne vas pas le chercher. Terabye les trouve tous, te dit ce qu’est chacun, et les supprime sans casser tes projets.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-fr-dark.webp">
  <img src="docs/images/overview-fr-light.webp" alt="Vue d’ensemble : la carte de tout ce qui se récupère, à l’échelle et colorée selon le risque">
</picture>

## Installer

Pour un Mac avec une puce Apple, sous macOS 13 ou plus récent.

1. Télécharge le `.dmg` de la [dernière version](https://github.com/MathiasD07/terabye/releases/latest), ouvre-le, et glisse **Terabye** dans **Applications**.
2. Ouvre Terabye depuis Applications. macOS le bloque la première fois, car l’app n’est pas signée avec un compte développeur Apple payant : clique **Terminé**.
3. Va dans **Réglages Système › Confidentialité et sécurité**, descends jusqu’à « Terabye a été bloqué » et clique **Ouvrir quand même**. macOS ne le redemande plus.
4. Terabye propose l’**accès complet au disque**, pour ne rien rater. Active-le dans la liste, puis clique **Rouvrir Terabye** : macOS ne l’applique qu’au démarrage de l’app. Tu peux aussi analyser sans.

Sur un Mac Intel, tu peux [le compiler toi-même](#le-compiler-toi-même) ; ça n’a pas encore été testé.

## Ce qu’il trouve

|                     |                                                                                                                     |
| ------------------- | ------------------------------------------------------------------------------------------------------------------- |
| **Rust**            | Builds de chaque projet et worktree, `target-dir` partagé, versions de Rust inutilisées, registre Cargo             |
| **JavaScript**      | `node_modules`, caches npm, pnpm et Yarn, builds web, navigateurs de Playwright                                     |
| **Docker**          | Images et volumes sans conteneur, cache de build, bases de données restées dans un volume                           |
| **Xcode**           | DerivedData, anciennes installations d’apps dans les simulateurs, simulateurs, fichiers des anciens iOS             |
| **Android**         | Cache Gradle, émulateurs                                                                                            |
| **PHP et Python**   | `vendor`, cache Composer, gros journaux de projet, environnements virtuels, caches pip et uv                        |
| **IA**              | Modèles Ollama, fichiers temporaires et conversations de Claude Code et Codex                                       |
| **Autres langages** | Go, Swift, Java, .NET, Dart, Elixir, Zig, Haskell, C et C++                                                         |
| **Apps et macOS**   | Caches d’apps, mises à jour déjà installées, restes d’apps supprimées, installateurs de macOS, rapports de plantage |

Les worktrees git sont trouvés où que git les ait mis, y compris dans un dossier caché comme `.claude/worktrees`.

## Voir avant de supprimer

Filtre par techno, projet, ancienneté, taille ou risque. Ouvre un élément pour voir ce qu’il contient, pourquoi il est là, ce qui se passe une fois supprimé, et comment l’empêcher de regrossir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/rust-fr-dark.webp">
  <img src="docs/images/rust-fr-light.webp" alt="L’écran Rust : les builds rangés par projet, avec le détail de celui d’un worktree">
</picture>

## Comment il évite la casse

- **Trois niveaux.** _Sans risque_ se recrée tout seul. _À vérifier_ te demande un geste pour revenir, comme réinstaller les paquets d’un projet. _Attention_ peut faire perdre des données, et ne part jamais sans être confirmé un par un.
- **Tout est revérifié juste avant de supprimer.** Un dossier qui sert, qui compile ou qui a changé depuis l’analyse reste en place, et Terabye te dit pourquoi.
- **Tu sais ce qui part pour de bon.** Les conversations, les émulateurs Android et les restes d’apps supprimées vont à la Corbeille. Docker et les simulateurs Xcode n’en ont pas : là, c’est définitif. L’écran le dit avant que tu confirmes.
- **Rien n’est forcé.** Une app ouverte reçoit une demande de fermeture normale, et Docker a le dernier mot sur ce dont il se sert encore.
- **Les tailles sont vraies.** Le Finder compte plusieurs fois les copies partagées. Terabye montre la place que tu récupères vraiment.
- **Rien ne sort de ton Mac.** Pas de compte, pas de statistiques. Terabye demande seulement à GitHub si une nouvelle version est sortie, à l’ouverture puis une fois par jour. Ça se coupe dans les réglages.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/clean-fr-dark.webp">
  <img src="docs/images/clean-fr-light.webp" alt="Avant de supprimer : les apps à fermer, puis ce qui part pour de bon">
</picture>

## Le laisser faire tout seul

Allume une règle, et Terabye nettoie chaque jour, chaque lundi ou chaque mois, une fois un seuil dépassé, même app fermée. Tout est éteint au départ, et une règle ne touche qu’à ce qui se recompile ou se réinstalle. Un projet qui est un outil en ligne de commande est toujours laissé tranquille.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/automatic-fr-dark.webp">
  <img src="docs/images/automatic-fr-light.webp" alt="Nettoyage automatique : cinq règles, chacune avec son rythme et son seuil">
</picture>

## Bon à savoir

- Les projets rangés sur un disque externe ne sont pas analysés.
- Quand une nouvelle version sort, un bouton apparaît en bas du menu : un clic l’installe et rouvre Terabye. Les versions 0.1.0 et 0.1.1 ne l’ont pas : remplace-les à la main une fois.
- Après une mise à jour, macOS peut ignorer l’accès complet au disque donné à la précédente, car l’app n’est pas signée par Apple. Dans la liste, retire Terabye avec le bouton **−**, puis autorise-le à nouveau.
- Pour retirer Terabye, éteins d’abord ses règles automatiques, puis mets l’app à la Corbeille.
- Les captures montrent des projets inventés.

## Le compiler toi-même

Il te faut la dernière version stable de [Rust](https://rustup.rs) et Node 22 ou plus récent.

```bash
git clone https://github.com/MathiasD07/terabye.git
cd terabye
npm ci
npm run installer    # le .dmg arrive dans target/release/bundle/dmg/
```

Pour travailler dessus, commence par [CONTRIBUTING.md](CONTRIBUTING.md) (en anglais). `npm run dev` ouvre l’interface sur de fausses données, sans toucher à tes fichiers.

**Tu travailles avec un agent ?** [AGENTS.md](AGENTS.md) lui donne le plan du code, les règles de suppression et tous les contrôles à lancer. Pour Claude Code, le dépôt contient aussi un skill pour [faire trouver quelque chose de nouveau à Terabye](.claude/skills/add-detector/SKILL.md).

Fait avec [Tauri](https://tauri.app), Rust, React et Tailwind CSS.

## Licence

[MIT](LICENSE)
