import type { Kind } from '../model/types'

/** For each kind: its name, why it is there, and what happens once deleted. */
export type KindText = { name: string; why: string; after: string }

export const kindsFr: Record<Kind, KindText> = {
  rustBuild: { name: 'Builds', why: 'Cargo garde tout ce qu’il a compilé, sans jamais faire le tri.', after: 'La prochaine compilation repart de zéro : quelques minutes de plus, une fois.' },
  rustToolchain: { name: 'Versions de Rust', why: 'Une version installée qu’aucun projet ne demande plus.', after: 'Rustup la retélécharge si un projet la réclame.' },
  cargoRegistry: { name: 'Registre Cargo', why: 'Le code source des crates téléchargées, partagé entre tes projets.', after: 'Cargo retélécharge ce qu’il lui faut à la prochaine compilation.' },
  nodeModules: { name: 'node_modules', why: 'Les paquets installés pour ce projet.', after: 'Le projet ne marche plus tant que tu n’as pas relancé l’installation.' },
  nodeCache: { name: 'Caches npm, pnpm, Yarn', why: 'Une copie de chaque paquet déjà téléchargé.', after: 'Les prochaines installations retéléchargent, donc un peu plus lentes.' },
  webBuild: { name: 'Builds web', why: 'Les fichiers produits par Next.js, Vite ou Turbo.', after: 'Ils sont refaits au prochain lancement du projet.' },
  testBrowsers: { name: 'Navigateurs de test', why: 'Les navigateurs que Playwright installe pour les tests.', after: 'Il faudra les réinstaller avant de relancer ces tests.' },
  dockerImage: { name: 'Images', why: 'Aucun conteneur n’utilise cette image.', after: 'Docker la retélécharge ou la reconstruit au prochain démarrage.' },
  dockerCache: { name: 'Cache de build', why: 'Les étapes gardées pour reconstruire les images plus vite.', after: 'La prochaine construction d’image sera plus longue.' },
  dockerVolume: { name: 'Volumes', why: 'Les fichiers gardés par des conteneurs qui n’existent plus.', after: 'Ces fichiers sont perdus. Rien ne les recrée.' },
  dockerDatabase: { name: 'Bases de données', why: 'Ce volume contient une base de données.', after: 'Toutes ses données sont perdues. Rien ne les recrée.' },
  derivedData: { name: 'DerivedData', why: 'Les compilations et l’index de Xcode.', after: 'Xcode les refait à la prochaine ouverture du projet.' },
  simulatorApps: {
    name: 'Anciennes installations',
    why: 'Chaque test réinstalle l’app dans le simulateur et laisse l’ancienne derrière.',
    after: 'L’app installée aujourd’hui et ses données restent en place.',
  },
  simulator: { name: 'Simulateurs', why: 'Un appareil simulé, avec son système et ses apps.', after: 'Xcode peut le recréer, sans les apps ni les données qu’il contenait.' },
  deviceSupport: {
    name: 'Fichiers d’anciens iOS',
    why: 'Des fichiers de débogage pour des versions d’iOS que tes appareils n’ont plus.',
    after: 'Xcode les recopie si tu rebranches un appareil avec cette version.',
  },
  gradleCache: { name: 'Cache Gradle', why: 'Les dépendances et compilations de tes projets Android.', after: 'La prochaine compilation Android retélécharge tout.' },
  emulator: { name: 'Émulateurs', why: 'Un téléphone Android simulé, avec son système.', after: 'Il faudra le recréer depuis Android Studio.' },
  vendor: { name: 'vendor', why: 'Les paquets Composer de ce projet.', after: 'Le projet ne marche plus tant que tu n’as pas relancé l’installation.' },
  composerCache: { name: 'Cache Composer', why: 'Une copie de chaque paquet PHP déjà téléchargé.', after: 'Les prochaines installations retéléchargent.' },
  projectLog: { name: 'Journaux de projets', why: 'Un journal qui grossit sans limite.', after: 'Le projet en recommence un vide.' },
  venv: { name: 'Environnements Python', why: 'Les paquets installés pour ce projet.', after: 'Le projet ne marche plus tant que tu n’as pas recréé l’environnement.' },
  pipCache: { name: 'Caches pip et uv', why: 'Une copie de chaque paquet Python déjà téléchargé.', after: 'Les prochaines installations retéléchargent.' },
  aiCache: { name: 'Caches d’assistants', why: 'Fichiers temporaires et anciennes versions laissés par les assistants de code.', after: 'Rien ne change : tes conversations et tes réglages restent.' },
  aiHistory: { name: 'Conversations', why: 'L’historique de tes conversations avec l’assistant.', after: 'Tu ne pourras plus les rouvrir ni les reprendre.' },
  aiModel: { name: 'Modèles locaux', why: 'Un modèle d’IA téléchargé sur ton Mac.', after: 'Il faudra le retélécharger pour s’en resservir.' },
  appCache: { name: 'Caches d’apps', why: 'Des fichiers gardés pour aller plus vite.', after: 'L’app les refait toute seule. Tes comptes et réglages restent.' },
  appUpdate: { name: 'Mises à jour déjà installées', why: 'L’installateur d’une version que tu as déjà.', after: 'Rien ne change.' },
  appLeftover: { name: 'Restes d’apps supprimées', why: 'L’app n’est plus sur ton Mac, ses fichiers si.', after: 'Si tu réinstalles l’app, elle repart à neuf.' },
  appClones: { name: 'Copies de navigateur', why: 'Des copies temporaires laissées par les mises à jour du navigateur.', after: 'Rien ne change.' },
  macInstaller: { name: 'Installateurs de macOS', why: 'L’installateur complet d’une ancienne version de macOS.', after: 'Il se retélécharge chez Apple si besoin.' },
  macLogs: { name: 'Journaux', why: 'Les journaux techniques de macOS et des apps.', after: 'De nouveaux journaux se créent au fil de l’eau.' },
  crashReport: { name: 'Rapports de plantage', why: 'Une copie de la mémoire d’une app au moment où elle a planté.', after: 'Rien ne change, sauf si quelqu’un te demande ce rapport.' },
  codeBuild: {
    name: 'Builds',
    why: 'Les fichiers compilés et les paquets de ce projet : Swift, Java, .NET, Dart, Elixir, C++…',
    after: 'La prochaine compilation les refait, et prend donc plus de temps.',
  },
  codeCache: {
    name: 'Caches de langages',
    why: 'Une copie de ce que Go, Maven, Swift ou .NET ont déjà téléchargé ou compilé.',
    after: 'Les prochaines compilations retéléchargent ce qu’il leur faut.',
  },
}
