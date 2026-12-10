<!--
Shown at /privacy to French visitors, where this comment and any other raw HTML are left out. This
French version is authoritative: the others translate it. The page has its own title. Written from how
zeroshare.app runs: when its hosting, mail or sign-in providers, or what it stores, change, update
every language and the date.
-->

_Dernière mise à jour : 10 décembre 2026_

zeroshare.app (« zeroshare », « nous ») vous permet d’envoyer des fichiers avec un lien, et d’en recevoir grâce à une boîte de dépôt. Le service est conçu pour que nous ne puissions pas lire ce que vous envoyez. Cette politique explique ce que nous pouvons voir, ce que nous conservons, pendant combien de temps, et qui nous aide à faire fonctionner le service.

**Responsable :** zeroshare.app est exploité par Nicolas Hedger. Contact : [nicolas@hedger.ch](mailto:nicolas@hedger.ch).

## En bref

- Vos fichiers et leurs noms sont chiffrés sur votre appareil avant d’être envoyés. La clé se trouve dans la partie du lien après le `#`, que votre navigateur ne nous transmet jamais. Nous ne pouvons pas ouvrir vos fichiers.
- Nous voyons ce dont nous avons besoin pour faire fonctionner le service : la taille d’un partage, sa date d’expiration, le nombre de téléchargements, les adresses IP qui se connectent à nous, et celle depuis laquelle chaque partage a été envoyé.
- Les partages et les boîtes de dépôt sont supprimés automatiquement, quelques heures après leur expiration.
- Si quelqu’un nous signale un partage, il nous transmet son lien complet, clé comprise. Nos administrateurs peuvent alors voir ce partage.
- Vous n’avez pas besoin de compte pour envoyer des fichiers. Si vous en créez un, nous conservons votre adresse e-mail et vos informations de connexion jusqu’à ce que vous le supprimiez.
- Pas de publicité, pas de mesure d’audience, pas de suivi d’un site à l’autre, et nous ne vendons aucune donnée.

## Ce que nous ne pouvons pas voir

- Le contenu de vos fichiers.
- Les noms des fichiers et des dossiers, et la taille de chaque fichier.
- La clé du lien, ni la phrase secrète si vous en avez choisi une, sauf si quelqu’un qui les détient nous signale le partage (voir ci-dessous).

Le chiffrement et le déchiffrement ont lieu dans votre navigateur ou dans le client en ligne de commande `zs`. Les pages web sont du code que notre serveur vous envoie : vous nous faites donc confiance pour envoyer un code honnête. Le client en ligne de commande n’a pas cette faiblesse.

## Ce que nous collectons, et pourquoi

### Quand vous envoyez ou recevez des fichiers

Pour chaque partage, nous conservons :

- sa taille totale chiffrée, sa date d’expiration, sa limite de téléchargements, et le nombre de fois qu’il a été téléchargé ;
- la liste chiffrée des fichiers (nous en voyons la longueur, pas le contenu) ;
- les empreintes (hachages) des jetons qui permettent de le télécharger ou de le supprimer, jamais les jetons eux-mêmes ;
- **son titre, si vous en donnez un. Les titres ne sont pas chiffrés** : nous les conservons et les montrons à toute personne qui a le lien. La page vous en avertit là où vous le saisissez ;
- le compte qui l’a envoyé, si vous étiez connecté ;
- l’adresse IP depuis laquelle il a été envoyé, que seuls nos administrateurs voient ;
- votre adresse e-mail, si vous demandez à être prévenu de ses téléchargements. Nous l’utilisons uniquement pour cela, au plus une fois par heure, dans la langue dans laquelle vous avez envoyé le partage, et ne lui envoyons rien avant que vous la confirmiez avec le lien que nous vous écrivons, sauf si c’est celle de votre compte. Nous la conservons jusqu’à la suppression du partage.

Nous utilisons ces informations pour livrer, limiter et supprimer les partages, et l’adresse IP pour traiter les abus et les signalements à leur sujet.

### Quand vous créez une boîte de dépôt

Nous conservons sa clé publique, les empreintes de ses jetons d’envoi et de propriétaire, sa date d’expiration, son titre si vous en donnez un (non chiffré, montré aux personnes qui y envoient des fichiers), et le compte qui l’a créée, le cas échéant.

Si vous indiquez une adresse e-mail, nous l’utilisons uniquement pour vous prévenir quand des fichiers arrivent, au plus une fois par heure, dans la langue dans laquelle vous avez créé la boîte de dépôt. Nous ne lui envoyons rien avant que vous la confirmiez avec le lien que nous vous écrivons, sauf si c’est celle de votre compte.

### Quand vous signalez un partage

Le formulaire d’abus demande le lien complet du partage, clé comprise, et, s’il en a une, sa phrase secrète : sans eux, personne ne peut voir ce qui est signalé, et nous n’agissons pas sur une simple déclaration. Nous conservons le lien, la phrase secrète, votre description et votre adresse e-mail si vous en donnez une ; seuls nos administrateurs y ont accès. Pour un signalement de violation du droit d’auteur, nous conservons aussi qui détient les droits, si vous êtes ce titulaire ou agissez pour lui, et l’œuvre concernée, et votre adresse e-mail est obligatoire.

Nous conservons également le partage concerné, la catégorie choisie, la date, et l’adresse e-mail du compte qui a envoyé le partage, le cas échéant, pour pouvoir agir même si le compte est supprimé entre-temps.

Une fois le signalement traité, nous supprimons le lien, la phrase secrète, votre description, votre adresse e-mail et les informations sur le droit d’auteur. Nous ne gardons que la catégorie, les dates et ce que nous savions du partage.

Nos administrateurs ouvrent le partage signalé pour vérifier ce qu’il contient. S’il enfreint la loi, nous pouvons le retenir comme preuve, ce qui empêche tout téléchargement et sa suppression automatique, et le signaler aux autorités avec son lien et ce que nous savons de lui.

Un partage signalé comme contenu d’abus sexuels sur des enfants, nous ne l’ouvrons pas : nous le retenons, suspendons sans préavis le compte qui l’a envoyé, le cas échéant, et transmettons systématiquement le signalement à l’Office fédéral de la police (fedpol), qui vérifie le contenu. Nous lui communiquons le lien, la phrase secrète, la date et la description du signalement, ce que nous savons du partage, et l’adresse e-mail du compte qui l’a envoyé. Si fedpol ne retient rien d’illégal, nous libérons le partage et levons la suspension. Nous recevons une notification par e-mail pour chaque signalement, sans son contenu.

### Quand vous avez un compte

- **Votre adresse e-mail**, et la date à laquelle elle a été confirmée.
- **Si vous vous connectez avec Google, GitHub, Microsoft ou Infomaniak** : votre nom, l’identifiant que le fournisseur vous attribue, et l’adresse de votre photo de profil, tels que le fournisseur nous les transmet. Nous ne demandons que votre profil de base et votre adresse e-mail.
- **Si vous vous connectez par e-mail** : un lien et un code à usage unique, conservés sous forme d’empreintes et supprimés environ une heure et demie au plus après leur envoi.
- **Jetons pour la ligne de commande** : le nom de chaque jeton, son empreinte, et sa date de dernière utilisation. Les jetons créés par `zs login` portent le nom de votre ordinateur, par exemple « zs on Taylors-MacBook ».
- **Votre historique** : les partages et les boîtes de dépôt créés pendant que vous étiez connecté, pour que vous puissiez les retrouver et les supprimer.

Nous les utilisons pour vous connecter, pour vous permettre d’envoyer avec des limites plus élevées lorsqu’elles s’appliquent, et pour vous montrer votre historique.

### À chaque connexion

Comme tout site web, notre hébergement reçoit votre adresse IP, l’identification de votre navigateur (user agent), l’adresse de la page ou de l’API demandée, et l’heure. Nous les utilisons pour faire fonctionner le service, limiter les abus (par exemple, trop de tentatives de connexion) et corriger les problèmes. Nos hébergeurs conservent ces journaux pendant une durée limitée, puis les suppriment. Nous ne les utilisons pas pour établir votre profil.

### Dans votre navigateur

- **L’historique de vos envois** : le client web conserve la liste de vos envois récents dans le stockage local de votre navigateur, avec chaque lien (clé comprise) et les premiers noms de fichiers, ainsi que les liens des boîtes de dépôt que vous y créez ou ouvrez, clés comprises, pour que la page de votre compte puisse les ouvrir. Rien de tout cela ne quitte votre navigateur. Vous pouvez l’effacer depuis la page Historique, ou en effaçant les données de votre navigateur.
- **Cookies** :
  - un cookie de session, pour vous garder connecté et protéger les formulaires ;
  - un cookie `locale`, si vous choisissez une langue.

  Ils sont tous nécessaires au fonctionnement du service. Nous n’utilisons aucun cookie publicitaire ni de mesure d’audience.

## Durée de conservation

| Quoi | Combien de temps |
| --- | --- |
| Les partages, leurs fichiers, leurs titres et l’adresse IP depuis laquelle ils ont été envoyés | Jusqu’à leur expiration, l’épuisement de leurs téléchargements ou leur suppression par vous, puis environ 7 heures au plus, jusqu’au nettoyage horaire qui les efface |
| Les envois jamais terminés | Environ 24 heures |
| Les boîtes de dépôt, avec tout ce qui y a été envoyé | Jusqu’à leur expiration ou leur suppression par vous, puis environ 7 heures au plus |
| Les liens et codes de connexion par e-mail | Environ 15 minutes, supprimés dans l’heure qui suit |
| Les demandes de connexion de la ligne de commande | Environ 10 minutes, supprimées dans l’heure qui suit |
| Votre compte, ses jetons et son historique | Jusqu’à la suppression de votre compte |
| Le lien, la phrase secrète et ce que la personne a écrit dans un signalement | Jusqu’à ce que le signalement soit traité |
| Le reste d’un signalement : catégorie, dates, partage et compte concernés | Tant qu’il est nécessaire pour traiter l’abus signalé ou une procédure qui en découle |
| Les partages retenus après un signalement | Jusqu’à ce que les autorités n’en aient plus besoin, puis supprimés |
| Les sauvegardes de la base de données | Remplacées chaque jour : des données supprimées peuvent subsister dans une sauvegarde pendant environ un jour |

Effacer votre historique depuis la page de votre compte le retire de la liste, mais les partages restent jusqu’à leur expiration. Pour les retirer plus tôt, supprimez-les, ou supprimez votre compte.

**Supprimer votre compte** supprime immédiatement celui-ci, ses jetons, chaque partage qu’il a envoyé, et ses boîtes de dépôt avec tout leur contenu.

Les fichiers déjà téléchargés sont hors de notre portée : supprimer un partage ne peut pas effacer les copies que d’autres ont enregistrées.

## Qui nous aide à faire fonctionner le service

Nous ne partageons des données qu’avec les prestataires ci-dessous, et uniquement ce dont ils ont besoin pour leur travail.

| Prestataire | Pour quoi | Où |
| --- | --- | --- |
| Laravel Cloud (Laravel Holdings Inc.) | Héberger l’application et sa base de données | AWS Francfort, Allemagne (eu-central-1) |
| Cloudflare, Inc. | Stocker les fichiers chiffrés (R2), et le réseau placé devant le site | Fichiers stockés dans l’UE ; le réseau opère dans le monde entier |
| Resend (Plus Five Five, Inc.) | Envoyer les e-mails de connexion, de téléchargement et des boîtes de dépôt | Irlande (eu-west-1) |
| Google, GitHub, Microsoft, Infomaniak | Vous connecter, uniquement si vous les choisissez | Selon leurs propres politiques de confidentialité |
| Gravatar (Automattic Inc.) | Votre photo de profil si votre fournisseur ne nous en a pas donné : votre navigateur la demande à Gravatar au moyen d’une empreinte (hachage) de votre adresse e-mail | États-Unis |
| GitHub, Inc. | Télécharger le client en ligne de commande `zs` depuis GitHub Releases | États-Unis |

Nous communiquerons des données si la loi nous y oblige. Comme les fichiers sont chiffrés avec des clés que nous n’avons pas, nous ne pouvons pas en remettre le contenu. Seule exception : un partage qui nous a été signalé avec son lien complet, dont nous pouvons transmettre le lien aux autorités, et que nous transmettons toujours lorsqu’il est signalé comme contenu d’abus sexuels sur des enfants.

## Vos droits

Vous pouvez nous demander de vous dire quelles données nous détenons sur vous, de les corriger, de les supprimer ou de vous en remettre une copie, et vous pouvez vous opposer à la manière dont nous les utilisons. Vous pouvez faire l’essentiel vous-même : la page de votre compte montre vos jetons et votre historique, et vous permet de supprimer votre compte. Pour tout le reste, écrivez à [nicolas@hedger.ch](mailto:nicolas@hedger.ch).

Vous pouvez aussi vous adresser à votre autorité de protection des données : en Suisse, le Préposé fédéral à la protection des données et à la transparence (PFPDT) ; dans l’UE, l’autorité de votre lieu de résidence.

## Bases légales (utilisateurs dans l’UE)

- **Fournir le service que vous avez demandé** (envoyer, recevoir, votre compte) : l’exécution d’un contrat.
- **La sécurité et la prévention des abus**, les journaux, l’adresse IP depuis laquelle chaque partage a été envoyé et la protection contre les robots : notre intérêt légitime à garder le service sûr.
- **Les e-mails de notification des téléchargements et des boîtes de dépôt** : votre demande, lorsque vous indiquez et confirmez une adresse.
- **Les signalements**, et ce que nous transmettons aux autorités : notre intérêt légitime à lutter contre les abus, et nos obligations légales.

## Enfants

zeroshare n’est pas destiné aux enfants de moins de 16 ans. Ne créez pas de compte si vous êtes plus jeune.

## Modifications

Si nous modifions cette politique, nous mettrons à jour la date en haut de la page. Si une modification est importante, par exemple un nouveau prestataire qui reçoit vos données, nous l’annoncerons sur le site avant son entrée en vigueur.
