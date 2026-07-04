# Rapport technique : CyberChef CLI

**Auteur :** Maraime Erebih 22005  
**Date :** 4 juillet 2026  
**Module :** Projet de programmation Rust  
**Encadrement :** Sidi Biha  

---

## 1. Introduction & objectifs
Ce projet a pour objectif de développer une application en ligne de commande (CLI) en Rust inspirée de CyberChef. L’idée principale est de proposer un outil léger, modulaire, rapide et reproductible permettant d’effectuer des transformations de texte, des extractions d’informations, des analyses statistiques et des calculs de hachage directement depuis un terminal. Cette application ne cherche pas à reproduire intégralement CyberChef, mais à implémenter un sous-ensemble d’opérations utiles, simples à utiliser et faciles à étendre.

## 2. Choix d’architecture
L’application suit une architecture découplée et modulaire afin de séparer clairement la couche d’entrée utilisateur, la logique métier et la sortie. Cette séparation facilite la maintenance du code, améliore la lisibilité et rend le programme plus robuste.

- **Interface utilisateur (`src/main.rs`)** : cette partie gère les arguments saisis par l’utilisateur avec la crate `clap`. Elle valide les options de ligne de commande et transmet les données vers la logique de traitement.
- **Logique métier (`src/lib.rs`)** : cette partie contient les fonctions de transformation et d’analyse. Chaque opération est encapsulée dans une fonction dédiée, ce qui rend le code plus clair et plus simple à tester.
- **Gestion des erreurs** : les fonctions renvoient des résultats de type `Result`, ce qui permet d’éviter les plantages inattendus et de fournir des messages d’erreur compréhensibles.

Cette structure rend l’application plus fiable et plus adaptée à un usage professionnel ou académique.

## 3. Flux de données et pipeline logique
Le fonctionnement du programme suit un pipeline simple et linéaire :

```text
Utilisateur -> Arguments -> Traitement -> Résultat
```

L’utilisateur fournit soit un texte direct avec `--text`, soit un fichier avec `--file`. Le programme analyse l’option demandée, applique l’opération correspondante et affiche le résultat dans le terminal. Ce modèle garantit une logique claire et prévisible.

## 4. Implémentations principales et analyse du code
Le projet couvre plusieurs familles d’opérations, toutes implémentées dans la logique métier.

### 4.1 Encodage et décodage
Les opérations d’encodage et de décodage permettent de transformer des chaînes de caractères dans des formats standardisés.

- **Base64** : transforme une chaîne en une représentation encodée en Base64 et permet de la décoder ensuite.
- **Hexadécimal** : convertit un texte en représentation hexadécimale et inversement.
- **URL** : encode ou décode les caractères spéciaux présents dans une adresse web.

Ces opérations sont utiles pour manipuler des données textuelles et pour préparer des chaînes à un traitement ou à une transmission.

### 4.2 Transformations textuelles
Le programme propose aussi des transformations simples mais efficaces :

- **ROT13** : remplace chaque lettre par une autre lettre en décalant l’alphabet de 13 positions.
- **XOR** : applique une transformation bit à bit à l’aide d’une clé fournie par l’utilisateur.

Ces opérations montrent bien l’intérêt d’un outil de transformation polyvalent.

### 4.3 Hachage cryptographique
L’application implémente les fonctions de hachage suivantes :

- **MD5**
- **SHA-1**
- **SHA-256**

Ces fonctions produisent un condensat unique à partir d’une entrée donnée. Elles sont utiles pour vérifier l’intégrité d’un texte, comparer des données ou identifier rapidement des contenus.

### 4.4 Extraction d’informations
Le programme peut extraire automatiquement certains motifs dans un texte :

- **URLs**
- **Adresses e-mail**
- **Adresses IP**

Cette fonctionnalité est particulièrement utile pour l’analyse de données textuelles, la détection de motifs ou l’exploration de fichiers de logs.

### 4.5 Analyse de texte et entropie
Le programme propose également des outils d’analyse :

- **Statistiques de texte** : comptage des caractères, des mots, des lignes et des mots uniques.
- **Entropie de Shannon** : mesure la diversité d’un texte. Cette métrique est utile pour estimer le caractère aléatoire ou régulier d’une séquence.

## 5. Justification des dépendances
Le projet utilise plusieurs bibliothèques Rust reconnues pour leur fiabilité et leur efficacité :

- **clap** : pour la gestion des arguments en ligne de commande et l’affichage de l’aide.
- **base64** et **hex** : pour les opérations d’encodage et de décodage.
- **urlencoding** : pour la transformation des caractères spéciaux dans les URL.
- **regex** : pour la recherche de motifs dans un texte.
- **sha1**, **sha2**, **md-5** : pour les calculs de hachage.

Le choix de ces bibliothèques permet d’obtenir un programme plus robuste, plus rapide et plus facile à maintenir.

## 6. Stratégie de test
Le projet contient des tests automatisés dans le dossier `tests/ops.rs`. Ces tests permettent de vérifier le bon fonctionnement des principales opérations.

Les tests couvrent :

- les conversions aller-retour,
- les fonctions de hachage,
- l’extraction d’URL, d’e-mails et d’IP,
- les statistiques de texte et le calcul d’entropie.

Cette approche permet de détecter rapidement les erreurs et d’assurer la stabilité du programme au fil des modifications.

## 7. Preuves d’exécution
Les commandes suivantes ont été utilisées pour valider le projet :

1. `cargo test` : exécution de la suite de tests automatisés.
2. `cargo clippy --all-targets --all-features -- -D warnings` : vérification statique du code.
3. `cargo build --release` : compilation de la version optimisée.
4. `docker build -t cyberchef-cli .` : validation de la conteneurisation du projet.

Ces vérifications démontrent que l’application est fonctionnelle, portable et conforme aux bonnes pratiques de développement Rust.

## 8. Limites du projet
Le projet reste volontairement limité à un ensemble d’opérations courantes. Il ne vise pas à reproduire entièrement CyberChef, mais plutôt à proposer une version légère, pédagogique et fonctionnelle. De plus, le programme traite principalement des données textuelles et ne couvre pas encore tous les cas avancés de traitement binaire.

## 9. Conclusion
Ce projet a permis de mettre en pratique les concepts fondamentaux de Rust : modularité, sûreté, gestion des erreurs, tests automatisés et conteneurisation. Il constitue une base solide pour des extensions futures, notamment l’ajout de nouvelles opérations, l’amélioration de l’interface utilisateur et l’intégration de traitements plus avancés.
