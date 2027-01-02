journal.window.backup.age.backup.failed.clock = échec de la tentative de sauvegarde · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
    [one] échec de la tentative de sauvegarde il y a { $count } jour
    [many] échec de la tentative de sauvegarde il y a { $count } de jours
    *[other] échec de la tentative de sauvegarde il y a { $count } jours
    }

journal.window.backup.age.backup.failed.hour = { $quantity ->
    [one] échec de la tentative de sauvegarde il y a { $count } heure
    [many] échec de la tentative de sauvegarde il y a { $count } d’heures
    *[other] échec de la tentative de sauvegarde il y a { $count } heures
    }

journal.window.backup.age.backup.failed.minute = { $quantity ->
    [one] échec de la tentative de sauvegarde il y a { $count } minute
    [many] échec de la tentative de sauvegarde il y a { $count } de minutes
    *[other] échec de la tentative de sauvegarde il y a { $count } minutes
    }

journal.window.backup.age.backup.failed.month = { $quantity ->
    [one] échec de la tentative de sauvegarde il y a { $count } mois
    [many] échec de la tentative de sauvegarde il y a { $count } de mois
    *[other] échec de la tentative de sauvegarde il y a { $count } mois
    }

journal.window.backup.age.backup.failed.second = { $quantity ->
    [one] échec de la tentative de sauvegarde il y a { $count } seconde
    [many] échec de la tentative de sauvegarde il y a { $count } de secondes
    *[other] échec de la tentative de sauvegarde il y a { $count } secondes
    }

journal.window.backup.age.backup.failed.week = { $quantity ->
    [one] échec de la tentative de sauvegarde il y a { $count } semaine
    [many] échec de la tentative de sauvegarde il y a { $count } de semaines
    *[other] échec de la tentative de sauvegarde il y a { $count } semaines
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
    [one] il y a { $count } jour
    [many] il y a { $count } de jours
    *[other] il y a { $count } jours
    }

journal.window.backup.age.elapsed.hour = { $quantity ->
    [one] il y a { $count } heure
    [many] il y a { $count } d’heures
    *[other] il y a { $count } heures
    }

journal.window.backup.age.elapsed.minute = { $quantity ->
    [one] il y a { $count } minute
    [many] il y a { $count } de minutes
    *[other] il y a { $count } minutes
    }

journal.window.backup.age.elapsed.month = { $quantity ->
    [one] il y a { $count } mois
    [many] il y a { $count } de mois
    *[other] il y a { $count } mois
    }

journal.window.backup.age.elapsed.second = { $quantity ->
    [one] il y a { $count } seconde
    [many] il y a { $count } de secondes
    *[other] il y a { $count } secondes
    }

journal.window.backup.age.elapsed.week = { $quantity ->
    [one] il y a { $count } semaine
    [many] il y a { $count } de semaines
    *[other] il y a { $count } semaines
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
    [one] { $days } jour de ton journal ({ $backup_size }) n’existe que dans cette sauvegarde.
    [many] { $days } de jours de ton journal ({ $backup_size }) n’existent que dans cette sauvegarde.
    *[other] { $days } jours de ton journal ({ $backup_size }) n’existent que dans cette sauvegarde.
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
        [one] ta sauvegarde contient la seule copie de { $days } jour de fichiers d’origine plus anciens ({ $backup_size }), donc ton journal ne la supprimera pas encore. restaure-les d’abord, puis reviens pour désactiver et supprimer ta sauvegarde.
        [many] ta sauvegarde contient la seule copie de { $days } de jours de fichiers d’origine plus anciens ({ $backup_size }), donc ton journal ne la supprimera pas encore. restaure-les d’abord, puis reviens pour désactiver et supprimer ta sauvegarde.
       *[other] ta sauvegarde contient la seule copie de { $days } jours de fichiers d’origine plus anciens ({ $backup_size }), donc ton journal ne la supprimera pas encore. restaure-les d’abord, puis reviens pour désactiver et supprimer ta sauvegarde.
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] ta sauvegarde contient la seule copie de { $days } jour de fichiers d’origine plus anciens ({ $backup_size }), donc ton journal ne la supprimera pas encore. restaure-les d’abord, puis reviens pour désactiver et supprimer ta sauvegarde. supprimer cette sauvegarde ici ne change rien dans le portail des services.
        [many] ta sauvegarde contient la seule copie de { $days } de jours de fichiers d’origine plus anciens ({ $backup_size }), donc ton journal ne la supprimera pas encore. restaure-les d’abord, puis reviens pour désactiver et supprimer ta sauvegarde. supprimer cette sauvegarde ici ne change rien dans le portail des services.
       *[other] ta sauvegarde contient la seule copie de { $days } jours de fichiers d’origine plus anciens ({ $backup_size }), donc ton journal ne la supprimera pas encore. restaure-les d’abord, puis reviens pour désactiver et supprimer ta sauvegarde. supprimer cette sauvegarde ici ne change rien dans le portail des services.
    }

journal.window.backup.copy.action.labels.backup.now = sauvegarder maintenant

journal.window.backup.copy.action.labels.cancel = annuler

journal.window.backup.copy.action.labels.change.destination = changer de destination

journal.window.backup.copy.action.labels.check.cleanup = vérifier de nouveau

journal.window.backup.copy.action.labels.cleanup.blocked = impossible de confirmer l’arrêt d’une tâche du journal. elle doit s’arrêter avant que les opérations de sauvegarde puissent continuer.

journal.window.backup.copy.action.labels.cleanup.checking = vérification de la disponibilité de la sauvegarde

journal.window.backup.copy.action.labels.cleanup.contended = réessaie la vérification dans un instant.

journal.window.backup.copy.action.labels.cleanup.waiting = opérations de sauvegarde en attente

journal.window.backup.copy.action.labels.confirm.rotated.key = confirmer la nouvelle clé

journal.window.backup.copy.action.labels.enable = activer la sauvegarde

journal.window.backup.copy.action.labels.finish.cleanup = terminer l’arrêt de la sauvegarde

journal.window.backup.copy.action.labels.finish.task = terminer l’arrêt de la tâche

journal.window.backup.copy.action.labels.finishing.cleanup = arrêt de la sauvegarde en cours…

journal.window.backup.copy.action.labels.finishing.task = arrêt de la tâche en cours…

journal.window.backup.copy.action.labels.pause = mettre la sauvegarde en pause

journal.window.backup.copy.action.labels.resume = reprendre la sauvegarde

journal.window.backup.copy.action.labels.rotate.key = remplacer la clé de récupération

journal.window.backup.copy.action.labels.save.destination = enregistrer la destination

journal.window.backup.copy.action.labels.save.retention = enregistrer ces nombres

journal.window.backup.copy.action.labels.start = commencer

journal.window.backup.copy.action.labels.teardown = désactiver et supprimer la sauvegarde

journal.window.backup.copy.action.labels.try.again = réessayer

journal.window.backup.copy.action.labels.understand = je comprends

journal.window.backup.copy.action.labels.view.key = voir la clé de récupération

journal.window.backup.copy.brand.lock = ton journal est toujours privé, rien qu’à toi.

journal.window.backup.copy.confirm.escape = revoir la clé

journal.window.backup.copy.confirm.prompt = saisis la clé de récupération que tu viens de noter.

journal.window.backup.copy.destination.edit.checking = vérification de la destination en cours…

journal.window.backup.copy.destination.edit.confirm.action = utiliser la nouvelle destination

journal.window.backup.copy.destination.edit.confirm.days.unavailable = impossible de vérifier pour le moment combien de jours de ton journal existent uniquement dans cette sauvegarde.

journal.window.backup.copy.destination.edit.confirm.lead = ta sauvegarde reste intacte à sa place. après le changement, ton journal ne l’utilisera ni pour sauvegarder ni pour restaurer.

journal.window.backup.copy.destination.edit.confirm.title = sauvegarder ailleurs ?

journal.window.backup.copy.destination.edit.keep.hint = laisse les deux champs vides pour garder tes identifiants actuels.

journal.window.backup.copy.destination.edit.lead = modifie le dépôt, les identifiants ou les deux. ta clé de récupération reste la même.

journal.window.backup.copy.destination.edit.no.change = tu utilises déjà cette destination.

journal.window.backup.copy.destination.edit.partial.credentials = remplis les deux champs ou laisse-les vides pour garder tes identifiants actuels.

journal.window.backup.copy.destination.edit.refusals.auth.failed = la destination a refusé les identifiants. rien n’a été enregistré. vérifie-les et réessaie.

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = ces identifiants ne donnent pas accès à un compartiment de ce nom. rien n’a été enregistré. vérifie le nom dans le dépôt.

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = tu utilises déjà cette destination.

journal.window.backup.copy.destination.edit.refusals.locked = la sauvegarde est occupée. rien n’a été enregistré. réessaie dans un instant.

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = ta clé de récupération n’ouvre pas la sauvegarde déjà présente. rien n’a été enregistré. choisis une autre destination.

journal.window.backup.copy.destination.edit.refusals.timeout = la destination a mis trop de temps à répondre. rien n’a été enregistré. vérifie le dépôt et les identifiants, puis réessaie.

journal.window.backup.copy.destination.edit.refusals.unreachable = impossible d’ouvrir la destination. rien n’a été enregistré. vérifie le dépôt et les identifiants, puis réessaie.

journal.window.backup.copy.destination.edit.saved.credentials = c’est enregistré. les nouveaux identifiants ouvrent ta sauvegarde.

journal.window.backup.copy.destination.edit.saved.existing = c’est enregistré. ton journal peut ouvrir le stockage de sauvegarde déjà présent, il va donc l’utiliser. l’enregistrement ne vérifie pas qu’une copie complète s’y trouve, garde donc toute autre copie que tu as.

journal.window.backup.copy.destination.edit.saved.new = c’est enregistré. il n’y avait pas encore de sauvegarde là. ton journal en a créé une.

journal.window.backup.copy.destination.field.labels.access.key.id = identifiant de la clé d’accès

journal.window.backup.copy.destination.field.labels.b2.application.key = clé d’application

journal.window.backup.copy.destination.field.labels.b2.key.id = identifiant de la clé

journal.window.backup.copy.destination.field.labels.backend = type de stockage

journal.window.backup.copy.destination.field.labels.repository = dépôt

journal.window.backup.copy.destination.field.labels.secret.access.key = clé d’accès secrète

journal.window.backup.copy.destination.modes.byo.desc = ton compartiment, tes identifiants. le choix par défaut.

journal.window.backup.copy.destination.modes.byo.note = { $slot1 } ne se trouve jamais sur le chemin.

journal.window.backup.copy.destination.modes.byo.title = le tien

journal.window.backup.copy.destination.modes.hosted.cta = configurer la sauvegarde →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } s’occupe pour toi de ce qui se passe hors de ton appareil.

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } ne conserve jamais qu’une copie chiffrée, qui a été chiffrée sur ton appareil avant de le quitter.

journal.window.backup.copy.destination.modes.hosted.title = exploité par { $slot1 }

journal.window.backup.copy.destination.object.lock.summary = notes de configuration du compartiment

journal.window.backup.copy.destination.object.lock.warning = n’active pas Object Lock en mode Compliance sur le compartiment. ce mode entre en conflit avec le nettoyage des sauvegardes et des verrous. pour l’immuabilité, utilise Governance.

journal.window.backup.copy.destination.reason.labels.auth.failed = la destination a refusé la clé ou les identifiants. vérifie les détails de la destination, puis réessaie.

journal.window.backup.copy.destination.reason.labels.bucket.not.found = ces identifiants ne donnent pas accès à un compartiment de ce nom. vérifie le nom du compartiment dans le dépôt, sans le confondre avec celui de la clé de stockage. s’il n’existe pas, crée-le d’abord chez ton fournisseur.

journal.window.backup.copy.destination.reason.labels.locked = la destination est occupée. réessaie dans un instant.

journal.window.backup.copy.destination.reason.labels.repo.exists = la destination est accessible et déjà configurée.

journal.window.backup.copy.destination.reason.labels.repo.missing = la destination est accessible et reste à configurer.

journal.window.backup.copy.destination.reason.labels.timeout = la destination a mis trop de temps à répondre. réessaie dans un instant.

journal.window.backup.copy.destination.reason.labels.unreachable = impossible de joindre la destination. vérifie l’emplacement de la sauvegarde et réessaie.

journal.window.backup.copy.destination.repository.hint = le dépôt restic de ton compartiment, par exemple { $slot1 }

journal.window.backup.copy.educate.stakes = pour restaurer, il te faut ta clé de récupération, et soit tes paramètres de stockage, soit une connexion au portail des services. si tu perds ta clé, personne ne peut restaurer ta sauvegarde, pas même { $slot1 }.

journal.window.backup.copy.error.intro = l’opération n’a pas pu aboutir. réessaie, et si cela se reproduit, demande de l’aide.

journal.window.backup.copy.hosted.location.detail.summary = emplacement exact du stockage

journal.window.backup.copy.hosted.location.label = stockage exploité par { $slot1 }

journal.window.backup.copy.hosted.manage.label = gérer ta sauvegarde dans le portail des services →

journal.window.backup.copy.hosted.open.portal = ouvrir le portail des services

journal.window.backup.copy.hosted.setup.hint = cela configure la sauvegarde chiffrée exploitée par { $slot1 }. termine l’activation dans le portail qui s’ouvre, puis reviens ici. ton journal reste sur ton appareil. seule la copie chiffrée rejoint le stockage exploité par { $slot2 }. { $slot3 } ne peut jamais la lire.

journal.window.backup.copy.intro.bullets.item1 = chiffrement sur ton appareil avant l’envoi

journal.window.backup.copy.intro.bullets.item2 = toujours facultatif

journal.window.backup.copy.intro.bullets.item3 = supprimer à tout moment

journal.window.backup.copy.intro.optional = ton journal reste sur ton appareil. la sauvegarde est facultative.

journal.window.backup.copy.intro.steps = enregistre une clé de récupération, puis choisis où garder ta sauvegarde chiffrée. pour restaurer, il te faut cette clé, et soit tes paramètres de stockage, soit une connexion au portail des services si { $slot1 } exploite ton stockage.

journal.window.backup.copy.intro.subtitle = fais une copie chiffrée de ton journal en lieu sûr. personne d’autre ne peut la lire.

journal.window.backup.copy.intro.title = sauvegarde chiffrée

journal.window.backup.copy.key.clipboard.caveat = la copie place ta clé de récupération dans le presse-papiers. vide-le après l’avoir enregistrée.

journal.window.backup.copy.key.continue = continuer

journal.window.backup.copy.key.copy.failed = impossible de copier ta clé de récupération. enregistre-la dans un fichier ou note-la avant de continuer.

journal.window.backup.copy.key.copy.label = copier

journal.window.backup.copy.key.pm.caution = ne range ta clé de récupération que dans un gestionnaire de mots de passe de confiance. { $slot1 } n’en recommande aucun.

journal.window.backup.copy.key.save.failed = impossible d’enregistrer ta clé de récupération. copie-la ou note-la avant de continuer.

journal.window.backup.copy.key.save.key = enregistrer la clé de récupération

journal.window.backup.copy.key.theft.honesty = ta clé de récupération permet à quiconque la possède de lire toute ta sauvegarde. garde-la comme un mot de passe principal.

journal.window.backup.copy.management.destructive.action = désactiver et supprimer la sauvegarde

journal.window.backup.copy.management.destructive.caption = cela supprime ta sauvegarde chiffrée et arrête les nouvelles sauvegardes. ton journal reste intact.

journal.window.backup.copy.management.pause.caption = suspend sauvegardes, vérifications par échantillonnage, nettoyage, libération d’espace jusqu’à reprise. sauvegarde, clés et historique restent ainsi.

journal.window.backup.copy.management.pause.title = mettre la sauvegarde en pause

journal.window.backup.copy.management.paused.body = aucune sauvegarde ne s’exécute tant que tu ne la reprends pas. ta sauvegarde reste telle qu’elle était.

journal.window.backup.copy.management.paused.hosted.note = la pause ne désactive pas la sauvegarde chiffrée dans le portail des services.

journal.window.backup.copy.management.paused.title = sauvegarde en pause

journal.window.backup.copy.management.retention.hint = ton journal garde la copie la plus récente de chaque heure, jour, semaine et mois, dans la limite de ces nombres. le nettoyage peut retirer le reste.

journal.window.backup.copy.management.retention.labels.daily = chaque jour

journal.window.backup.copy.management.retention.labels.hourly = chaque heure

journal.window.backup.copy.management.retention.labels.monthly = chaque mois

journal.window.backup.copy.management.retention.labels.weekly = chaque semaine

journal.window.backup.copy.management.rotate.confirm.action = remplacer la clé

journal.window.backup.copy.management.rotate.confirm.body = enregistre et confirme la nouvelle clé à l’écran suivant avant de quitter. une fois l’ancienne clé remplacée, aucune des deux clés ne peut restaurer ton journal sur un nouvel ordinateur tant que ta prochaine sauvegarde n’est pas terminée. si la sauvegarde est en pause, reprends-la pour en faire une.

journal.window.backup.copy.management.rotate.confirm.cancel = garder la clé actuelle

journal.window.backup.copy.management.rotate.confirm.title = remplacer ta clé de récupération ?

journal.window.backup.copy.management.rotate.key.caption = une fois ta clé remplacée, l’ancienne ne permet plus de restaurer ta sauvegarde. tu n’as pas besoin de l’ancienne pour en créer une nouvelle ici. ta sauvegarde reste intacte, et la suivante n’ajoute que ce qui est nouveau. si tu en as laissé une sur un ancien stockage, garde la clé que tu avais alors.

journal.window.backup.copy.management.rotate.key.summary = remplacer ta clé de récupération

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = dernière tentative de sauvegarde inconnue.

journal.window.backup.copy.management.status.labels.backup.history.note = c’est un résultat passé. il ne confirme ni le contenu à ta destination actuelle, ni s’il a été vérifié.

journal.window.backup.copy.management.status.labels.backup.history.unknown = dernière sauvegarde réussie inconnue.

journal.window.backup.copy.management.status.labels.destination = où se trouve ta sauvegarde

journal.window.backup.copy.management.status.labels.disabled = désactivé

journal.window.backup.copy.management.status.labels.enabled = activé

journal.window.backup.copy.management.status.labels.last.backup = dernière tentative de sauvegarde

journal.window.backup.copy.management.status.labels.last.prune = dernier nettoyage

journal.window.backup.copy.management.status.labels.last.successful.backup = dernière sauvegarde réussie

journal.window.backup.copy.management.status.labels.last.verification = dernière vérification ponctuelle

journal.window.backup.copy.management.status.labels.not.available = pas encore disponible

journal.window.backup.copy.management.status.labels.not.yet = pas encore

journal.window.backup.copy.management.status.labels.retention = nombre de copies à garder

journal.window.backup.copy.management.status.labels.setup = configurer ta clé de récupération

journal.window.backup.copy.management.teardown.cancel.action = conserver la sauvegarde

journal.window.backup.copy.management.teardown.confirm.action = supprimer la sauvegarde

journal.window.backup.copy.management.teardown.confirm.prompt = saisis "delete" pour confirmer

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = ton journal n’a pas pu vérifier si d’anciens originaux n’existent que dans cette sauvegarde. il revérifie avant de supprimer et s’arrête s’il en trouve qui pourraient n’être que là, ou s’il ne peut toujours pas vérifier. sinon, cela supprime définitivement ta sauvegarde chiffrée et arrête les nouvelles sauvegardes. ton journal reste intact. supprimer cette sauvegarde ici ne change rien dans le portail des services.

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = cela supprime définitivement ta sauvegarde chiffrée et arrête les nouvelles sauvegardes. ton journal reste intact. supprimer cette sauvegarde ici ne change rien dans le portail des services.

journal.window.backup.copy.management.teardown.gate.unavailable.lead = ton journal n’a pas pu vérifier si d’anciens originaux ne sont que dans cette sauvegarde. il revérifie avant de supprimer et s’arrête s’il en trouve pouvant n’être que là, ou s’il ne peut toujours pas vérifier. sinon, cela supprime ta sauvegarde chiffrée et arrête les nouvelles sauvegardes, mais d’anciennes versions ou copies verrouillées peuvent rester chez ton fournisseur de stockage jusqu’à ce que tu les y supprimes. ton journal reste intact.

journal.window.backup.copy.management.teardown.gate.zero.lead = cela supprime ta sauvegarde chiffrée et arrête les nouvelles sauvegardes. des versions antérieures ou des copies verrouillées peuvent rester chez ton fournisseur de stockage jusqu’à ce que tu les supprimes là-bas. ton journal reste intact.

journal.window.backup.copy.management.teardown.hosted.done = sauvegarde désactivée et supprimée. gère la sauvegarde chiffrée dans le portail des services.

journal.window.backup.copy.management.teardown.restore.first.action = restaurer d’abord les fichiers d’origine plus anciens

journal.window.backup.copy.offload.action.error = la libération d’espace n’a pas pu aboutir. réessaie, et demande de l’aide si cela se reproduit.

journal.window.backup.copy.offload.actions.check.preparation = vérifier la préparation

journal.window.backup.copy.offload.actions.disable = désactiver la libération d’espace

journal.window.backup.copy.offload.actions.enable = activer la libération d’espace

journal.window.backup.copy.offload.actions.prepare = préparer les copies

journal.window.backup.copy.offload.actions.restore.day = restaurer cette journée

journal.window.backup.copy.offload.actions.review.originals = examiner les fichiers d’origine

journal.window.backup.copy.offload.actions.save = enregistrer les limites

journal.window.backup.copy.offload.backup.only.label = conservé uniquement dans la sauvegarde

journal.window.backup.copy.offload.disable.note = les anciens fichiers d’origine ne sont plus proposés au retrait. ceux qui sont déjà dans la sauvegarde restent où ils sont.

journal.window.backup.copy.offload.enable.hint = choisis quelle quantité d’anciens médias peut quitter l’ordinateur de ton journal une fois qu’une vérification ponctuelle de la sauvegarde a réussi.

journal.window.backup.copy.offload.help.budget.gb = espace maximal sur l’ordinateur de ton journal pour les médias d’origine (audio, vidéo et images de l’écran) avant que des fichiers d’origine sauvegardés plus anciens figurent dans la liste pour être retirés.

journal.window.backup.copy.offload.help.floor.gb = espace disponible minimal à conserver sur le disque de ton journal.

journal.window.backup.copy.offload.invalid.limits = saisis un nombre positif par limite, puis enregistre à nouveau.

journal.window.backup.copy.offload.labels.budget.gb = budget de médias d’origine

journal.window.backup.copy.offload.labels.budget.short = budget

journal.window.backup.copy.offload.labels.days = jours conservés dans la sauvegarde seule

journal.window.backup.copy.offload.labels.device.free = espace libre

journal.window.backup.copy.offload.labels.device.total = espace total

journal.window.backup.copy.offload.labels.floor.gb = espace libre minimal

journal.window.backup.copy.offload.labels.floor.short = minimum

journal.window.backup.copy.offload.labels.known = déjà comptabilisé

journal.window.backup.copy.offload.labels.last.completed = dernière opération terminée

journal.window.backup.copy.offload.labels.last.offload = dernière libération d’espace

journal.window.backup.copy.offload.labels.last.restore = dernière restauration

journal.window.backup.copy.offload.labels.last.verify = dernière vérification ponctuelle

journal.window.backup.copy.offload.labels.raw.media = médias d’origine sur l’ordinateur de ton journal

journal.window.backup.copy.offload.labels.under.one.mb = moins de 1 { $slot1 }

journal.window.backup.copy.offload.labels.under.one.mib = moins de 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = impossible de lire une partie de l’inventaire de ta sauvegarde. ces journées peuvent contenir plus de données qu’indiqué.

journal.window.backup.copy.offload.messages.empty.days = aucun média retiré de cet ordinateur pour l’instant.

journal.window.backup.copy.offload.messages.incomplete = certains totaux des médias sont indisponibles.

journal.window.backup.copy.offload.messages.saved = enregistré

journal.window.backup.copy.offload.not.ready = active la sauvegarde chiffrée et confirme ta clé de récupération avant d’utiliser la libération d’espace.

journal.window.backup.copy.offload.paused.enable.note = reprends la sauvegarde pour activer la libération d’espace.

journal.window.backup.copy.offload.paused.note = la libération d’espace est en pause avec la sauvegarde. aucun média ne quitte l’ordinateur de ton journal avant la reprise.

journal.window.backup.copy.offload.preparation.checking = vérification de la préparation en cours…

journal.window.backup.copy.offload.preparation.failed = la préparation a besoin d’attention. vois le dernier résultat de la libération d’espace.

journal.window.backup.copy.offload.preparation.finished = consulte le dernier résultat et les fichiers d’origine proposés.

journal.window.backup.copy.offload.preparation.pending = pas encore de résultat final. vérifie à nouveau.

journal.window.backup.copy.offload.preparation.unavailable = impossible de confirmer la préparation. vérifie à nouveau avant d’en lancer une autre.

journal.window.backup.copy.offload.prepare.hint = prépare les copies chiffrées pour les passer en revue. choisis les fichiers à retirer dans la vue des fichiers d’origine.

journal.window.backup.copy.offload.reason.unavailable = le motif est indisponible ici.

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = ton journal ne sait pas dans quelle sauvegarde se trouvent certains fichiers ; ils n’ont donc pas été restaurés.

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = la clé utilisée par ton journal n’a pas pu ouvrir ta sauvegarde.

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = ta sauvegarde n’est pas configurée ; rien ne peut en être restauré.

journal.window.backup.copy.offload.restore.reason.labels.failed = la restauration des médias s’est arrêtée avant la fin.

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = l’ordinateur de ton journal manque d’espace libre pour restaurer les médias.

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = une partie du registre de ce que contient ta sauvegarde est illisible ; ton journal ne peut donc pas savoir quoi restaurer.

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = la copie des médias retirés par une ancienne version de ton journal était illisible et n’a pas été restaurée.

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = les médias retirés par une ancienne version de ton journal n’ont pas pu être vérifiés par rapport à ta sauvegarde. ils n’ont pas été restaurés.

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = la copie des médias retirés par une ancienne version de ton journal ne correspondait pas à l’inventaire. elle n’a pas été restaurée.

journal.window.backup.copy.offload.restore.reason.labels.locked = ton journal était occupé, ou ta sauvegarde l’était, et la restauration des médias s’est donc arrêtée. réessaie dans quelques minutes, et si cela se reproduit, demande de l’aide.

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = la restauration des médias a pris fin, mais il manquait encore un fichier.

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = rien à restaurer pour cette journée.

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = ton journal n’a pas trouvé ta sauvegarde à sa destination.

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = un fichier différent occupe déjà l’emplacement de certains de ces médias. le fichier en place a été gardé, sans restaurer la copie de sauvegarde.

journal.window.backup.copy.offload.restore.reason.labels.restore.held = ton journal n’a pas pu poursuivre la restauration des médias.

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = certains médias n’ont pas pu être remis dans ton journal et rien ne les a remplacés. réessaie plus tard.

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = l’enregistrement auquel certains fichiers appartiennent n’est plus dans ton journal ; ils n’ont donc pas été restaurés.

journal.window.backup.copy.offload.restore.reason.labels.timeout = ta sauvegarde a mis trop de temps à répondre ; la restauration des médias s’est donc arrêtée.

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = les médias restaurés ne correspondaient pas à la somme de contrôle de la sauvegarde.

journal.window.backup.copy.offload.restore.report.dispositions.already.present = déjà dans ton journal

journal.window.backup.copy.offload.restore.report.dispositions.conflict = fichier en place conservé

journal.window.backup.copy.offload.restore.report.dispositions.published = restauré

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = aucune tentative

journal.window.backup.copy.offload.restore.report.dispositions.unverified = résultat non confirmé

journal.window.backup.copy.offload.restore.report.files = résultats par fichier

journal.window.backup.copy.offload.restore.report.held = demande encore ton attention

journal.window.backup.copy.offload.result.labels.error = échec

journal.window.backup.copy.offload.result.labels.ok = terminé

journal.window.backup.copy.offload.result.labels.partial = partiellement terminé

journal.window.backup.copy.offload.result.labels.skipped = pas d’exécution

journal.window.backup.copy.offload.result.labels.stalled = impossible de terminer

journal.window.backup.copy.offload.result.labels.unknown = résultat indisponible

journal.window.backup.copy.offload.stakes = ta sauvegarde contiendra la seule copie de tes journées plus anciennes. si tu perds ta clé de récupération, personne ne pourra les récupérer, pas même { $slot1 }.

journal.window.backup.copy.offload.stakes.v2 = la libération d’espace liste ensuite les anciens fichiers d’origine dans la vue des fichiers d’origine. rien n’est supprimé de l’ordinateur de ton journal tant que tu ne l’as pas approuvé là. ensuite, ta sauvegarde chiffrée garde la seule copie, et seule ta clé de récupération peut l’ouvrir.

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = la libération d’espace n’a pas pu ajouter les anciens fichiers d’origine à ta sauvegarde.

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = il faut une sauvegarde chiffrée récente et réussie pour libérer de l’espace.

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = termine la configuration de la sauvegarde chiffrée avant de libérer de l’espace.

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = la libération d’espace n’a pas pu confirmer ce que contient ta sauvegarde.

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = la libération d’espace n’a pas pu lire ta sauvegarde.

journal.window.backup.copy.offload.stall.reason.labels.locked = la libération d’espace attend la fin de la maintenance de la sauvegarde.

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = un évènement inattendu a arrêté la libération d’espace.

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = la dernière vérification ponctuelle a échoué. la libération d’espace attend une vérification réussie.

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = une vérification ponctuelle doit réussir avant que la libération d’espace démarre.

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = une vérification ponctuelle est en retard. la libération d’espace en attend une nouvelle.

journal.window.backup.copy.offload.stalled.lead = impossible de terminer la libération d’espace.

journal.window.backup.copy.offload.title = libération d’espace

journal.window.backup.copy.offload.unavailable.lead = impossible de lire l’état de la libération d’espace maintenant.

journal.window.backup.copy.offload.unsupported = la libération d’espace n’est pas disponible pour ce journal.

journal.window.backup.copy.offload.verification.integrity.failed = la copie de sauvegarde a échoué au contrôle d’intégrité. elle est peut-être endommagée.

journal.window.backup.copy.operation.reason.labels.auth.failed = cette clé n’a pas ouvert la sauvegarde. vérifie d’abord la clé de récupération, puis les paramètres de destination.

journal.window.backup.copy.operation.reason.labels.backup.busy = une autre tâche de sauvegarde est en cours. réessaie dans un instant.

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = confirme ta clé de récupération avant d’activer la sauvegarde.

journal.window.backup.copy.operation.reason.labels.backup.only.held = certains médias existent seulement dans ta sauvegarde. elle n’a pas changé. restaure-les tous, puis réessaie.

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = ta sauvegarde contient la seule copie d’anciens médias impossibles à rattacher à un enregistrement de ton journal ; ils ne peuvent donc pas être restaurés et ta sauvegarde n’a pas changé. si ton journal a été déplacé ou copié, remets ses journées manquantes, puis réessaie.

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = l’opération n’a pas pu aboutir. réessaie, et si cela se reproduit, demande de l’aide.

journal.window.backup.copy.operation.reason.labels.backup.paused = la sauvegarde est en pause. reprends-la, puis réessaie.

journal.window.backup.copy.operation.reason.labels.backup.unavailable = impossible de joindre le service de sauvegarde. démarre-le, puis réessaie.

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = ton journal a été restauré, mais l’historique de tes données du corps n’a pas pu être reconstruit. la restauration n’a pas été finalisée.

journal.window.backup.copy.operation.reason.labels.broker.error = la sauvegarde chiffrée n’a pas fourni de paramètres utilisables. réessaie dans un instant.

journal.window.backup.copy.operation.reason.labels.broker.unreachable = impossible de joindre la sauvegarde chiffrée. vérifie ta connexion, puis réessaie.

journal.window.backup.copy.operation.reason.labels.cleanup.pending = impossible de confirmer l’arrêt de la tâche de sauvegarde. les autres opérations attendent.

journal.window.backup.copy.operation.reason.labels.destination.unsupported = les paramètres de ta sauvegarde sont incomplets ; ton journal ne peut donc pas la joindre et aucune modification n’a été apportée à ta sauvegarde. demande de l’aide pour ce problème.

journal.window.backup.copy.operation.reason.labels.expired = le délai d’approbation a expiré. réessaie.

journal.window.backup.copy.operation.reason.labels.failed = l’opération n’a pas pu aboutir. réessaie, et si cela se reproduit, demande de l’aide.

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = active la sauvegarde chiffrée dans le portail des services, puis réessaie.

journal.window.backup.copy.operation.reason.labels.incomplete = l’opération de sauvegarde n’a pas abouti. tu peux réessayer.

journal.window.backup.copy.operation.reason.labels.integrity.failed = ton journal a été restauré, mais la copie de sauvegarde a échoué au contrôle d’intégrité et est peut-être endommagée.

journal.window.backup.copy.operation.reason.labels.integrity.unverified = ton journal a été restauré, mais la vérification effectuée ensuite n’a pas pu confirmer que la sauvegarde est intacte.

journal.window.backup.copy.operation.reason.labels.invalid.config.value = saisis des entiers positifs ou nuls, puis enregistre à nouveau.

journal.window.backup.copy.operation.reason.labels.invalid.key = cette clé n’a pas ouvert la sauvegarde. ressaisis la clé de récupération depuis ta copie.

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = termine l’étape en cours de la configuration, puis réessaie.

journal.window.backup.copy.operation.reason.labels.invalid.request.value = vérifie les paramètres de destination et réessaie.

journal.window.backup.copy.operation.reason.labels.locked = la destination est occupée. réessaie dans un instant.

journal.window.backup.copy.operation.reason.labels.malformed = impossible de lire la réponse. mets ton journal à jour, puis réessaie.

journal.window.backup.copy.operation.reason.labels.missing.required.field = remplis les champs obligatoires, puis réessaie.

journal.window.backup.copy.operation.reason.labels.network.error = impossible de joindre le portail des services. vérifie ta connexion, puis réessaie.

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = l’inventaire des médias déplacés dans ta sauvegarde est absent ou illisible. rien n’a changé. si ton journal a été déplacé ou copié, remets son dossier "health", puis réessaie.

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = cela ne correspond pas à ta clé de récupération. ressaisis la clé depuis ta copie.

journal.window.backup.copy.operation.reason.labels.repo.missing = aucun dépôt de sauvegarde trouvé à cette destination.

journal.window.backup.copy.operation.reason.labels.repository.unsupported = le dépôt doit commencer par { $slot1 } ou { $slot2 }, selon le type de stockage choisi (par exemple { $slot3 } ou { $slot4 }).

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = le délai d’approbation a expiré. réessaie.

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = impossible de lire la liste des sauvegardes, ou cette sauvegarde n’y figure plus. réessaie.

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = plusieurs sauvegardes correspondaient ; aucune n’a donc été restaurée. réessaie.

journal.window.backup.copy.operation.reason.labels.storage.unreached = la désactivation et la suppression de ta sauvegarde se sont arrêtées, et cette tentative n’a rien supprimé. réessaie ; si cela s’arrête encore, vérifie ta connexion et le stockage de ta sauvegarde.

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = le programme de sauvegarde fourni avec ton journal est inutilisable ; aucune modification n’a été apportée à ta sauvegarde. redémarre l’ordinateur de ton journal, puis réessaie. si cela ne suffit pas, réinstalle ton journal.

journal.window.backup.copy.operation.reason.labels.timeout = la destination a mis trop de temps à répondre. réessaie dans un instant.

journal.window.backup.copy.phase.labels.cleanup.pending = la sauvegarde demande ton attention

journal.window.backup.copy.phase.labels.degraded = restauré, sans vérification

journal.window.backup.copy.phase.labels.done = terminé

journal.window.backup.copy.phase.labels.empty = pas encore configuré

journal.window.backup.copy.phase.labels.error = impossible de terminer

journal.window.backup.copy.phase.labels.loading = chargement en cours…

journal.window.backup.copy.phase.labels.refused = restauration indisponible

journal.window.backup.copy.phase.labels.restoring = restauration de ton journal en cours…

journal.window.backup.copy.phase.labels.rotating = création d’une nouvelle clé de récupération en cours…

journal.window.backup.copy.phase.labels.setting.up = configuration de ta sauvegarde en cours…

journal.window.backup.copy.phase.labels.tearing.down = vérification d’abord, puis désactivation…

journal.window.backup.copy.restore.expectation = une restauration volumineuse peut prendre du temps. tu peux laisser cette page ouverte.

journal.window.backup.copy.restore.hosted.byo.desc = ton propre stockage, accessible avec les identifiants que tu fournis.

journal.window.backup.copy.restore.hosted.choose.lane = où se trouve la copie chiffrée à restaurer ?

journal.window.backup.copy.restore.hosted.errors.auth.failed = cette clé n’a pas ouvert la sauvegarde. vérifie-la, puis réessaie de te connecter.

journal.window.backup.copy.restore.hosted.errors.cancelled = restauration annulée. tu peux réessayer.

journal.window.backup.copy.restore.hosted.key.label = ta clé de récupération

journal.window.backup.copy.restore.hosted.key.reassurance = ce journal utilise ta clé et ne l’envoie jamais à { $slot1 }.

journal.window.backup.copy.restore.hosted.operated.desc = stockage exploité par { $slot1 }, accessible via le portail des services.

journal.window.backup.copy.restore.hosted.popup.preflight.failed = la fenêtre de connexion ne s’est pas ouverte. réessaie et vérifie si ton navigateur l’a bloquée.

journal.window.backup.copy.restore.hosted.primary = se connecter pour restaurer →

journal.window.backup.copy.restore.hosted.state.b = en attente de ton approbation de la restauration dans le portail des services…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } a supprimé cette copie 30 jours après l’arrêt de la sauvegarde chiffrée.

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } ne conserve aucune copie chiffrée pour la connexion que tu as utilisée.

journal.window.backup.copy.restore.hosted.status.retryable = une erreur est survenue. tu peux réessayer.

journal.window.backup.copy.service.name = sauvegarde chiffrée

journal.window.backup.copy.status.last.backup.never.run = aucune sauvegarde terminée enregistrée sur l’ordinateur de ton journal

journal.window.backup.detail.bin.directory = l’exécutable actuel ne se trouve pas dans un répertoire { $bin_directory }

journal.window.backup.detail.bin.parent = l’exécutable actuel n’a pas de répertoire parent

journal.window.backup.detail.package.root = répertoire racine du paquet introuvable

journal.window.backup.detail.path.line.break = le chemin du journal contient un saut de ligne

journal.window.backup.erasure.paused.count = { $things_quantity ->
    [one] { $things } élément effacé restera dans tes sauvegardes jusqu’à la reprise.
    [many] { $things } d’éléments effacés resteront dans tes sauvegardes jusqu’à la reprise.
    *[other] { $things } éléments effacés resteront dans tes sauvegardes jusqu’à la reprise.
    }

journal.window.backup.erasure.running.count = { $things_quantity ->
    [one] { $things } élément effacé en cours de retrait de tes sauvegardes…
    [many] { $things } d’éléments effacés en cours de retrait de tes sauvegardes…
    *[other] { $things } éléments effacés en cours de retrait de tes sauvegardes…
    }

journal.window.backup.link.label.backup.details.in.health = détails de sauvegarde dans l’état du système →

journal.window.backup.link.label.backup.details.in.status = détails de sauvegarde sur la page d’état →

journal.window.backup.link.label.open.export = ouvrir l’exportation

journal.window.backup.notice.failure.auth.failed = la clé de ton journal n’a pas ouvert la sauvegarde à sa destination. ouvre sauvegarde pour vérifier.

journal.window.backup.notice.failure.binding.invalid = la liaison de ton journal à la sauvegarde chiffrée a été refusée. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.broker.unreachable = impossible de joindre la sauvegarde chiffrée. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.hosted.entitlement.inactive = la sauvegarde chiffrée est inactive dans le portail des services. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.locked = ta destination était occupée par la maintenance. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.rclone.unavailable = il manque un composant de sauvegarde chiffrée là où tourne ton journal. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.repo.missing = aucune sauvegarde trouvée à ta destination. ouvre sauvegarde pour vérifier.

journal.window.backup.notice.failure.repository.unsupported = le dépôt configuré ne correspond pas au stockage. ouvre sauvegarde pour le changer.

journal.window.backup.notice.failure.restic.unavailable = la sauvegarde chiffrée ne peut pas fonctionner là où tourne ton journal. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.timeout = la dernière tentative a dépassé le délai. ouvre sauvegarde pour les détails.

journal.window.backup.notice.failure.unknown = la dernière tentative s’est arrêtée sur une erreur. ouvre sauvegarde pour les détails.

journal.window.backup.notice.recovery.complete = la dernière tentative de sauvegarde a abouti. ouvre sauvegarde pour les détails.

journal.window.backup.notice.recovery.incomplete = la dernière sauvegarde a pris fin, mais une partie de ton journal était illisible. ouvre sauvegarde pour les détails.

journal.window.backup.notice.title.cleared = la sauvegarde fonctionne à nouveau

journal.window.backup.notice.title.raised = la sauvegarde échoue depuis quelque temps

journal.window.backup.offload.capacity.suggested = suggestion : { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
    [one] afficher { $days } jour
    [many] afficher les { $days } de jours
    *[other] afficher les { $days } jours
    }

journal.window.backup.offload.restore.capacity.expectation = restauration de { $restore_size } depuis ta sauvegarde. une restauration volumineuse peut prendre du temps.

journal.window.backup.offload.restore.day.accessible.name = restaurer cette journée : { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
    [one] fichier restauré : { $files } · ajouté sur l’ordinateur de ton journal : { $size }
    [many] fichiers restaurés : { $files } · ajouté sur l’ordinateur de ton journal : { $size }
   *[other] fichiers restaurés : { $files } · ajouté sur l’ordinateur de ton journal : { $size }
}

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = la sauvegarde ne peut pas démarrer car le service en arrière-plan de ton journal ne tourne pas. redémarre l’ordinateur de ton journal, puis réessaie. si le problème persiste, demande de l’aide.

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = impossible de configurer la sauvegarde à cet endroit. rien n’a été enregistré.

journal.window.backup.response.backup.refusal.a.required.field.is.missing = il manque un champ obligatoire.

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = confirme ta clé de récupération pour pouvoir activer la sauvegarde.

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = sauvegarde désactivée

journal.window.backup.response.backup.refusal.detail.backup.is.off = sauvegarde désactivée

journal.window.backup.response.backup.refusal.detail.backup.is.paused = sauvegarde en pause

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = clés de sauvegarde manquantes

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = configure d’abord une destination

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = la sauvegarde hébergée n’a pas de destination à modifier

journal.window.backup.response.backup.refusal.detail.invalid.region = région non valide

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = la libération d’espace n’est pas disponible pour ce journal

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = pas encore de clé de récupération

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = rien n’a été enregistré

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = sauvegarde sur ton stockage désactivée

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = le dépôt doit commencer par le nom du type de stockage

journal.window.backup.response.backup.refusal.detail.unsupported.backend = type de stockage non pris en charge

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = impossible d’utiliser l’une de ces valeurs.

journal.window.backup.response.backup.refusal.restore.couldn.t.start = impossible de démarrer la restauration.

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = cette action n’est pas disponible dans l’état actuel.

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = impossible d’utiliser ce jour.

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = cela ne correspond pas à ta clé de récupération.

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = cette demande n’a pas abouti.

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = c’est un autre dépôt. confirme le changement pour l’utiliser.

journal.window.backup.response.backup.refusal.that.s.already.your.destination = tu utilises déjà cette destination.

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = impossible d’enregistrer ce paramètre, car une valeur était invalide.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = impossible de préparer la restauration depuis la sauvegarde chiffrée.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = la restauration depuis la sauvegarde chiffrée n’a pas abouti.

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = ce journal est déjà lié à la sauvegarde chiffrée exploitée par sol pbc.

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = la clé de ce journal n’ouvre pas la sauvegarde qui se trouve à cet endroit

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = la destination de sauvegarde est joignable et reste à configurer

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = le dépôt de sauvegarde est joignable

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = impossible de joindre la destination de sauvegarde

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = le dépôt est verrouillé. réessaie dans un instant

journal.window.backup.response.destination.result.message.repository.password.was.rejected = le mot de passe du dépôt a été refusé

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = la destination a refusé les identifiants

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = ces identifiants ne donnent pas accès à un compartiment de ce nom

journal.window.backup.response.detail.missing.field = champ manquant{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = corps de la requête manquant

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = Un transfert pour la restauration hébergée est déjà en préparation.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = L’autorisation de transfert pour la restauration hébergée a expiré.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = L’autorisation de transfert pour la restauration hébergée est non valide.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = Le transfert pour la restauration hébergée n’est pas prêt pour cette étape.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = Le transfert pour la restauration hébergée n’est plus d’actualité.

journal.window.backup.response.offload.change.partial = impossible de terminer la modification de la libération d’espace. recharge la page avant de réessayer.

journal.window.backup.response.pause.message = la sauvegarde est en pause. reprends-la d’abord.

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = ton compartiment B2 ne fait que masquer les fichiers effacés. les copies de cette sauvegarde y restent jusqu’à ce que tu ajoutes une règle de cycle de vie sur tout le compartiment, ou que tu les effaces.

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = ton compartiment peut bloquer la suppression de fichiers. les copies restent jusqu’à la fin du verrouillage, puis jusqu’à ce que tu effaces ces versions ou qu’une règle du fournisseur les supprime.

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = ton journal n’a pas pu vérifier si ton stockage garde les fichiers effacés. vérifie les versions, le cycle de vie et le verrou du compartiment pour t’assurer que cette sauvegarde n’y est plus.

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = ton stockage garde d’anciennes versions des fichiers effacés. les copies restent dans ton compartiment jusqu’à ce que tu supprimes ces versions ou que les règles de ton fournisseur les retirent.

journal.window.backup.response.tool.manifest.invalid = une partie de l’installation de ton journal est endommagée. réinstalle ton journal.

journal.window.backup.response.tool.manifest.missing = une partie de l’installation de ton journal manque. réinstalle ton journal.

journal.window.backup.response.tool.member.unreadable = une partie de l’installation de ton journal est illisible. si ça se reproduit, réinstalle ton journal.

journal.window.backup.response.tool.package.mismatch = l’installation de ton journal ne correspond pas. si tu viens de le mettre à jour, redémarre ton journal. sinon, réinstalle-le.

journal.window.backup.response.tool.restart.update = redémarre ton journal pour terminer la mise à jour.

journal.window.backup.response.tool.screen.ocr.unavailable = la lecture du texte à l’écran est indisponible sur cet ordinateur.

journal.window.backup.response.tool.unsafe.path = une partie de l’installation de ton journal est incorrecte. réinstalle ton journal.

journal.window.backup.response.tool.unsupported.location = cette copie du journal ne tourne pas depuis un paquet installé. ses fichiers ne peuvent pas être vérifiés.

journal.window.backup.response.tool.wrong.product = ce qui est installé ici n’est pas le journal. réinstalle ton journal.

journal.window.backup.response.tool.wrong.target = ton journal a été conçu pour un autre type d’ordinateur. réinstalle la version pour celui-ci.

journal.window.backup.status.activity.active.label = { $operation_kind ->
    [setup] configuration de la sauvegarde en cours
    [rotate] changement de clé en cours
    [stop] désactivation de la sauvegarde en cours
    [restore] restauration en cours
    [prepare] préparation des copies en cours
    *[approve] approbation de l’archive en cours
    }

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
    [setup] configuration de la sauvegarde en cours.
    [rotate] changement de clé en cours.
    [stop] désactivation de la sauvegarde en cours.
    [restore] restauration en cours.
    [prepare] préparation des copies en cours.
    *[approve] approbation de l’archive en cours.
    }

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
    [setup] configuration de la sauvegarde annulée
    [rotate] changement de clé annulé
    [stop] désactivation de la sauvegarde annulée
    [restore] restauration annulée
    [prepare] préparation des copies annulée
    *[approve] approbation de l’archive annulée
    }

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
    [setup] configuration de la sauvegarde annulée.
    [rotate] changement de clé annulé.
    [stop] désactivation de la sauvegarde annulée.
    [restore] restauration annulée.
    [prepare] préparation des copies annulée.
    *[approve] approbation de l’archive annulée.
    }

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
    [setup] annulation de la configuration de la sauvegarde
    [rotate] annulation du changement de clé
    [stop] annulation de la désactivation de la sauvegarde
    [restore] annulation de la restauration
    [prepare] annulation de la préparation des copies
    *[approve] annulation de l’approbation de l’archive
    }

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
    [setup] annulation de la configuration de la sauvegarde.
    [rotate] annulation du changement de clé.
    [stop] annulation de la désactivation de la sauvegarde.
    [restore] annulation de la restauration.
    [prepare] annulation de la préparation des copies.
    *[approve] annulation de l’approbation de l’archive.
    }

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
    [setup] configuration de la sauvegarde : nettoyage en attente
    [rotate] changement de clé : nettoyage en attente
    [stop] désactivation de la sauvegarde : nettoyage en attente
    [restore] restauration : nettoyage en attente
    [prepare] préparation des copies : nettoyage en attente
    *[approve] approbation de l’archive : nettoyage en attente
    }

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
    [setup] configuration de la sauvegarde : nettoyage en attente.
    [rotate] changement de clé : nettoyage en attente.
    [stop] désactivation de la sauvegarde : nettoyage en attente.
    [restore] restauration : nettoyage en attente.
    [prepare] préparation des copies : nettoyage en attente.
    *[approve] approbation de l’archive : nettoyage en attente.
    }

journal.window.backup.status.activity.completed.label = { $operation_kind ->
    [setup] configuration de la sauvegarde terminée
    [rotate] changement de clé terminé
    [stop] désactivation de la sauvegarde terminée
    [restore] restauration terminée
    [prepare] préparation des copies terminée
    *[approve] approbation de l’archive terminée
    }

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
    [setup] configuration de la sauvegarde terminée avec des problèmes
    [rotate] changement de clé terminé avec des problèmes
    [stop] désactivation de la sauvegarde terminée avec des problèmes
    [restore] restauration terminée avec des problèmes
    [prepare] préparation des copies terminée avec des problèmes
    *[approve] approbation de l’archive terminée avec des problèmes
    }

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
    [setup] configuration de la sauvegarde terminée avec des problèmes.
    [rotate] changement de clé terminé avec des problèmes.
    [stop] désactivation de la sauvegarde terminée avec des problèmes.
    [restore] restauration terminée avec des problèmes.
    [prepare] préparation des copies terminée avec des problèmes.
    *[approve] approbation de l’archive terminée avec des problèmes.
    }

journal.window.backup.status.activity.failed.label = { $operation_kind ->
    [setup] impossible de terminer la configuration de la sauvegarde
    [rotate] impossible de terminer le changement de clé
    [stop] impossible de terminer la désactivation de la sauvegarde
    [restore] impossible de terminer la restauration
    [prepare] impossible de terminer la préparation des copies
    *[approve] impossible de terminer l’approbation de l’archive
    }

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
    [setup] impossible de terminer la configuration de la sauvegarde.
    [rotate] impossible de terminer le changement de clé.
    [stop] impossible de terminer la désactivation de la sauvegarde.
    [restore] impossible de terminer la restauration.
    [prepare] impossible de terminer la préparation des copies.
    *[approve] impossible de terminer l’approbation de l’archive.
    }

journal.window.backup.status.activity.refused.label = { $operation_kind ->
    [setup] impossible de lancer la configuration de la sauvegarde
    [rotate] impossible de lancer le changement de clé
    [stop] impossible de lancer la désactivation de la sauvegarde
    [restore] impossible de lancer la restauration
    [prepare] impossible de lancer la préparation des copies
    *[approve] impossible de lancer l’approbation de l’archive
    }

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
    [setup] impossible de lancer la configuration de la sauvegarde.
    [rotate] impossible de lancer le changement de clé.
    [stop] impossible de lancer la désactivation de la sauvegarde.
    [restore] impossible de lancer la restauration.
    [prepare] impossible de lancer la préparation des copies.
    *[approve] impossible de lancer l’approbation de l’archive.
    }

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
    [setup] configuration de la sauvegarde à terminer dans le portail des services
    [rotate] changement de clé à terminer dans le portail des services
    [stop] désactivation de la sauvegarde à terminer dans le portail des services
    [restore] restauration à terminer dans le portail des services
    [prepare] préparation des copies à terminer dans le portail des services
    *[approve] approbation de l’archive à terminer dans le portail des services
    }

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
    [setup] configuration de la sauvegarde à terminer dans le portail des services.
    [rotate] changement de clé à terminer dans le portail des services.
    [stop] désactivation de la sauvegarde à terminer dans le portail des services.
    [restore] restauration à terminer dans le portail des services.
    [prepare] préparation des copies à terminer dans le portail des services.
    *[approve] approbation de l’archive à terminer dans le portail des services.
    }

journal.window.backup.status.attempt.earlier.setup = la dernière tentative enregistrée a utilisé une autre destination ou d’autres identifiants.

journal.window.backup.status.backup.off = sauvegarde désactivée.

journal.window.backup.status.backup.off.superseded = sauvegarde désactivée. une autre copie de ton journal a repris la sauvegarde chiffrée.

journal.window.backup.status.check.result.date.known.label = { $outcome ->
    [completed] terminée, { $recorded_at }
    [failed] échec, { $recorded_at }
    [never-recorded] aucune tentative terminée enregistrée, { $recorded_at }
    *[could-not-run] exécution impossible, { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
    [completed] terminée, { $recorded_at }.
    [failed] échec, { $recorded_at }.
    [never-recorded] aucune tentative terminée enregistrée, { $recorded_at }.
    *[could-not-run] exécution impossible, { $recorded_at }.
    }

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
    [completed] terminée, date inconnue
    [failed] échec, date inconnue
    [never-recorded] aucune tentative terminée enregistrée, date inconnue
    *[could-not-run] exécution impossible, date inconnue
    }

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
    [completed] terminée, date inconnue.
    [failed] échec, date inconnue.
    [never-recorded] aucune tentative terminée enregistrée, date inconnue.
    *[could-not-run] exécution impossible, date inconnue.
    }

journal.window.backup.status.copy.setup = { $state ->
    [current] cette copie a utilisé ta destination et tes identifiants actuels.
    [earlier] cette copie a utilisé une autre destination ou d’autres identifiants.
    *[unknown] ton journal ignore si la copie a utilisé ta destination et tes identifiants actuels.
    }

journal.window.backup.status.fact.last.check = dernière vérification par échantillonnage

journal.window.backup.status.fact.last.success = dernière copie réussie

journal.window.backup.status.fact.latest.attempt = dernière tentative

journal.window.backup.status.fact.name = sauvegarde

journal.window.backup.status.fact.off = désactivé

journal.window.backup.status.fact.on = activé

journal.window.backup.status.fact.operation = opération

journal.window.backup.status.last.attempt.completed.date = ta dernière sauvegarde s’est terminée { $completed_at }.

journal.window.backup.status.outcome.unknown = inconnu

journal.window.backup.status.paused.label.date = mise en pause par toi, { $paused_at }

journal.window.backup.status.paused.on.date = tu as mis la sauvegarde en pause ({ $paused_at }).

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] des sauvegardes automatiques sont planifiées.
    [off] aucune sauvegarde automatique n’est planifiée.
    *[unknown] la planification des sauvegardes automatiques est inconnue.
    }

journal.window.backup.status.visible.text.technical.details = détails techniques

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = une autre copie de ton journal a pris en charge la sauvegarde chiffrée.

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = sauvegarde activée. dernière tentative inconnue.

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = l’état de la sauvegarde est indisponible pour l’instant.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = la sauvegarde chiffrée ne peut pas joindre le stockage depuis l’ordinateur de ton journal.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = la sauvegarde chiffrée ne peut pas tourner sur l’ordinateur de ton journal.

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = impossible de joindre la sauvegarde chiffrée.

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = ton journal n’a pas pu obtenir ses paramètres de sauvegarde.

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = la sauvegarde chiffrée n’est pas activée dans le portail des services.

journal.window.backup.status.window.explanation.it.ran.out.of.time = le délai a expiré.

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = mise en pause par toi, date inconnue

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = une partie de ton journal n’a pas pu être lue, donc la copie stockée est incomplète.

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = la clé de sauvegarde n’a pas ouvert la destination.

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = ta sauvegarde était verrouillée par une autre tâche de sauvegarde, ou par une tâche interrompue.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = l’outil de sauvegarde s’est arrêté sans indiquer de raison.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = l’outil de sauvegarde s’est arrêté sur une erreur.

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = la dernière vérification par échantillonnage a échoué.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = la dernière tentative de sauvegarde enregistrée a échoué.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = la dernière copie de sauvegarde enregistrée est incomplète.

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = le motif n’a pas été enregistré.

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = le dépôt configuré ne commence pas par { $slot1 } ou { $slot2 } comme l’exige le type de stockage. la sauvegarde s’est arrêtée. choisis un dépôt commençant par { $slot3 } ou { $slot4 }

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = voici ce que ton journal a enregistré, et non une nouvelle vérification de ta sauvegarde.

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = l’ordinateur de ton journal ne peut ni configurer ni restaurer la sauvegarde chiffrée.

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = la liaison de ton journal à la sauvegarde chiffrée a été refusée.

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = tu as mis la sauvegarde en pause. la date est inconnue.

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = destination de sauvegarde introuvable.

journal.window.backup.storage.user.backend = ton propre stockage · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
    [one] vérification de 1 partie sur { $parts } de ta sauvegarde.
    [many] vérification de 1 partie sur { $parts } de ta sauvegarde.
    *[other] vérification de 1 partie sur { $parts } de ta sauvegarde.
    }

journal.window.backup.verification.parts.checked.all = toute ta sauvegarde a été vérifiée cette semaine.

journal.window.backup.visible.text.checking.backup.status = vérification de l’état de la sauvegarde en cours…

journal.window.backup.visible.text.loading.backup.settings = chargement des paramètres de sauvegarde…

journal.window.backup.visible.text.need.a.one.time.portable.zip = besoin d’un ZIP portable ponctuel au lieu d’une sauvegarde continue ?

journal.window.backup.visible.text.older.files.moved.off.this.computer = les anciens fichiers ont quitté l’ordinateur de ton journal. ta sauvegarde complète inclut aussi les fichiers qui s’y trouvent encore.

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = la sauvegarde attend la fin de cette opération. tu peux quitter la page.

journal.window.export.action.prepare.full = préparer une copie complète

journal.window.export.action.prepare.light = préparer une copie sans médias traités

journal.window.export.breakdown.always.excluded = les logs de traitement, les index de recherche reconstructibles, les caches, les fichiers de verrou et les fichiers temporaires sont exclus.

journal.window.export.breakdown.col.category = catégorie

journal.window.export.breakdown.col.size = taille

journal.window.export.breakdown.col.status = dans cette copie

journal.window.export.breakdown.counting = comptage en cours…

journal.window.export.breakdown.external.note = si tu as choisi de ne pas garder les fichiers d’origine d’une source, elle contient les données extraites par ton journal et des références.

journal.window.export.breakdown.intro = un enregistrement ne peut être laissé de côté qu’une fois que ton journal en a une transcription ou une description, ou qu’il a confirmé qu’il est vide.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = absent de ce journal. le relevé de libération d’espace et les paramètres de sauvegarde restent dans le ZIP

journal.window.export.breakdown.offloaded.title = déjà dans la sauvegarde uniquement

journal.window.export.breakdown.processed.note = { $files }, audio importé inclus · les transcriptions et descriptions restent

journal.window.export.breakdown.processed.title = audio et vidéo traités

journal.window.export.breakdown.rest.note = { $files } · transcriptions, résumés, photos, fichiers d’origine importés et conservés, paramètres et identifiants

journal.window.export.breakdown.rest.title = tout le reste

journal.window.export.breakdown.status.backup = dans la sauvegarde uniquement

journal.window.export.breakdown.status.included = inclus

journal.window.export.breakdown.status.none = aucun

journal.window.export.breakdown.status.omitted = exclu

journal.window.export.breakdown.status.unreadable = relevé illisible

journal.window.export.breakdown.summary = contenu inclus et exclu

journal.window.export.breakdown.unknown = inconnu

journal.window.export.breakdown.unprocessed.note = { $files } · pas encore traités, en échec ou conservés par les vérifications de ton journal

journal.window.export.breakdown.unprocessed.title = autres fichiers audio et vidéo

journal.window.export.browser.hint = prévois environ { $size } d’espace libre là où tu enregistres cette copie.

journal.window.export.browser.started.body = ton navigateur ou ton app gère où le fichier est enregistré et quand c’est terminé. si le téléchargement s’interrompt, reprends-le là ou choisis à nouveau de télécharger la copie tant que cette copie reste prête.

journal.window.export.browser.started.title = téléchargement démarré

journal.window.export.busy.other = un autre appareil prépare ou télécharge une copie de ton journal. réessaie quand il aura terminé.

journal.window.export.cancelled.body = la copie partielle a été supprimée et de l’espace a été libéré sur { $drive }.

journal.window.export.cancelled.title = préparation annulée

journal.window.export.check.again = vérifier de nouveau

journal.window.export.days.count = { $count ->
    [one] { $count } jour
    [many] { $count } de jours
    *[other] { $count } jours
    }

journal.window.export.days.formatted = { $quantity ->
        [one] { $count } jour
        [many] { $count } de jours
       *[other] { $count } jours
    }

journal.window.export.disambig.backup = sauvegarde : copies chiffrées régulières. configure ou restaure sur la page de sauvegarde.

journal.window.export.disambig.export = exportation : un ZIP portable créé une seule fois à partir de ce journal, avec tes paramètres et tes identifiants.

journal.window.export.disambig.merge = fusionner : combiner les journées, les entités, les facettes et les importations d’un autre journal avec celui-ci sans modifier les paramètres ni les connexions de ce journal. commence dans la vue d’importation.

journal.window.export.disambig.summary = exportation, sauvegarde ou fusion ?

journal.window.export.drive.journal = le disque de ton journal

journal.window.export.drive.label.journal = disque du journal

journal.window.export.drive.label.temp = disque temporaire du journal

journal.window.export.drive.temp = le disque temporaire de ton journal

journal.window.export.err.checksum.action = réessayer d’enregistrer

journal.window.export.err.checksum.body = le fichier téléchargé n’a pas passé la vérification. tout fichier déjà à cet emplacement est resté intact. réessaie d’enregistrer.

journal.window.export.err.checksum.title = le fichier enregistré ne correspondait pas à ton journal

journal.window.export.err.copy.unconfirmed.action = vérifier la copie actuelle

journal.window.export.err.copy.unconfirmed.body = impossible de confirmer que c’est encore la même copie préparée. l’enregistrement incomplet a été supprimé et tout fichier déjà à cet emplacement est resté intact. vérifie la copie actuelle avant d’enregistrer à nouveau.

journal.window.export.err.copy.unconfirmed.title = impossible de confirmer cette copie préparée

journal.window.export.err.dest.write.body = le disque s’est déconnecté ou a refusé l’écriture. reconnecte-le et enregistre à nouveau au même endroit, ou choisis un autre emplacement.

journal.window.export.err.dest.write.title = impossible de terminer l’écriture sur le disque choisi

journal.window.export.err.erased.body = des éléments ont été effacés de la corbeille définitivement. la copie préparée a donc été supprimée. prépare une nouvelle copie quand tu veux.

journal.window.export.err.erased.title = copie préparée supprimée après vidage de la corbeille

journal.window.export.err.expired.action = préparer une nouvelle copie

journal.window.export.err.expired.body = cette copie est restée inutilisée pendant 24 h. elle a été supprimée pour libérer de l’espace. prépare une nouvelle copie quand tu veux.

journal.window.export.err.expired.title = copie préparée expirée

journal.window.export.err.generic.body = la préparation a été interrompue ; aucun ZIP partiel n’a été conservé. réessaie, et si cela s’interrompt encore, demande de l’aide.

journal.window.export.err.generic.title = impossible de préparer cette copie

journal.window.export.err.no.space.action = choisir sans médias traités

journal.window.export.err.no.space.macos = la copie incomplète a été supprimée et de l’espace a été libéré. essaie une copie sans médias traités ou exporte directement sur un disque externe depuis le terminal d’administration de l’app journal sur ton mac.

journal.window.export.err.no.space.macos.light = la copie incomplète a été supprimée et de l’espace a été libéré. libère de l’espace sur { $drive } ou exporte directement sur un disque externe depuis le terminal d’administration de l’app journal sur ton mac.

journal.window.export.err.no.space.other = la copie incomplète a été supprimée et de l’espace a été libéré. essaie une copie sans médias traités ou exporte directement sur un disque externe depuis un terminal sur l’ordinateur de ton journal.

journal.window.export.err.no.space.other.light = la copie incomplète a été supprimée et de l’espace a été libéré. libère de l’espace sur { $drive } ou exporte directement sur un disque externe depuis un terminal sur l’ordinateur de ton journal.

journal.window.export.err.no.space.title = plus d’espace libre sur { $drive }

journal.window.export.err.revoked.body = ton journal n’accepte plus cet appareil. le transfert s’est arrêté et la copie préparée a été supprimée. associe à nouveau cet appareil, puis prépare une nouvelle copie.

journal.window.export.err.revoked.title = cet appareil ne peut pas joindre ton journal

journal.window.export.err.source.changed.action = préparer à nouveau

journal.window.export.err.source.changed.body = quelque chose a changé dans ton journal avant la fin de la création de l’archive. aucun ZIP partiel n’a été conservé. réessaie de préparer la copie.

journal.window.export.err.source.changed.title = ton journal a changé pendant la création de l’archive

journal.window.export.files.count = { $count ->
    [one] { $count } fichier
    [many] { $count } de fichiers
    *[other] { $count } fichiers
    }

journal.window.export.files.formatted = { $quantity ->
        [one] { $count } fichier
        [many] { $count } de fichiers
       *[other] { $count } fichiers
    }

journal.window.export.measuring.initial = comptage de ton journal. un journal volumineux peut prendre un moment.

journal.window.export.mode.full.label = copie complète

journal.window.export.mode.full.restore = restaurer cette copie remet ton journal dans son état actuel, avec la lecture et le retraitement des enregistrements qui sont dans ce journal.

journal.window.export.mode.full.summary = tout ce que contient ce journal : journées, résumés, entités, facettes, transcriptions, fichiers audio et vidéo d’origine, photos, importations, paramètres et identifiants.

journal.window.export.mode.group.label = type de copie

journal.window.export.mode.light.label = sans médias traités

journal.window.export.mode.light.restore = tu ne peux pas lire ni retraiter ce qui est laissé de côté, sauf si c’est aussi dans ta sauvegarde.

journal.window.export.mode.light.summary = cela laisse de côté l’audio et la vidéo que ton journal a déjà traités. tout le reste demeure, y compris tes paramètres et identifiants.

journal.window.export.mode.needs.space = espace insuffisant

journal.window.export.mode.savings = exclut { $size } d’audio et de vidéo traités

journal.window.export.move.step1 = enregistre ou télécharge cette copie et vérifie que l’opération est terminée (les apps solstone à jour la vérifient si tu choisis "enregistrer une copie". sinon, vérifie la somme de contrôle SHA-256).

journal.window.export.move.step2 = arrête ton ancien journal avant de lancer le nouveau. ne les fais pas tourner en même temps.

journal.window.export.move.step3 = extrais le ZIP sur ton nouvel ordinateur, choisis ce dossier en configurant ton journal, puis vérifie quelques journées récentes ainsi que l’état du réseau et de la sauvegarde.

journal.window.export.move.step4 = quand le nouveau journal fonctionne correctement, supprime le ZIP temporaire et mets l’ancienne copie hors service.

journal.window.export.move.summary = tu déplaces ton journal vers un nouvel ordinateur ?

journal.window.export.offload.degraded.body = certains anciens enregistrements se trouvent peut-être uniquement dans ta sauvegarde et pas dans ce ZIP. garde ta sauvegarde et demande de l’aide avant de mettre ce journal hors service.

journal.window.export.offload.degraded.title = impossible de lire le registre complet de ce que la libération d’espace a déplacé

journal.window.export.offload.healthy.body = { $size } d’enregistrements déplacés pour libérer de l’espace sont absents de ce journal et ne seront pas dans ce ZIP. celui-ci inclut les paramètres de sauvegarde et le relevé de libération d’espace. le journal restauré peut encore récupérer ces journées si tu as la sauvegarde et la clé de récupération.

journal.window.export.offload.healthy.link = restaurer d’abord les journées depuis la sauvegarde

journal.window.export.offload.healthy.title = ta sauvegarde contient la seule copie de { $days } d’anciens enregistrements

journal.window.export.offload.paused.body = { $size } d’enregistrements déplacés pour libérer de l’espace sont absents de ce journal et ne seront pas dans ce ZIP. ta sauvegarde est en pause. reprends-la ou vérifie-la avant de mettre ce journal hors service.

journal.window.export.offload.paused.title = ta sauvegarde en pause contient la seule copie de { $days } d’anciens enregistrements

journal.window.export.offload.unreachable.body = { $size } d’enregistrements déplacés pour libérer de l’espace sont absents de ce journal et ne seront pas dans ce ZIP. ta sauvegarde est inaccessible pour l’instant. vérifie-la avant de mettre ce journal hors service.

journal.window.export.offload.unreachable.title = ta sauvegarde inaccessible contient la seule copie de { $days } d’anciens enregistrements

journal.window.export.open.backup = ouvrir la sauvegarde

journal.window.export.preparing.background = ton journal prépare cette copie en arrière-plan. tu peux fermer la fenêtre ou quitter la page, et revenir quand elle est prête.

journal.window.export.preparing.cancel = annuler la préparation

journal.window.export.preparing.cancelling = annulation et libération d’espace en cours…

journal.window.export.preparing.full = préparation de ta copie complète

journal.window.export.preparing.light = préparation de ta copie sans médias traités

journal.window.export.preparing.progress = { $done } sur { $total } dans l’archive · { $files_done } sur { $files_total }

journal.window.export.preparing.scanning = vérification de ton journal avant la création de l’archive…

journal.window.export.preparing.verifying = vérification de la copie préparée…

journal.window.export.ready.changed.body = tu peux encore télécharger cette copie ou la supprimer pour en préparer une nouvelle.

journal.window.export.ready.changed.title = ton journal a changé depuis la préparation de cette copie

journal.window.export.ready.checksum.copied = copié

journal.window.export.ready.checksum.copy = copier la somme de contrôle

journal.window.export.ready.contents.full = inclus : { $days }, { $files }, fichiers audio et vidéo d’origine dans ce journal, photos, importations conservées, paramètres et identifiants.

journal.window.export.ready.contents.light = inclus : { $days }, { $files }, transcriptions, résumés, photos, importations conservées, médias non traités, paramètres et identifiants. exclus : { $omitted_size } d’audio et de vidéo traités ({ $omitted_files }).

journal.window.export.ready.contents.summary = vérifier le contenu de cette copie

journal.window.export.ready.credentials = cette copie contient tes paramètres et tes identifiants. protège le fichier comme une clé privée et supprime la copie préparée après l’avoir enregistrée. une copie inutilisée est supprimée automatiquement après 24 h d’inactivité.

journal.window.export.ready.discard = supprimer la copie

journal.window.export.ready.discard.active = un téléchargement est en cours. arrête le transfert ou attends la fin avant de supprimer la copie.

journal.window.export.ready.discard.keep = garder

journal.window.export.ready.discard.prompt = supprimer cette copie préparée et libérer { $size } sur { $drive } ?

journal.window.export.ready.discarded.body = { $size } a été libéré sur { $drive }.

journal.window.export.ready.discarded.title = copie préparée supprimée

journal.window.export.ready.download = télécharger la copie

journal.window.export.ready.meta = { $mode } · { $size } · préparation { $when }

journal.window.export.ready.save = enregistrer une copie…

journal.window.export.ready.title = copie prête

journal.window.export.space.both.macos = il reste { $free } sur { $drive }. même la petite copie demande environ { $light }. libère de l’espace sur { $drive } ou exporte directement sur un disque externe depuis le terminal d’administration de l’app journal sur ton mac.

journal.window.export.space.both.other = il reste { $free } sur { $drive }. même la petite copie demande environ { $light }. libère de l’espace sur { $drive } ou exporte directement sur un disque externe depuis un terminal sur l’ordinateur de ton journal.

journal.window.export.space.both.title = espace libre insuffisant sur { $drive }

journal.window.export.space.choose.another = choisir un autre emplacement

journal.window.export.space.cli.macos = dans le menu journal de l’app journal sur le mac où tourne ton journal, choisis "ouvrir le terminal d’administration" et lance la commande (elle écrit directement sur le disque externe sans préparer une deuxième copie sur l’ordinateur de ton journal) :

journal.window.export.space.cli.other = dans un terminal sur l’ordinateur où tourne ton journal, lance la commande (elle écrit directement sur le disque externe sans préparer une deuxième copie sur l’ordinateur de ton journal) :

journal.window.export.space.cli.summary = exporter directement sur un disque externe

journal.window.export.space.device.desktop.body = cette copie fait { $needed } et ce disque a { $free } de libre. choisis un autre disque ou prépare une copie sans médias traités ({ $light }).

journal.window.export.space.device.desktop.body.light = cette copie fait { $needed } et ce disque a { $free } de libre. choisis un autre disque avec plus d’espace libre.

journal.window.export.space.device.desktop.title = espace libre insuffisant sur le disque choisi

journal.window.export.space.device.mobile.body = cette copie fait { $needed } et cet appareil a { $free } de libre. choisis une copie sans médias traités ({ $light }), enregistre sur un disque externe ou télécharge depuis un ordinateur.

journal.window.export.space.device.mobile.body.light = cette copie fait { $needed } et cet appareil a { $free } de libre. libère de l’espace, enregistre sur un disque externe ou télécharge depuis un ordinateur.

journal.window.export.space.device.mobile.title = espace libre insuffisant sur cet appareil

journal.window.export.space.ok = { $drive } : { $free } de libre · environ { $needed } nécessaires à la préparation

journal.window.export.space.switch.light = passer à la copie sans médias traités

journal.window.export.space.tight.macos = il faut environ { $needed } sur { $drive } pour préparer une copie complète et il reste { $free }. tu peux préparer ici une copie sans médias traités ({ $light }) ou écrire la copie complète directement sur un disque externe depuis le terminal d’administration de l’app journal sur ton mac.

journal.window.export.space.tight.other = il faut environ { $needed } sur { $drive } pour préparer une copie complète et il reste { $free }. tu peux préparer ici une copie sans médias traités ({ $light }) ou écrire la copie complète directement sur un disque externe depuis un terminal sur l’ordinateur de ton journal.

journal.window.export.space.tight.title = pas assez d’espace libre sur { $drive } pour une copie complète

journal.window.export.subtitle = prépare un ZIP portable de ton journal pour le garder ou le déplacer vers un autre ordinateur.

journal.window.export.title = exportation

journal.window.export.transfer.awake = cet ordinateur reste éveillé pendant l’enregistrement.

journal.window.export.transfer.cancel = annuler l’enregistrement

journal.window.export.transfer.cleanup.body = ta copie enregistrée est vérifiée. supprimer la copie préparée libère de l’espace et retire la copie supplémentaire de tes identifiants.

journal.window.export.transfer.cleanup.discard = supprimer la copie préparée

journal.window.export.transfer.cleanup.keep = garder pendant 24 h

journal.window.export.transfer.cleanup.title = libérer { $size } sur { $drive } maintenant ?

journal.window.export.transfer.destination = destination : { $dest }

journal.window.export.transfer.handed.body = dans l’app Fichiers, vérifie que l’enregistrement est terminé, puis supprime ici la copie préparée pour libérer de l’espace.

journal.window.export.transfer.handed.provider.body = vérifie à cet emplacement que l’enregistrement est terminé, puis supprime ici la copie préparée pour libérer de l’espace.

journal.window.export.transfer.handed.provider.title = copie remise à l’emplacement choisi

journal.window.export.transfer.handed.title = copie remise à Fichiers

journal.window.export.transfer.mobile.keep.open = garde l’app solstone ouverte pendant les gros transferts ou mets-les en pause et reprends plus tard.

journal.window.export.transfer.pause = mettre en pause

journal.window.export.transfer.paused.body = { $done } sur { $total } déjà enregistrés. la progression est conservée sur cet appareil et le transfert reprendra au même point.

journal.window.export.transfer.paused.disconnected = la connexion à ton journal a été perdue. quand elle sera rétablie, choisis "reprendre le transfert".

journal.window.export.transfer.paused.relay = passage par le relais. les gros transferts prennent plus de temps hors de ton réseau local.

journal.window.export.transfer.paused.title = transfert en pause

journal.window.export.transfer.progress.lan = { $done } sur { $total } · { $rate } · par le réseau local

journal.window.export.transfer.progress.plain = { $done } sur { $total }

journal.window.export.transfer.progress.relay = { $done } sur { $total } · { $rate } · par le relais

journal.window.export.transfer.resume = reprendre le transfert

journal.window.export.transfer.reveal.explorer = afficher dans l’Explorateur de fichiers

journal.window.export.transfer.reveal.files = afficher dans Fichiers

journal.window.export.transfer.reveal.finder = afficher dans le Finder

journal.window.export.transfer.rolling = cette copie reste prête tant que le transfert est en cours.

journal.window.export.transfer.saved.body = { $size } enregistrés et vérifiés avec la somme de contrôle de ton journal.

journal.window.export.transfer.saved.title = copie enregistrée et vérifiée

journal.window.export.transfer.saving.computer = enregistrement sur cet ordinateur

journal.window.export.transfer.saving.device = enregistrement sur cet appareil

journal.window.export.transfer.saving.mac = enregistrement sur ce mac

journal.window.export.transfer.verifying = vérification du fichier enregistré…

journal.window.handoff.sme.already.enabled.detail = solstone.me est déjà activé

journal.window.handoff.sme.consent.link.prepare.failed.detail = impossible de lancer l’activation de solstone.me. réessaie.

journal.window.handoff.sme.outcome.guidance.expired = la demande n’a pas été autorisée dans les quinze minutes environ. réactive solstone.me quand tu veux.

journal.window.handoff.sme.outcome.guidance.local.error = cet ordinateur n’a pas pu finir d’activer solstone.me. réessaie.

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app a donné une réponse inattendue. réessaie dans un instant.

journal.window.handoff.sme.outcome.guidance.needs.subscription = termine l’activation dans le portail des services, puis reviens activer solstone.me.

journal.window.handoff.sme.outcome.guidance.network.error = impossible de joindre services.solstone.app. vérifie la connexion de cet ordinateur et réessaie.

journal.window.handoff.sme.outcome.guidance.revoked = réessaie quand tu veux.

journal.window.handoff.spl.outcome.guidance.expired = Ce lien d’activation a expiré. Relance l’activation.

journal.window.handoff.spl.outcome.guidance.local.error = Impossible d’enregistrer l’état du service local. Vérifie les autorisations du journal et réessaie.

journal.window.handoff.spl.outcome.guidance.malformed = La réponse du service est incompréhensible. Mets solstone à jour et réessaie.

journal.window.handoff.spl.outcome.guidance.network.error = Impossible de joindre le service. Vérifie l’accès au réseau et réessaie.

journal.window.handoff.spl.outcome.guidance.pending = garde la page d’approbation ouverte pendant que la demande se termine.

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = ce journal est déjà configuré sous une autre identité. contacte l’assistance pour la réinitialiser, puis réessaie.

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = la clé de sécurité de ce journal a changé et ne peut pas encore être réenregistrée automatiquement. contacte l’assistance.

journal.window.handoff.spl.outcome.guidance.relay.unavailable = le service de réseau privé est indisponible. réessaie dans un instant.

journal.window.handoff.spl.outcome.guidance.revoked = le consentement n’a pas été accordé. lance une nouvelle configuration quand tu veux.

journal.window.handoff.spl.private.link.already.enabled.detail = ton réseau privé est déjà activé

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = impossible de préparer le lien de consentement

journal.window.handoff.spl.relay.rejected.with.status = le relais n’a pas pu finir de configurer ton réseau privé (erreur { $http_status }).

journal.window.handoff.spp.expired = le traitement confidentiel est désactivé. le lien d’activation a expiré avant que tu aies terminé dans ton navigateur. réactive-le pour recommencer.

journal.window.handoff.spp.local.error = le traitement confidentiel est désactivé. ton journal n’a pas pu enregistrer le paramètre. réactive-le.

journal.window.handoff.spp.malformed = le traitement confidentiel est désactivé. ton journal n’a pas pu lire la réponse du portail des services. réactive-le. si ça se reproduit, mets ton journal à jour.

journal.window.handoff.spp.network.error = le traitement confidentiel est désactivé. ton journal n’a pas pu joindre le portail des services. vérifie la connexion de l’ordinateur où tourne ton journal, puis réactive-le.

journal.window.handoff.spp.not.verified = L’attestation matérielle reste à vérifier. La réflexion reste bloquée jusqu’à la fin de la vérification.

journal.window.handoff.spp.pending = termine l’activation dans ton navigateur.

journal.window.handoff.spp.revoked = le traitement confidentiel est désactivé. réactive-le quand tu veux.

journal.window.import.accessible.label.notebook = carnet

journal.window.import.accessible.name.choose.file.to.upload = choisir un fichier à téléverser

journal.window.import.accessible.name.close = fermer

journal.window.import.accessible.name.filter.by.month = filtrer par mois

journal.window.import.answer.yes = oui

journal.window.import.apple.export.too.large = cet export dépasse 4,3 { $slot1 }, la limite d’envoi de cette page. lance plutôt cette commande : { $slot2 }

journal.window.import.apple.words.cancel.cancel = annuler

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = l’opération continue si tu fermes la page. un long historique peut prendre une heure ou plus.

journal.window.import.apple.words.reading.reading.your.export = lecture de ton export en cours…

journal.window.import.body.facet.apple.ask.make.body = créer une facette corps pour tes entraînements, ton sommeil et tes autres données du corps ?

journal.window.import.body.facet.apple.ask.named = classer tes entraînements, ton sommeil et tes autres données du corps dans la facette { $facet_name } que tu as nommée ?

journal.window.import.body.facet.apple.ask.unmute = ta facette corps est en pause. la réactiver pour tes entraînements, ton sommeil et tes autres données du corps ?

journal.window.import.body.facet.apple.files.named = tout cet export est classé sous { $facet_name }, y compris ce qui figure déjà dans la vue des activités. l’aperçu indique combien de ces éléments pourraient être déplacés, au maximum.

journal.window.import.body.facet.apple.no.means = si tu réponds non, les nouveaux entraînements et le sommeil ne sont pas listés dans la vue des activités, et les agents limités à certaines facettes ne les voient pas. la recherche et la vue corps les affichent toujours.

journal.window.import.body.facet.apple.none.hint = les nouveaux entraînements et le sommeil de cette importation ne sont pas listés dans la vue des activités, et les agents limités à certaines facettes ne les voient pas. la recherche et la vue corps les affichent toujours.

journal.window.import.body.facet.shared.answer.failed = impossible d’enregistrer ta réponse. réessaie.

journal.window.import.body.facet.shared.ask.make.body = créer une facette corps pour tes entraînements ?

journal.window.import.body.facet.shared.ask.named = classer tes entraînements dans la facette { $facet_name } que tu as nommée ?

journal.window.import.body.facet.shared.ask.unmute = ta facette corps est en pause. la réactiver pour tes entraînements ?

journal.window.import.body.facet.shared.files.named = chaque entraînement de ce téléchargement est classé sous { $facet_name }, y compris ceux déjà listés dans la vue des activités. l’aperçu indique combien seraient déplacés.

journal.window.import.body.facet.shared.heading = facette

journal.window.import.body.facet.shared.no = non

journal.window.import.body.facet.shared.no.means = si tu réponds non, les nouveaux entraînements ne sont pas listés dans la vue des activités, aucune personne ni aucun objet n’en provient, et les agents limités à certaines facettes ne les voient pas. la recherche et la vue corps les affichent toujours.

journal.window.import.body.facet.shared.none.hint = les nouveaux entraînements de cette importation ne sont pas listés dans la vue des activités, aucune personne ni aucun objet n’en provient, et les agents limités à certaines facettes ne les voient pas. la recherche et la vue corps les affichent toujours.

journal.window.import.body.facet.shared.none.option = aucune facette

journal.window.import.body.facet.shared.offer.changed = la question sur la facette a changé depuis son affichage. ta réponse n’a pas été enregistrée. la carte affiche l’état actuel.

journal.window.import.body.facet.shared.this.import = facette de cette importation

journal.window.import.body.facet.shared.unanswered = réponds d’abord à la question sur la facette, puis relance l’aperçu.

journal.window.import.body.facet.shared.yes = oui

journal.window.import.body.history.busy = { $reason }{ $slot1 }une fois l’opération terminée, importe à nouveau l’export.

journal.window.import.body.history.carried = interruption avant la fin. ton importation du{ $slot1 }{ $time } a pris le relais.

journal.window.import.body.history.carried.running = interruption avant la fin. ton importation du{ $slot1 }{ $time } prend le relais.

journal.window.import.body.history.followed.done = interruption avant la fin. ton importation du{ $slot1 }{ $time }{ $slot2 }a eu lieu ensuite.

journal.window.import.body.history.followed.running = interruption avant la fin. ton importation du{ $slot1 }{ $time }{ $slot2 }est en cours.

journal.window.import.body.history.partly.saved.many = { $count }{ $slot1 }parties de ton journal n’ont pas fini de s’enregistrer. réimporte un export { $slot2 } pour réessayer.

journal.window.import.body.history.partly.saved.one = 1 partie de ton journal n’a pas fini de s’enregistrer. réimporte un export { $slot1 } pour réessayer.

journal.window.import.body.history.partly.saved.unknown = certaines parties de ton journal n’ont pas fini de s’enregistrer. réimporte un export { $slot1 } pour réessayer.

journal.window.import.body.history.stopped.default = l’importation s’est arrêtée avant la fin. réimporte l’export pour la terminer.

journal.window.import.body.history.time.label = { $day }{ $slot1 }{ $month } à{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = non démarré

journal.window.import.body.label.failed = non importé

journal.window.import.body.label.partly.saved = partiellement enregistré

journal.window.import.body.label.saved = enregistré

journal.window.import.body.label.stopped = arrêté

journal.window.import.body.phase.words.place.sorting.what.it.read = tri des données lues

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = vérification de ce qu’une importation précédente a laissé

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = nouvel essai pour les données non enregistrées

journal.window.import.body.phase.words.scan.reading.your.export = lecture de ton export

journal.window.import.body.phase.words.write.saving = enregistrement

journal.window.import.body.status.reason.busy = une autre importation { $slot1 } était en cours. celle-ci n’a pas démarré.

journal.window.import.body.status.reason.disk.full = le disque de l’ordinateur où tourne ton journal était plein avant la fin.

journal.window.import.body.status.reason.export.incomplete = cet export semble incomplet. rien n’a été enregistré. exporte-le à nouveau depuis { $slot1 }, puis importe la nouvelle copie.

journal.window.import.body.status.reason.export.too.large = une fois décompressé, cet export dépasse 68,7 { $slot1 }, la limite par importation.

journal.window.import.body.status.reason.export.unreadable = impossible de lire cet export. exporte-le à nouveau depuis { $slot1 } et importe la nouvelle copie.

journal.window.import.body.status.reason.facet = la facette choisie est en pause ou a disparu. rien n’a été importé.

journal.window.import.body.status.reason.go.ahead = tu n’avais pas donné ton accord. rien n’a été importé.

journal.window.import.body.status.reason.no.room = il manquait de la place sur l’ordinateur de ton journal pour démarrer. rien n’a été importé. libère de l’espace, puis réimporte l’export.

journal.window.import.body.status.reason.not.started = l’importation n’a pas démarré. rien n’a été importé.

journal.window.import.body.status.reason.not.this.import = cet export ne correspond pas à cette importation. rien n’a été importé.

journal.window.import.body.status.reason.other = l’importation s’est arrêtée avant la fin.

journal.window.import.body.status.reason.permission = le journal n’avait pas l’autorisation d’ouvrir l’export.

journal.window.import.body.status.reason.preview.again = la facette, le fuseau horaire ou l’export a changé depuis l’aperçu. rien n’a été importé. réimporte l’export depuis la carte { $slot1 }.

journal.window.import.body.status.reason.whole.export = l’importation { $slot1 } lit toujours l’export entier. rien n’a été importé.

journal.window.import.body.status.reason.windows.not.saving = trop de parties de ton journal d’affilée n’ont pas pu être enregistrées. l’importation s’est arrêtée.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }libère de l’espace, puis réimporte l’export.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }réimporte l’export pour terminer.

journal.window.import.body.status.upload.limit.mac = cet export dépasse 4,3 { $slot1 }, la limite d’envoi de cette page. dans le menu journal de l’app journal, choisis "ouvrir le terminal d’administration", puis lance : { $slot2 }

journal.window.import.body.status.upload.limit.other = cet export dépasse 4,3 { $slot1 }, la limite d’envoi de cette page. depuis un terminal sur l’ordinateur de ton journal, lance : { $slot2 }

journal.window.import.bulk.keep.file = garder une copie de ce fichier

journal.window.import.bulk.keep.zip = garder une copie de tout le { $slot1 }

journal.window.import.bulk.paused = le traitement des jours plus anciens est en pause. ces jours attendront que tu le reprennes.

journal.window.import.bulk.thoughts.zero = 0 réflexion

journal.window.import.button.label.check.status = vérifier l’état

journal.window.import.button.label.choose.folder = choisir un dossier

journal.window.import.button.label.next = suivant

journal.window.import.button.label.prev = précédent

journal.window.import.button.label.preview.import = voir l’aperçu de l’importation

journal.window.import.button.label.validate = valider

journal.window.import.catalog.empty = aucun outil d’importation ne correspond à "{ $query }".

journal.window.import.catalog.facets.aria = filtrer les outils d’importation par catégorie

journal.window.import.catalog.heading = importer depuis une app ou un export

journal.window.import.catalog.reset = tout afficher

journal.window.import.catalog.search.aria = rechercher des outils d’importation

journal.window.import.catalog.search.clear = effacer la recherche

journal.window.import.catalog.search.placeholder = rechercher des apps ou des formats…

journal.window.import.column.heading.entries = entrées

journal.window.import.column.heading.file = fichier

journal.window.import.column.heading.imported.at = importé le

journal.window.import.column.heading.imported.to = jour dans le journal

journal.window.import.column.heading.source = source

journal.window.import.column.heading.status = état

journal.window.import.consent.import.removal.erasenow.erase.now = effacer maintenant

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = les entités détectées perdent aussi la référence, et les échantillons associés quittent tes voix connues. les entités dont tu t’occupes restent. les textes à leur sujet peuvent encore citer l’importation.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = les entités détectées perdent aussi la référence, et les échantillons associés quittent tes voix connues. les entités dont tu t’occupes ne sont pas effacées. les textes à leur sujet peuvent encore citer l’importation.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = les entités détectées perdent aussi ces références, et les échantillons qui en viennent quittent tes voix connues. les entités dont tu t’occupes restent. les textes à leur sujet peuvent encore citer ces importations.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = les entités détectées perdent aussi ces liens, et les échantillons qui en viennent quittent tes voix connues. les entités dont tu t’occupes ne sont pas effacées. les textes sur elles peuvent encore citer ces importations.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = cela efface les éléments propres à l’importation :

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = cela déplace les éléments propres à l’importation :

journal.window.import.consent.import.removal.movetotrash.move.to.trash = mettre à la corbeille

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = cela efface les segments de chaque importation, ses fichiers d’origine conservés et sa ligne dans ton historique.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = cela déplace les segments de chaque importation, ses fichiers d’origine conservés et sa ligne dans ton historique.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = l’importation quitte ton journal et ne peut plus être récupérée.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = l’importation quitte ton journal et attend dans la corbeille. tu peux la récupérer avant son effacement.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = ces importations quittent ton journal et ne peuvent plus être récupérées.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = ces importations quittent ton journal pour la corbeille. tu peux récupérer chacune avant son effacement.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = certains éléments peuvent rester, parce qu’une importation précédente les a ajoutés à ton journal en premier. ils relèvent de cette importation précédente.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = certains éléments peuvent rester sans être effacés, parce qu’une importation précédente les a ajoutés à ton journal en premier. ils relèvent de cette importation précédente.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = certains éléments peuvent rester, parce qu’une importation précédente les a ajoutés à ton journal en premier. ils relèvent de cette importation précédente.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = certains éléments peuvent rester sans être effacés, parce qu’une importation précédente les a ajoutés à ton journal en premier. ils relèvent de cette importation précédente.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = les activités qui en sont issues perdent la référence. ses résumés de jours et de semaines quittent la recherche. ton journal les réécrit à partir de ce qui reste, avec la réflexion que tu as choisie.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = les activités, résumés et entités qui en sont issus ailleurs dans ton journal ne sont pas effacés et peuvent encore la mentionner.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = les activités, résumés et entités qui en sont issus ailleurs dans ton journal restent en place et peuvent encore la mentionner.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = les activités, résumés et entités qui en sont issus ailleurs dans ton journal ne sont pas effacés et peuvent encore les mentionner.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = les activités, résumés et entités qui en sont issus ailleurs dans ton journal restent en place et peuvent encore les mentionner.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = les activités qui en sont issues perdent ces références, et les résumés de ces jours et semaines quittent la recherche. ton journal les réécrit à partir de ce qui reste, avec la réflexion que tu as choisie.

journal.window.import.consent.import.removal.title.delete.this.import = supprimer cette importation ?

journal.window.import.consent.import.removal.title.erase.this.import.now = effacer cette importation maintenant ?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = tous les éléments restent sans être effacés. une importation précédente les a ajoutés à ton journal en premier et ils lui restent associés.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = tous les éléments restent. une importation précédente les a ajoutés à ton journal en premier et ils lui restent associés.

journal.window.import.consent.removal.again.apple.health.erase = chaque export Apple Health contient tout ton historique. en réimporter un rétablit ce que cette opération efface.

journal.window.import.consent.removal.again.apple.health.move = chaque export Apple Health contient tout ton historique. en réimporter un rétablit ce que cette opération supprime.

journal.window.import.consent.removal.again.oura.erase = une synchronisation Oura laisse de côté ce que cette opération efface. une synchronisation que tu demandes pour les jours concernés ramène ces données.

journal.window.import.consent.removal.again.oura.move = une synchronisation Oura laisse de côté ce que cette opération supprime. une synchronisation que tu demandes pour les jours concernés ramène ces données.

journal.window.import.consent.removal.again.strava.erase = réimporter un téléchargement Strava rétablit les entraînements que cette opération efface.

journal.window.import.consent.removal.again.strava.move = réimporter un téléchargement Strava rétablit les entraînements que cette opération supprime.

journal.window.import.consent.removal.multiple.erase = { $quantity ->
    [one] effacer { $import_count } importation maintenant ?
    [many] effacer { $import_count } d’importations maintenant ?
    *[other] effacer { $import_count } importations maintenant ?
    }

journal.window.import.consent.removal.multiple.move = { $quantity ->
    [one] supprimer { $import_count } importation ?
    [many] supprimer { $import_count } d’importations ?
    *[other] supprimer { $import_count } importations ?
    }

journal.window.import.consent.removal.storage.total = taille totale : { $storage }

journal.window.import.content.fallback.activity.numbered = Activité { $number }

journal.window.import.content.fallback.audio = Importation audio

journal.window.import.content.fallback.conversation.numbered = Conversation { $number }

journal.window.import.content.fallback.conversation.segment = Segment de conversation

journal.window.import.content.fallback.event.untitled = Évènement sans titre

journal.window.import.content.fallback.image = Importation d’image

journal.window.import.content.fallback.note = Note

journal.window.import.content.month.heading.count = { $quantity ->
    [one] { $month } { $year }, { $count } élément
    [many] { $month } { $year }, { $count } d’éléments
    *[other] { $month } { $year }, { $count } éléments
    }

journal.window.import.content.speaker.assistant = Assistant

journal.window.import.content.speaker.human = Humain

journal.window.import.content.speaker.unknown = Inconnu

journal.window.import.content.speaker.you = Toi

journal.window.import.content.type.audio = audio

journal.window.import.content.type.conversation = conversation

journal.window.import.content.type.document = document

journal.window.import.content.type.event = évènement

journal.window.import.content.type.highlight.group = passages surlignés

journal.window.import.content.type.image = image

journal.window.import.content.type.note = note

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = entrées ayant des versions en conflit

journal.window.import.day.one.damaged = pièces jointes illisibles

journal.window.import.day.one.files = ton journal n’a pas pu lire les fichiers de ce { $slot2 }. essaie un nouvel export { $slot1 }.

journal.window.import.day.one.future = entrées datées après aujourd’hui

journal.window.import.day.one.identity = entrées sans identifiant { $slot1 }

journal.window.import.day.one.invalid = ton journal n’a pas pu lire les entrées de cet export. essaie un nouvel export { $slot1 }.

journal.window.import.day.one.matched = entrées déjà présentes dans ton journal

journal.window.import.day.one.missing = pièces jointes absentes de l’export

journal.window.import.day.one.removed = entrées que tu as déjà retirées

journal.window.import.day.one.saved = ton journal n’a pas pu déterminer où il avait enregistré une entrée { $slot1 }.

journal.window.import.day.one.size = cet export est trop volumineux pour être lu. essaie un export { $slot1 } plus petit.

journal.window.import.day.one.unlinked = fichiers sans entrée correspondante

journal.window.import.day.one.unplaced = entrées sans date exploitable

journal.window.import.day.one.unsupported = pièces jointes dans un format que ton journal ne sait pas lire

journal.window.import.day.one.verify = ton journal n’a pas pu vérifier une pièce jointe de cet export.

journal.window.import.day.one.version = ton journal sait lire les exports { $slot1 } { $slot2 } au format version 1.0.

journal.window.import.daylio.added = { $count ->
        [one] { $count } entrée ajoutée.
        [many] { $count } d’entrées ajoutées.
       *[other] { $count } entrées ajoutées.
    }

journal.window.import.daylio.choice.add = ajouter { $sample } comme entrée distincte

journal.window.import.daylio.choice.edit = mettre à jour { $sample } avec cette entrée Daylio

journal.window.import.daylio.choice.include = importer { $sample }

journal.window.import.daylio.choice.keep = garder l’entrée déjà dans ton journal pour { $sample }

journal.window.import.daylio.choice.keep.on = garder cette entrée le { $when }

journal.window.import.daylio.choice.move.to = déplacer cette entrée au { $when }

journal.window.import.daylio.choice.omit = exclure { $sample }

journal.window.import.daylio.choice.replace = déplacer { $sample } à l’heure indiquée dans cet aperçu.

journal.window.import.daylio.conflict = ces journées ont changé. rien n’a été écrit.

journal.window.import.daylio.days = { $count ->
        [one] { $count } jour.
        [many] { $count } de jours.
       *[other] { $count } jours.
    }

journal.window.import.daylio.edited = { $count ->
        [one] { $count } entrée mise à jour.
        [many] { $count } d’entrées mises à jour.
       *[other] { $count } entrées mises à jour.
    }

journal.window.import.daylio.fold.ask = { $when } s’est produit deux fois. duquel s’agit-il ?

journal.window.import.daylio.fold.earlier = le premier

journal.window.import.daylio.fold.later = le second

journal.window.import.daylio.interrupted = l’importation s’est arrêtée avant la fin. le fichier reste ici pour réessayer.

journal.window.import.daylio.kept = le fichier d’origine reste dans ton journal.

journal.window.import.daylio.moved = { $count ->
        [one] { $count } entrée déplacée.
        [many] { $count } d’entrées déplacées.
       *[other] { $count } entrées déplacées.
    }

journal.window.import.daylio.page = page

journal.window.import.daylio.review.add = { $count ->
        [one] { $count } entrée à ajouter.
        [many] { $count } d’entrées à ajouter.
       *[other] { $count } entrées à ajouter.
    }

journal.window.import.daylio.review.move = { $count ->
        [one] { $count } entrée à déplacer.
        [many] { $count } d’entrées à déplacer.
       *[other] { $count } entrées à déplacer.
    }

journal.window.import.daylio.review.omit = { $count ->
        [one] { $count } entrée à exclure.
        [many] { $count } d’entrées à exclure.
       *[other] { $count } entrées à exclure.
    }

journal.window.import.daylio.review.update = { $count ->
        [one] { $count } entrée à mettre à jour.
        [many] { $count } d’entrées à mettre à jour.
       *[other] { $count } entrées à mettre à jour.
    }

journal.window.import.daylio.row.date = impossible de lire la date dans l’entrée { $record }.

journal.window.import.daylio.row.fields = l’entrée { $record } n’a pas le même nombre de colonnes que l’en-tête CSV.

journal.window.import.daylio.row.gap = les horloges ont sauté l’heure de l’entrée { $record } dans le fuseau horaire choisi.

journal.window.import.daylio.row.time = impossible de lire l’heure dans l’entrée { $record }.

journal.window.import.daylio.selection = l’un de tes choix d’importation n’est plus disponible. vérifie tes choix et réessaie.

journal.window.import.daylio.skipped = { $count ->
        [one] { $count } entrée laissée de côté.
        [many] { $count } d’entrées laissées de côté.
       *[other] { $count } entrées laissées de côté.
    }

journal.window.import.daylio.stale = cet aperçu ne correspond plus à ton journal. vérifie à nouveau l’importation.

journal.window.import.daylio.unchanged = aucune nouvelle entrée ajoutée.

journal.window.import.daylio.zone = fuseau horaire

journal.window.import.daylio.zone.unknown = le fuseau horaire { $zone } n’est pas reconnu.

journal.window.import.detail.content.attendees = { $quantity ->
    [one] { $count } participant
    [many] { $count } de participants
    *[other] { $count } participants
    }

journal.window.import.detail.content.duration.minutes = { $minutes } min

journal.window.import.detail.content.highlights = { $quantity ->
    [one] { $count } passage surligné
    [many] { $count } de passages surlignés
    *[other] { $count } passages surlignés
    }

journal.window.import.detail.content.messages = { $quantity ->
    [one] { $count } message
    [many] { $count } de messages
    *[other] { $count } messages
    }

journal.window.import.detail.content.summary.count = { $quantity ->
    [one] { $source_name }, { $count } élément
    [many] { $source_name }, { $count } d’éléments
    *[other] { $source_name }, { $count } éléments
    }

journal.window.import.detail.count.entities = { $quantity ->
    [one] { $count } entité
    [many] { $count } d’entités
    *[other] { $count } entités
    }

journal.window.import.detail.count.entries = { $quantity ->
    [one] { $count } entrée
    [many] { $count } d’entrées
    *[other] { $count } entrées
    }

journal.window.import.detail.count.files = { $quantity ->
    [one] { $count } fichier
    [many] { $count } de fichiers
    *[other] { $count } fichiers
    }

journal.window.import.detail.duration.completed.day = { $quantity ->
    [one] terminé en { $count } jour
    [many] terminé en { $count } de jours
    *[other] terminé en { $count } jours
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
    [one] terminé en { $count } heure
    [many] terminé en { $count } d’heures
    *[other] terminé en { $count } heures
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
    [one] terminé en { $count } minute
    [many] terminé en { $count } de minutes
    *[other] terminé en { $count } minutes
    }

journal.window.import.detail.duration.completed.short = terminé en moins d’une minute

journal.window.import.detail.duration.elapsed.day = { $quantity ->
    [one] { $count } jour
    [many] { $count } de jours
    *[other] { $count } jours
    }

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
    [one] { $count } heure
    [many] { $count } d’heures
    *[other] { $count } heures
    }

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
    [one] { $count } minute
    [many] { $count } de minutes
    *[other] { $count } minutes
    }

journal.window.import.detail.duration.elapsed.short = moins d’une minute

journal.window.import.detail.heading.timestamp = importation : { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
    [one] { $count } jour de données du corps était masqué dans l’archive et reste masqué dans ce journal.
    [many] { $count } de jours de données du corps étaient masqués dans l’archive et restent masqués dans ce journal.
    *[other] { $count } jours de données du corps étaient masqués dans l’archive et restent masqués dans ce journal.
    }

journal.window.import.detail.merge.clock.hours = { $quantity ->
    [one] { $count } heure de données { $source } pourrait s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.
    [many] { $count } d’heures de données { $source } pourraient s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.
   *[other] { $count } heures de données { $source } pourraient s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.
}

journal.window.import.detail.merge.clock.under.hour = moins d’une heure de données { $source } pourrait s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.

journal.window.import.detail.merge.copied = { $quantity ->
    [one] { $count } copié
    [many] { $count } copiés
    *[other] { $count } copiés
    }

journal.window.import.detail.merge.errored = { $quantity ->
    [one] { $count } en erreur
    [many] { $count } en erreur
    *[other] { $count } en erreur
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
    [one] { $count } lien d’entité laissé de côté
    [many] { $count } de liens d’entité laissés de côté
    *[other] { $count } liens d’entité laissés de côté
    }

journal.window.import.detail.merge.owner.collision = ce journal appartient à { $journal_owner } et le journal importé appartient à { $archive_owner } d’après ses données. la propriété de ce journal ne change pas. l’autre personne a été ajoutée comme entité ordinaire.

journal.window.import.detail.merge.owner.collision.staged = ce journal appartient à { $journal_owner } et le journal importé appartient à { $archive_owner } d’après ses données. la propriété de ce journal ne change pas. les informations sur l’autre personne ont été mises de côté, sans être ajoutées.

journal.window.import.detail.merge.skipped = { $quantity ->
    [one] { $count } ignoré
    [many] { $count } ignorés
    *[other] { $count } ignorés
    }

journal.window.import.detail.merge.staged = { $quantity ->
        [one] { $count } mise de côté, non ajoutée
        [many] { $count } mises de côté, non ajoutées
       *[other] { $count } mises de côté, non ajoutées
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
        [one] { $count } autre entité mise de côté
        [many] { $count } d’autres entités mises de côté
       *[other] { $count } autres entités mises de côté
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
    [one] impossible d’extraire { $count } page
    [many] impossible d’extraire { $count } de pages
    *[other] impossible d’extraire { $count } pages
    }

journal.window.import.detail.preview.recordings = { $recording_quantity ->
    [one] { $day_quantity ->
        [one] { $recordings } segment sur { $days } jour
        [many] { $recordings } segment sur { $days } de jours
        *[other] { $recordings } segment sur { $days } jours
        }
    [many] { $day_quantity ->
        [one] { $recordings } de segments sur { $days } jour
        [many] { $recordings } de segments sur { $days } de jours
        *[other] { $recordings } de segments sur { $days } jours
        }
    *[other] { $day_quantity ->
        [one] { $recordings } segments sur { $days } jour
        [many] { $recordings } segments sur { $days } de jours
        *[other] { $recordings } segments sur { $days } jours
        }
    }

journal.window.import.detail.provenance.importer = outil d’importation { $source_type }

journal.window.import.detail.provenance.processed = traité le { $finished_at }

journal.window.import.drop.already.imported = déjà dans ton journal.

journal.window.import.drop.analyzing = vérification de { $filename }…

journal.window.import.drop.aria = déposer des fichiers à importer

journal.window.import.drop.choose = choisir des fichiers…

journal.window.import.drop.clear = effacer

journal.window.import.drop.confirm.cta = confirmer les détails

journal.window.import.drop.continue.cta = continuer avec { $source }

journal.window.import.drop.error.generic = impossible de lire ce fichier. réessaie.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = dépose des fichiers ici

journal.window.import.drop.open.existing = ouvrir l’importation existante

journal.window.import.drop.override.error = impossible de changer d’outil d’importation. réessaie.

journal.window.import.drop.override.label = mauvais outil d’importation ?

journal.window.import.drop.override.saving = changement d’outil d’importation…

journal.window.import.drop.paste = coller du texte

journal.window.import.drop.recognized = reconnu : { $source } · { $filename }

journal.window.import.drop.review.cta = vérifier avant d’importer

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, audio ou images. ton journal identifie le format.

journal.window.import.drop.sync.prompt.ics.body = tu peux importer les évènements en continu depuis l’app solstone sur iphone, ipad ou android, ou importer ce fichier une seule fois.

journal.window.import.drop.sync.prompt.ics.heading = importer les évènements en continu ou cette fois seulement ?

journal.window.import.drop.sync.prompt.ics.once = importer ce fichier une fois

journal.window.import.drop.sync.prompt.ics.sync = voir le calendrier dans sources

journal.window.import.field.label.context = contexte

journal.window.import.field.label.date = date

journal.window.import.field.label.keep.originals = garder les fichiers d’origine

journal.window.import.field.label.manifest.filename = nom du fichier manifeste

journal.window.import.field.label.source = source

journal.window.import.field.label.time.zone.in.recording.filenames = fuseau horaire dans les noms des enregistrements

journal.window.import.field.placeholder.e.g.paste.from.notes.app = par exemple, coller depuis l’app de notes

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = par exemple, déjeuner de rae avec joe

journal.window.import.field.placeholder.e.g.weekly.planning = par exemple, planning de la semaine

journal.window.import.field.placeholder.paste.text.here = colle le texte ici…

journal.window.import.field.placeholder.search.items = rechercher des éléments…

journal.window.import.guide.apple.health.line1 = récupère ton export { $slot1 }

journal.window.import.guide.apple.health.line11 = avant d’importer

journal.window.import.guide.apple.health.line13 = cette importation lit les entraînements, le sommeil, les minutes de pleine conscience, la fréquence cardiaque et les autres mesures, les totaux par jour comme les pas et la distance, et les entrées comme l’alimentation et les symptômes. le reste est laissé de côté et le résumé nomme les types ignorés. les données importées restent dans le dossier de ton journal, donc elles vont partout où ce dossier est copié. ta sauvegarde chiffrée les inclut si tu l’utilises. l’export lui-même n’est pas conservé après l’importation.

journal.window.import.guide.apple.health.line15 = réimporter le même export rétablit seulement ce que tu as supprimé, et un export plus récent ajoute aussi les nouveautés. une journée que tu as masquée dans la vue corps reste masquée.

journal.window.import.guide.apple.health.line3.v2 = sur ton iphone, ouvre l’app **Santé**

journal.window.import.guide.apple.health.line4.v2 = appuie sur **Résumé**, puis sur ta photo ou tes initiales en haut à droite

journal.window.import.guide.apple.health.line5.v2 = appuie sur **Exporter toutes les données Santé**, puis sur **Exporter**. un long historique peut prendre du temps. laisse l’app ouverte jusqu’à la fin

journal.window.import.guide.apple.health.line6 = envoie { $slot1 } à l’appareil depuis lequel tu téléverses. soit { $slot2 } vers un mac, soit l’enregistrer dans Fichiers et le copier jusqu’à cet appareil. les deux marchent

journal.window.import.guide.apple.health.line7 = téléverse-le ici

journal.window.import.guide.apple.health.line9 = si l’export se termine presque aussitôt et que le fichier est minuscule, il a échoué. relance l’export.

journal.window.import.guide.apple.journal.line1 = récupère ton export { $slot1 }

journal.window.import.guide.apple.journal.line11 = réimporter le même export ignore les entrées, photos et enregistrements déjà ici, et un export plus récent ajoute les nouveautés et modifications. l’export n’est pas conservé après l’importation.

journal.window.import.guide.apple.journal.line3.v2 = sur iphone ou ipad, ouvre **Réglages**, appuie sur **Apps**, puis **Journal**, appuie sur **Exporter l’ensemble des entrées du journal** et enregistre le dossier { $slot1 } dans **Fichiers**.

journal.window.import.guide.apple.journal.line4.v2 = sur ton mac, ouvre **Journal**, choisis **Fichier > Exporter** et enregistre le dossier { $slot1 }.

journal.window.import.guide.apple.journal.line5 = compresse le dossier { $slot1 } en .zip pour le téléverser ici, ou importe le dossier via l’app solstone sur ton iphone, ipad ou mac.

journal.window.import.guide.apple.journal.line7 = avant d’importer

journal.window.import.guide.apple.journal.line9 = cette importation lit tes entrées, questions, humeurs, lieux, cartes d’entraînement, photos et enregistrements vocaux. les enregistrements vocaux sont transcrits en arrière-plan. pour inclure les photos HEIC, importe le dossier via l’app solstone sur ton iphone, ipad ou mac, qui les convertit en JPEG avant qu’elles entrent dans ton journal. téléverser directement un .zip ignore les photos HEIC et indique combien ont été laissées de côté.

journal.window.import.guide.chatgpt.line1 = exporte ton historique { $slot1 }

journal.window.import.guide.chatgpt.line3 = ouvre [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = clique sur ton icône de profil en bas à gauche

journal.window.import.guide.chatgpt.line5 = sélectionne { $slot1 }

journal.window.import.guide.chatgpt.line6 = va dans { $slot1 }

journal.window.import.guide.chatgpt.line7 = clique sur { $slot1 }

journal.window.import.guide.chatgpt.line8 = tu recevras un e-mail avec un lien de téléchargement. cela peut prendre quelques minutes

journal.window.import.guide.chatgpt.line9 = télécharge le fichier { $slot1 } depuis l’e-mail

journal.window.import.guide.claude.line1 = exporte ton historique { $slot1 }

journal.window.import.guide.claude.line3 = ouvre [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = clique sur ton icône de profil en bas à gauche

journal.window.import.guide.claude.line5 = sélectionne { $slot1 }

journal.window.import.guide.claude.line6 = sélectionne { $slot1 } dans la barre latérale, puis descends jusqu’à { $slot2 }

journal.window.import.guide.claude.line7 = clique sur { $slot1 }

journal.window.import.guide.claude.line8 = tu recevras un e-mail avec un lien de téléchargement

journal.window.import.guide.claude.line9 = télécharge le fichier { $slot1 } depuis l’e-mail

journal.window.import.guide.day.one.copy = garder l’original enregistre tout le { $slot1 }, y compris les entrées hors des dates que tu choisis.

journal.window.import.guide.day.one.export = dans { $slot1 }, exporte ton journal en { $slot2 } avec les médias souhaités. garde l’export en archive ZIP.

journal.window.import.guide.day.one.review = une fois que ton journal a vérifié le { $slot1 }, choisis une plage de dates pour voir combien de jours l’importation modifiera.

journal.window.import.guide.daylio.export = dans { $slot1 }, ouvre { $slot2 }, puis { $slot3 }, et choisis { $slot4 }.

journal.window.import.guide.daylio.media = les photos et mémos vocaux restent dans { $slot1 }. le { $slot2 } contient tes entrées en texte.

journal.window.import.guide.daylio.share = partage le fichier avec l’app solstone ou choisis-le ici.

journal.window.import.guide.daylio.title = récupère ton export { $slot1 }

journal.window.import.guide.facebook.download = { $slot1 } te prévient quand tes fichiers sont prêts. télécharge-les sans trop attendre, car les liens expirent.

journal.window.import.guide.facebook.encrypted = les discussions { $slot1 } chiffrées de bout en bout arrivent dans un téléchargement séparé. cette importation ne peut pas inclure ce { $slot2 }.

journal.window.import.guide.facebook.format = choisis le format { $slot1 } et une plage de dates qui couvre toute la période. d’autres réglages sont peut-être déjà sélectionnés.

journal.window.import.guide.facebook.left = ton journal garde de petites copies des photos de tes publications et de tes albums et, si tu veux, de tes discussions. les vidéos, messages vocaux { $slot1 } et photos en taille réelle ne sont pas importés.

journal.window.import.guide.facebook.open = sur { $slot1 }, ouvre les paramètres et cherche l’option pour exporter tes informations. choisis de les exporter vers ton appareil.

journal.window.import.guide.facebook.several = si tu reçois plusieurs fichiers { $slot1 }, commence par celui qui contient tes publications ou tes discussions. tu peux y ajouter ceux qui ne contiennent que des photos et des vidéos avant de lancer l’importation.

journal.window.import.guide.facebook.sign.in = ton journal ne garde pas le { $slot1 } après l’importation. celui que tu as téléchargé peut contenir une connexion { $slot2 } enregistrée, alors supprime-le quand tu as terminé.

journal.window.import.guide.gemini.line1 = exporte ton historique { $slot1 }

journal.window.import.guide.gemini.line10 = télécharge le fichier { $slot1 } quand il est prêt

journal.window.import.guide.gemini.line3 = va sur [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = clique sur { $slot1 }

journal.window.import.guide.gemini.line5 = descends et sélectionne uniquement { $slot1 }

journal.window.import.guide.gemini.line6 = clique sur { $slot1 }, puis désélectionne tout sauf { $slot2 }

journal.window.import.guide.gemini.line7 = clique sur { $slot1 }, puis descends et clique sur { $slot2 }

journal.window.import.guide.gemini.line8 = choisis { $slot1 }, le type de fichier { $slot2 } et la taille voulue

journal.window.import.guide.gemini.line9 = clique sur { $slot1 }. selon ton historique, cela peut prendre quelques minutes ou plusieurs heures

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = sélectionne dans la barre latérale le calendrier à exporter

journal.window.import.guide.ics.line11 = va dans { $slot1 }

journal.window.import.guide.ics.line12 = enregistre le fichier { $slot1 }

journal.window.import.guide.ics.line13 = téléverse-le ici

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = ouvre le [calendrier { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line18 = va dans { $slot1 }

journal.window.import.guide.ics.line19 = sélectionne { $slot1 }

journal.window.import.guide.ics.line20 = sous { $slot1 }, sélectionne le calendrier et choisis { $slot2 }

journal.window.import.guide.ics.line21 = clique sur le lien { $slot1 } pour télécharger

journal.window.import.guide.ics.line22 = téléverse le fichier { $slot1 } ici

journal.window.import.guide.ics.line3 = ouvre les [paramètres de { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line4 = clique sur { $slot1 }. cela télécharge un fichier { $slot2 } contenant des fichiers { $slot3 } par calendrier

journal.window.import.guide.ics.line5 = téléverse le fichier { $slot1 } ici

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = ouvre l’app { $slot1 } sur ton Mac

journal.window.import.guide.journal.archive.line1 = déplacer un journal

journal.window.import.guide.journal.archive.line3 = dans le journal à déplacer, ouvre l’écran d’importation.

journal.window.import.guide.journal.archive.line4 = choisis { $slot1 }, puis sélectionne { $slot2 }.

journal.window.import.guide.journal.archive.line5 = transfère le fichier { $slot1 } téléchargé vers ce journal.

journal.window.import.guide.journal.archive.line6 = téléverse le fichier { $slot1 } ici. sélectionne { $slot2 } pour vérifier les jours qu’il contient, puis { $slot3 } pour le fusionner.

journal.window.import.guide.journal.archive.line8 = si l’autre journal est sur un autre ordinateur, télécharge d’abord son { $slot1 } depuis son écran d’importation, puis téléverse-le ici.

journal.window.import.guide.journal.archive.v2.heading = fusionner l’export d’un autre journal

journal.window.import.guide.journal.archive.v2.intro = la fusion ajoute des données à ce journal. elle ne permet aucun retour en arrière.

journal.window.import.guide.journal.archive.v2.note = le .zip est une copie lisible de ton journal. retire-le de tes téléchargements après la fusion.

journal.window.import.guide.journal.archive.v2.step1 = dans l’autre journal, ouvre l’exportation pour préparer une copie .zip complète.

journal.window.import.guide.journal.archive.v2.step2 = transfère ce fichier .zip vers cet ordinateur et téléverse-le ci-dessous.

journal.window.import.guide.journal.archive.v2.step3 = sélectionne l’aperçu pour vérifier le contenu, puis confirme la fusion dans ce journal.

journal.window.import.guide.linkedin.also = cette importation inclut aussi tes articles, tes recommandations, ton profil et les discussions où tu as écrit.

journal.window.import.guide.linkedin.choose = choisis l’archive de données la plus complète, puis demande-la. les options plus réduites laissent de côté tes publications, commentaires et réactions.

journal.window.import.guide.linkedin.discard = ton journal ne garde pas le { $slot1 } après l’importation. celui que tu as téléchargé peut encore contenir tes messages et les informations de ton compte, alors supprime-le quand tu as terminé.

journal.window.import.guide.linkedin.download = télécharge le { $slot1 } peu après cet e-mail. le lien ne fonctionne plus au bout de 72 heures.

journal.window.import.guide.linkedin.left = elle n’inclut pas les photos ni les vidéos, ni les fichiers envoyés dans les messages.

journal.window.import.guide.linkedin.open = sur un ordinateur, ouvre les paramètres de confidentialité des données sur { $slot1 } et cherche l’option pour obtenir une copie de tes données.

journal.window.import.guide.linkedin.wait = { $slot1 } peut envoyer un e-mail en quelques minutes et un autre jusqu’à deux jours plus tard. attends le second, qui contient tout.

journal.window.import.guide.mem.open = dans { $slot1 }, sur un ordinateur, ouvre les paramètres, choisis "{ $slot2 }", puis "{ $slot3 }".

journal.window.import.guide.mem.choose = choisis "{ $slot1 }" et lance l’export.

journal.window.import.guide.mem.download = quand il est prêt, télécharge le { $slot1 } et importe-le tel quel. ne le décompresse pas.

journal.window.import.guide.mem.also = chaque note va au jour où tu l’as créée dans { $slot1 }, avec les noms de ses collections. ses images vont au même jour. une transcription de réunion est importée quand elle se trouve dans la note ou dans un fichier texte lié à la note.

journal.window.import.guide.mem.left = les enregistrements, les PDF et les autres fichiers ne sont pas encore importés. pour garder tes enregistrements, fais un second export avec les enregistrements audio sélectionnés, et conserve ce { $slot1 }.

journal.window.import.guide.mem.discard = ton journal supprime sa copie du { $slot1 } après l’importation. garde celui que tu as téléchargé. { $slot2 } ferme le 15 janvier 2027, et tu ne pourras plus exporter ensuite.

journal.window.import.guide.step.number = étape { $step_number }

journal.window.import.guide.strava.line1 = récupère ton téléchargement { $slot1 }

journal.window.import.guide.strava.line10 = le téléchargement peut être volumineux, car il contient tes photos, entre autres. l’importation n’ouvre que la liste de tes entraînements dedans, { $slot1 }. si tu préfères ne pas téléverser le reste, décompresse-le et téléverse juste ce fichier.

journal.window.import.guide.strava.line12 = avant d’importer

journal.window.import.guide.strava.line14 = les entraînements restent dans le dossier de ton journal et vont donc là où ce dossier est copié. la sauvegarde chiffrée les inclut si tu l’utilises. ton téléchargement { $slot1 } lui-même n’est pas conservé après l’importation.

journal.window.import.guide.strava.line3 = connecte-toi sur strava.com depuis un ordinateur. { $slot1 } ne propose le téléchargement que sur son site, pas dans son app

journal.window.import.guide.strava.line4 = survole ton nom en haut à droite et choisis { $slot1 }

journal.window.import.guide.strava.line5 = choisis { $slot1 }, puis { $slot2 } sous { $slot3 }

journal.window.import.guide.strava.line6 = choisis { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } t’envoie un lien par e-mail. cela peut prendre quelques heures. télécharge le { $slot2 }

journal.window.import.guide.strava.line8 = téléverse-le ici

journal.window.import.handoff.busy = l’app ajoute encore des fichiers. réessaie dans un instant.

journal.window.import.handoff.cancelled = aucun fichier choisi

journal.window.import.handoff.date = choisis une date ou laisse le champ vide pour laisser ton journal choisir.

journal.window.import.handoff.delivered = { $name } est arrivé dans ton journal

journal.window.import.handoff.device = depuis { $device }

journal.window.import.handoff.health.expiry = vérifie cet export dans l’heure, avant que ton journal ne retire la copie en attente.

journal.window.import.handoff.health.review = vérifier l’importation Apple Health

journal.window.import.handoff.health.unavailable = impossible d’ouvrir cet export. choisis-le à nouveau pour le vérifier.

journal.window.import.handoff.notebook = nom du carnet (facultatif)

journal.window.import.handoff.origin.android = depuis l’app solstone pour android

journal.window.import.handoff.origin.browser = depuis ton navigateur

journal.window.import.handoff.origin.cli = depuis la ligne de commande

journal.window.import.handoff.origin.desktop = depuis un ordinateur

journal.window.import.handoff.origin.ios = depuis l’app solstone pour iphone et ipad

journal.window.import.handoff.origin.linux = depuis l’app solstone pour linux

journal.window.import.handoff.origin.macos = depuis l’app solstone pour mac

journal.window.import.handoff.origin.mobile = depuis un appareil mobile

journal.window.import.handoff.origin.windows = depuis l’app solstone pour windows

journal.window.import.handoff.refused = l’app n’a pas pu ajouter ce fichier. réessaie.

journal.window.import.handoff.sending = envoi de { $name } en cours

journal.window.import.handoff.waiting = en attente d’envoi de { $name }

journal.window.import.history.archive.left.out = { $quantity ->
    [one] { $count } élément de l’archive laissé de côté
    [many] { $count } d’éléments de l’archive laissés de côté
    *[other] { $count } éléments de l’archive laissés de côté
    }

journal.window.import.history.archive.processing = { $quantity ->
    [one] { $count } en attente de traitement
    [many] { $count } en attente de traitement
    *[other] { $count } en attente de traitement
    }

journal.window.import.history.archive.rejected = { $quantity ->
    [one] { $count } partie refusée
    [many] { $count } de parties refusées
    *[other] { $count } parties refusées
    }

journal.window.import.history.archive.remaining = { $quantity ->
    [one] { $count } à enregistrer
    [many] { $count } à enregistrer
    *[other] { $count } à enregistrer
    }

journal.window.import.history.archive.saved = { $quantity ->
    [one] { $count } partie enregistrée
    [many] { $count } de parties enregistrées
    *[other] { $count } parties enregistrées
    }

journal.window.import.history.archive.unavailable = { $quantity ->
    [one] { $count } indisponible
    [many] { $count } indisponibles
    *[other] { $count } indisponibles
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    [one] { $imports } importation, nombre indisponible.
    [many] { $imports } d’importations, nombre indisponible.
   *[other] { $imports } importations, nombre indisponible.
}

journal.window.import.history.count.summary = { $import_quantity ->
    [one] { $entry_quantity ->
        [one] { $imports } importation, { $entries } entrée.
        [many] { $imports } importation, { $entries } d’entrées.
        *[other] { $imports } importation, { $entries } entrées.
        }
    [many] { $entry_quantity ->
        [one] { $imports } d’importations, { $entries } entrée.
        [many] { $imports } d’importations, { $entries } d’entrées.
        *[other] { $imports } d’importations, { $entries } entrées.
        }
    *[other] { $entry_quantity ->
        [one] { $imports } importations, { $entries } entrée.
        [many] { $imports } importations, { $entries } d’entrées.
        *[other] { $imports } importations, { $entries } entrées.
        }
    }

journal.window.import.history.load.more.count = { $total_quantity ->
    [one] { $shown_quantity ->
        [one] charger la suite ({ $shown_count } sur { $total_count } affiché)
        [many] charger la suite ({ $shown_count } sur { $total_count } affichés)
        *[other] charger la suite ({ $shown_count } sur { $total_count } affichés)
        }
    [many] { $shown_quantity ->
        [one] charger la suite ({ $shown_count } sur { $total_count } affiché)
        [many] charger la suite ({ $shown_count } sur { $total_count } affichés)
        *[other] charger la suite ({ $shown_count } sur { $total_count } affichés)
        }
    *[other] { $shown_quantity ->
        [one] charger la suite ({ $shown_count } sur { $total_count } affiché)
        [many] charger la suite ({ $shown_count } sur { $total_count } affichés)
        *[other] charger la suite ({ $shown_count } sur { $total_count } affichés)
        }
    }

journal.window.import.history.stalled.import = sans progression depuis 10 min. identifiant de l’importation : { $import_id }.

journal.window.import.import.delete.copy.back.back = retour

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = les données du corps importées

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = déplacement ou effacement déjà en cours. recharge la page dans une minute pour vérifier.

journal.window.import.import.delete.copy.cancel.cancel = annuler

journal.window.import.import.delete.copy.delete.delete = supprimer

journal.window.import.import.delete.copy.done.done = terminé

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = l’importation est encore en cours et n’a pas été effacée. réessaie après la fin.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = l’importation n’a pas été effacée. réessaie.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = une journée que tu masques dans la vue corps reste masquée quand tu l’importes ou la synchronises à nouveau.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = l’importation est encore en cours et n’a pas été déplacée. réessaie après la fin.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = l’importation est peut-être déjà revenue dans ton journal. recharge pour vérifier.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = l’importation est peut-être déjà effacée. recharge pour vérifier.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = l’importation est peut-être déjà dans la corbeille. recharge pour vérifier.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = l’importation est de retour dans ton journal.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = l’importation est dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = l’importation est toujours dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = l’importation est toujours dans ton journal.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = les importations sont peut-être déjà revenues dans ton journal. recharge pour vérifier.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = les importations sont peut-être déjà effacées. recharge pour vérifier.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = les importations sont peut-être déjà dans la corbeille. recharge pour vérifier.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = les importations sont de retour dans ton journal.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = les importations sont toujours dans la corbeille. réessaie depuis la corbeille.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = ses segments qui attendent à part dans la corbeille sont effacés avec l’importation.

journal.window.import.import.delete.copy.opentrash.open.trash = ouvrir la corbeille

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = les fichiers d’origine conservés

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = l’importation n’a pas été déplacée. réessaie.

journal.window.import.import.delete.copy.recover.recover = récupérer

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = sa ligne dans ton historique d’importation

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = les segments importés

journal.window.import.import.delete.copy.select.select = sélectionner

journal.window.import.import.delete.copy.selectall.select.all = tout sélectionner

journal.window.import.import.delete.copy.title.couldn.t.erase.those = impossible d’effacer ces importations

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = impossible de mettre cette importation à la corbeille

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = impossible de mettre ces importations à la corbeille

journal.window.import.import.delete.copy.title.couldn.t.recover.those = impossible de récupérer ces importations

journal.window.import.import.delete.copy.title.moved.to.the.trash = mise à la corbeille

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = ton journal n’a pas répondu

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = les entraînements importés

journal.window.import.import.source.names.audio.archive.audio.archive = archive audio

journal.window.import.import.source.names.audio.audio.folder = dossier audio

journal.window.import.import.source.names.document.document = document

journal.window.import.import.source.names.ics.calendar = calendrier

journal.window.import.import.source.names.image.image = image

journal.window.import.import.source.names.journal.archive.journal = journal

journal.window.import.import.source.names.quick.quick.import = importation rapide

journal.window.import.import.source.names.recording.meeting.audio = audio de réunion

journal.window.import.import.source.names.text.text = texte

journal.window.import.import.view.choose.the.time.zone.in.the = choisis le fuseau horaire des noms d’enregistrement ou saisis le nom du fichier manifeste.

journal.window.import.import.view.could.not.read.the.archive.size = impossible de lire la taille de l’archive

journal.window.import.import.view.could.not.read.the.import.size = impossible de lire la taille de l’importation

journal.window.import.import.view.import.failed = échec de l’importation

journal.window.import.import.view.import.status.unavailable = état de l’importation indisponible

journal.window.import.import.view.import.unconfirmed = importation non confirmée

journal.window.import.import.view.nothing.new = rien de nouveau

journal.window.import.import.view.path.not.found = Chemin introuvable

journal.window.import.import.view.please.enter.the.path.to.your = Saisis le chemin de ton dossier.

journal.window.import.import.view.please.select.a.file.to.import = Choisis un fichier à importer.

journal.window.import.import.view.recordings.saved = importation enregistrée

journal.window.import.import.view.recordings.saved.processing.continues = enregistrements enregistrés, traitement en cours

journal.window.import.import.view.validation.failed = Échec de la validation

journal.window.import.journal.archive.confirm.action = fusionner dans le journal

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
    [one] cette fusion ajoute { $days } jour, des personnes, des facettes et des importations à ce journal. impossible d’annuler la fusion ou de la supprimer comme une importation unique. les paramètres, les connexions et la sauvegarde de ce journal restent tels quels.
    [many] cette fusion ajoute { $days } de jours, des personnes, des facettes et des importations à ce journal. impossible d’annuler la fusion ou de la supprimer comme une importation unique. les paramètres, les connexions et la sauvegarde de ce journal restent tels quels.
    *[other] cette fusion ajoute { $days } jours, des personnes, des facettes et des importations à ce journal. impossible d’annuler la fusion ou de la supprimer comme une importation unique. les paramètres, les connexions et la sauvegarde de ce journal restent tels quels.
    }

journal.window.import.journal.archive.confirm.body.generic = cette fusion ajoute des jours, des personnes, des facettes et des importations à ce journal. impossible d’annuler la fusion ou de la supprimer comme une importation unique. les paramètres, les connexions et la sauvegarde de ce journal restent tels quels.

journal.window.import.journal.archive.confirm.cancel = garder à part

journal.window.import.journal.archive.confirm.title = fusionner cet export dans ton journal ?

journal.window.import.journal.archive.start.merge = lancer la fusion

journal.window.import.keep.description = importe tes notes, listes de tâches et pièces jointes Google Keep, ainsi que tes blogs Blogger, depuis une exportation Google Takeout

journal.window.import.keep.guide = dans Google Takeout, sélectionne Keep, Blogger ou les deux et exporte au format ZIP. choisis ce ZIP ici pour vérifier ce qui entre. pour les notes Keep, tu peux aussi choisir de garder ou non une copie des pièces jointes.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = choisis ton ZIP Google Takeout

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← retour aux importations

journal.window.import.link.label.back.to.sources = ← retour aux sources

journal.window.import.link.label.browse.by.kind = parcourir par type

journal.window.import.link.label.browse.what.was.imported = parcourir le contenu importé →

journal.window.import.link.label.choose.a.source = choisir une source →

journal.window.import.link.label.download.this.journal = télécharger ce journal

journal.window.import.link.label.import.another.source = importer une autre source

journal.window.import.link.label.open.export = ouvrir l’exportation

journal.window.import.link.label.see.it.in.the.body.app = voir dans la vue corps →

journal.window.import.link.label.see.when.your.devices.last.added.something = voir le dernier ajout de tes appareils →

journal.window.import.link.label.view.imported.content = voir le contenu importé

journal.window.import.option.label.all.months = tous les mois

journal.window.import.option.label.all.sources = toutes les sources

journal.window.import.option.label.choose.a.time.zone = choisir un fuseau horaire

journal.window.import.owner.desc.import.from.any.source.above = importe depuis l’une des sources ci-dessus.

journal.window.import.owner.heading.couldn.t.load.your.import.history = impossible de charger ton historique d’importation

journal.window.import.owner.heading.no.imports.match.this.filter = aucune importation ne correspond à ce filtre

journal.window.import.owner.heading.no.imports.yet = aucune importation pour l’instant

journal.window.import.owner.message.check.your.import.history.before.trying = vérifie l’historique des importations avant de réessayer.

journal.window.import.owner.title.upload.interrupted = téléversement interrompu

journal.window.import.ox.detail.add.zip.adding = ajout des photos de ce { $slot1 }…

journal.window.import.ox.detail.add.zip.button = ajouter un autre { $slot1 }

journal.window.import.ox.detail.add.zip.done = tu as ajouté un { $slot1 } de photos à cette importation.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } peut répartir un export dans plusieurs { $slot1 }. ajoute ici ceux qui ne contiennent que des photos et des vidéos avant de lancer l’importation.

journal.window.import.ox.detail.back.to.imports = retour aux importations

journal.window.import.ox.detail.checking = vérification du contenu de { $name }…

journal.window.import.ox.detail.context.hint = une courte note sur ce contenu pour le retrouver plus facilement

journal.window.import.ox.detail.context.label = contexte (facultatif)

journal.window.import.ox.detail.discard.body = cela retire de ton journal le fichier en attente. rien n’a encore été importé.

journal.window.import.ox.detail.discard.button = abandonner la copie en attente

journal.window.import.ox.detail.discard.cancel = annuler

journal.window.import.ox.detail.discard.confirm = abandonner

journal.window.import.ox.detail.discard.title = abandonner cette copie en attente ?

journal.window.import.ox.detail.expired.badge = expiré

journal.window.import.ox.detail.expired.body = cette copie en attente a été retirée après une heure sans démarrage.

journal.window.import.ox.detail.expired.recovery = si tu l’as ajoutée depuis une app solstone, ouvre l’importation dans l’app pour la renvoyer ou reviens aux importations pour choisir à nouveau le fichier.

journal.window.import.ox.detail.expiry.note = si tu quittes sans lancer l’importation, ton journal retire la copie en attente au bout d’une heure.

journal.window.import.ox.detail.facet.label = dans quelle facette les classer ?

journal.window.import.ox.detail.found.heading = ce que ton journal a trouvé

journal.window.import.ox.detail.keep.originals.hint = ce paramètre vaut pour cette importation et les prochaines de ce type. s’il est désactivé, les copies téléversées sont retirées de ton journal après lecture. les importations précédentes restent telles quelles.

journal.window.import.ox.detail.no.facet = aucune facette

journal.window.import.ox.detail.nothing.new = rien de nouveau à importer depuis ce fichier.

journal.window.import.ox.detail.space.available = environ { $need } nécessaires · { $free } libres là où se trouve ton journal

journal.window.import.ox.detail.space.insufficient = pas assez d’espace libre là où se trouve ton journal pour y faire entrer ceci. libère de la place à cet endroit et réessaie.

journal.window.import.ox.detail.try.preview.again = relancer l’aperçu

journal.window.import.ox.discard.already.started = l’importation a déjà démarré ou a été traitée

journal.window.import.ox.discard.import.active = importation en cours

journal.window.import.ox.discard.import.locked = importation verrouillée

journal.window.import.ox.discard.journal.busy = journal occupé

journal.window.import.ox.discard.metadata.unverified = impossible de vérifier les métadonnées de l’importation

journal.window.import.ox.discard.not.waiting = l’importation n’est plus en attente de démarrage

journal.window.import.ox.history.review.link = vérifier et confirmer

journal.window.import.ox.status.ready.to.review = à examiner

journal.window.import.ox.tray.attention.badge = attention requise

journal.window.import.ox.tray.attention.remove = ouvre l’importation dans l’app solstone pour retirer l’élément.

journal.window.import.ox.tray.attention.retryable = ouvre l’importation dans l’app solstone pour réessayer ou la retirer.

journal.window.import.ox.tray.completed.summary = terminé · { $summary }

journal.window.import.ox.tray.heading = depuis cet appareil

journal.window.import.ox.tray.in.journal = dans ton journal

journal.window.import.ox.tray.in.journal.stage = dans ton journal · { $stage }

journal.window.import.ox.tray.review.action = vérifier et confirmer

journal.window.import.ox.tray.review.detail = enregistré dans ton journal. consulte l’aperçu et confirme pour commencer.

journal.window.import.ox.tray.review.heading = en attente de ta vérification

journal.window.import.ox.tray.sending.device = envoi depuis ton { $device }…

journal.window.import.ox.tray.sending.generic = envoi vers ton journal en cours…

journal.window.import.ox.tray.view.import = voir l’importation

journal.window.import.ox.tray.waiting = en attente dans l’app solstone

journal.window.import.preview.apple.daily.totals = { $quantity ->
    [one] { $count } total quotidien
    [many] { $count } de totaux quotidiens
    *[other] { $count } totaux quotidiens
    }

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
    [one] total quotidien
    [many] de totaux quotidiens
    *[other] totaux quotidiens
    }

journal.window.import.preview.apple.left.out = { $quantity ->
    [one] { $count } autre type laissé de côté, indiqué dans le résumé
    [many] { $count } d’autres types laissés de côté, indiqués dans le résumé
    *[other] { $count } autres types laissés de côté, indiqués dans le résumé
    }

journal.window.import.preview.apple.logged = { $quantity ->
    [one] { $count } entrée consignée
    [many] { $count } d’entrées consignées
    *[other] { $count } entrées consignées
    }

journal.window.import.preview.apple.logged.label = { $quantity ->
    [one] entrée consignée
    [many] d’entrées consignées
    *[other] entrées consignées
    }

journal.window.import.preview.apple.mindful = { $quantity ->
    [one] { $count } séance de pleine conscience
    [many] { $count } de séances de pleine conscience
    *[other] { $count } séances de pleine conscience
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
    [one] séance de pleine conscience
    [many] de séances de pleine conscience
    *[other] séances de pleine conscience
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
    [one] répondre oui peut déplacer jusqu’à { $count } élément déjà listé dans la vue des activités vers la facette de cette importation
    [many] répondre oui peut déplacer jusqu’à { $count } d’éléments déjà listés dans la vue des activités vers la facette de cette importation
   *[other] répondre oui peut déplacer jusqu’à { $count } éléments déjà listés dans la vue des activités vers la facette de cette importation
}

journal.window.import.preview.apple.nights = { $quantity ->
    [one] { $count } nuit reconstituée à partir des phases de sommeil
    [many] { $count } de nuits reconstituées à partir des phases de sommeil
    *[other] { $count } nuits reconstituées à partir des phases de sommeil
    }

journal.window.import.preview.apple.nights.label = { $quantity ->
    [one] nuit reconstituée à partir des phases de sommeil
    [many] de nuits reconstituées à partir des phases de sommeil
    *[other] nuits reconstituées à partir des phases de sommeil
    }

journal.window.import.preview.apple.readings = { $quantity ->
    [one] { $count } mesure
    [many] { $count } de mesures
    *[other] { $count } mesures
    }

journal.window.import.preview.apple.readings.label = { $quantity ->
    [one] mesure
    [many] de mesures
    *[other] mesures
    }

journal.window.import.preview.apple.workouts = { $quantity ->
    [one] { $count } entraînement
    [many] { $count } d’entraînements
    *[other] { $count } entraînements
    }

journal.window.import.preview.apple.workouts.label = { $quantity ->
    [one] entraînement
    [many] d’entraînements
    *[other] entraînements
    }

journal.window.import.preview.archive.days = { $quantity ->
    [one] { $count } jour
    [many] { $count } de jours
    *[other] { $count } jours
    }

journal.window.import.preview.archive.left.out = { $quantity ->
    [one] { $count } laissé de côté
    [many] { $count } laissés de côté
    *[other] { $count } laissés de côté
    }

journal.window.import.preview.archive.recording.bytes = { $quantity ->
    [one] { $count } octet d’enregistrement
    [many] { $count } d’octets d’enregistrement
    *[other] { $count } octets d’enregistrement
    }

journal.window.import.preview.archive.saved = { $quantity ->
    [one] { $count } partie audio déjà enregistrée
    [many] { $count } de parties audio déjà enregistrées
    *[other] { $count } parties audio déjà enregistrées
    }

journal.window.import.preview.archive.source.files = { $quantity ->
    [one] { $count } fichier source
    [many] { $count } de fichiers sources
    *[other] { $count } fichiers sources
    }

journal.window.import.preview.date.range = du { $first_date } au { $last_date }

journal.window.import.preview.skipped = { $quantity ->
    [one] { $count } ignoré
    [many] { $count } ignorés
    *[other] { $count } ignorés
    }

journal.window.import.preview.storage.available = il faut environ { $needed } d’espace libre, et il y a { $free } de libre

journal.window.import.preview.workouts.move.listed = { $quantity ->
    [one] { $count } entraînement déjà listé dans la vue des activités passerait de { $sources } à la facette de cette importation
    [many] { $count } d’entraînements déjà listés dans la vue des activités passeraient de { $sources } à la facette de cette importation
   *[other] { $count } entraînements déjà listés dans la vue des activités passeraient de { $sources } à la facette de cette importation
}

journal.window.import.progress.archive.left.out = { $quantity ->
    [one] { $count } laissé de côté
    [many] { $count } laissés de côté
    *[other] { $count } laissés de côté
    }

journal.window.import.progress.archive.processed = { $quantity ->
    [one] { $count } traité
    [many] { $count } traités
    *[other] { $count } traités
    }

journal.window.import.progress.archive.processing = { $quantity ->
    [one] { $count } en attente de traitement
    [many] { $count } en attente de traitement
    *[other] { $count } en attente de traitement
    }

journal.window.import.progress.archive.remaining = { $quantity ->
    [one] { $count } encore à enregistrer
    [many] { $count } encore à enregistrer
    *[other] { $count } encore à enregistrer
    }

journal.window.import.progress.archive.saved = { $quantity ->
    [one] { $count } partie audio enregistrée
    [many] { $count } de parties audio enregistrées
    *[other] { $count } parties audio enregistrées
    }

journal.window.import.progress.body.days = jour { $days_done } sur { $days_total }

journal.window.import.progress.completed.pages = { $quantity ->
    [one] extraction partielle ({ $count } page indisponible)
    [many] extraction partielle ({ $count } de pages indisponibles)
    *[other] extraction partielle ({ $count } pages indisponibles)
    }

journal.window.import.progress.completed.time = durée : { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
    [one] { $count } entité
    [many] { $count } d’entités
    *[other] { $count } entités
    }

journal.window.import.progress.count.entities.found = { $quantity ->
    [one] { $count } entité trouvée
    [many] { $count } d’entités trouvées
    *[other] { $count } entités trouvées
    }

journal.window.import.progress.count.entries = { $quantity ->
    [one] { $count } entrée
    [many] { $count } d’entrées
    *[other] { $count } entrées
    }

journal.window.import.progress.date.end = au { $last_date }

journal.window.import.progress.date.start = du { $first_date }

journal.window.import.progress.items.ratio = { $total_quantity ->
    [one] { $processed }/{ $total } élément
    [many] { $processed }/{ $total } d’éléments
    *[other] { $processed }/{ $total } éléments
    }

journal.window.import.progress.reading.source = lecture de { $source }…

journal.window.import.progress.repeat.document = importer un autre document

journal.window.import.progress.repeat.image = importer une autre image

journal.window.import.progress.stage.saving = Enregistrement en cours…

journal.window.import.progress.thinking.held = { $quantity ->
    [one] { $count } suspendu · { $health_link_start }vérifier sur la page d’état{ $health_link_end }
    [many] { $count } suspendus · { $health_link_start }vérifier sur la page d’état{ $health_link_end }
   *[other] { $count } suspendus · { $health_link_start }vérifier sur la page d’état{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
    [one] { $count } suspendu · { $health_link_start }vérifier sur la page d’état{ $health_link_end }
    [many] { $count } suspendus · { $health_link_start }vérifier sur la page d’état{ $health_link_end }
    *[other] { $count } suspendus · { $health_link_start }vérifier sur la page d’état{ $health_link_end }
    }

journal.window.import.progress.thinking.ready = { $total_quantity ->
    [one] prêt à être retrouvé : { $ready } sur { $total } segment
    [many] prêts à être retrouvés : { $ready } sur { $total } de segments
    *[other] prêts à être retrouvés : { $ready } sur { $total } segments
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
    [one] { $count } n’a pas pu être vérifié
    [many] { $count } n’ont pas pu être vérifiés
    *[other] { $count } n’ont pas pu être vérifiés
    }

journal.window.import.progress.thinking.waiting = { $quantity ->
    [one] { $count } en attente
    [many] { $count } en attente
    *[other] { $count } en attente
    }

journal.window.import.progress.time.elapsed = { $elapsed_time } écoulé

journal.window.import.progress.time.hours.minutes = { $hours } h { $minutes } min

journal.window.import.progress.time.minutes.seconds = { $minutes } min { $seconds } s

journal.window.import.progress.time.seconds = { $seconds } s

journal.window.import.progress.time.stage.total = { $stage_time } ({ $total_time } au total)

journal.window.import.removal.date.imported = importé { $day }

journal.window.import.removal.items.body.day = données du corps ({ $day })

journal.window.import.removal.items.body.span = données du corps ({ $first_day } – { $last_day })

journal.window.import.removal.items.originals = { $quantity ->
    [one] { $original_count } fichier d’origine conservé
    [many] { $original_count } de fichiers d’origine conservés
    *[other] { $original_count } fichiers d’origine conservés
    }

journal.window.import.removal.items.segment.day = { $quantity ->
    [one] { $segment_count } segment ({ $day })
    [many] { $segment_count } de segments ({ $day })
    *[other] { $segment_count } segments ({ $day })
    }

journal.window.import.removal.items.segment.span = { $quantity ->
    [one] { $segment_count } segment ({ $first_day } – { $last_day })
    [many] { $segment_count } de segments ({ $first_day } – { $last_day })
    *[other] { $segment_count } segments ({ $first_day } – { $last_day })
    }

journal.window.import.removal.items.workout.day = { $quantity ->
    [one] { $workout_count } entraînement ({ $day })
    [many] { $workout_count } d’entraînements ({ $day })
    *[other] { $workout_count } entraînements ({ $day })
    }

journal.window.import.removal.items.workout.span = { $quantity ->
    [one] { $workout_count } entraînement ({ $first_day } – { $last_day })
    [many] { $workout_count } d’entraînements ({ $first_day } – { $last_day })
    *[other] { $workout_count } entraînements ({ $first_day } – { $last_day })
    }

journal.window.import.removal.receipt.erased.import = importation effacée de ton journal

journal.window.import.removal.receipt.erased.imports = { $quantity ->
    [one] { $import_count } importation effacée de ton journal
    [many] { $import_count } d’importations effacées de ton journal
    *[other] { $import_count } importations effacées de ton journal
    }

journal.window.import.removal.receipt.gone.more = { $quantity ->
    [one] { $no_longer_listed } autre n’est plus dans la liste.
    [many] { $no_longer_listed } d’autres ne sont plus dans la liste.
    *[other] { $no_longer_listed } autres ne sont plus dans la liste.
    }

journal.window.import.removal.receipt.import.erase.failed = impossible d’effacer cette importation

journal.window.import.removal.receipt.import.recover.failed = impossible de récupérer cette importation

journal.window.import.removal.receipt.marked = { $quantity ->
    [one] { $marked_count } importation n’a pas pu être déplacée et est signalée ci-dessous.
    [many] { $marked_count } d’importations n’ont pas pu être déplacées et sont signalées ci-dessous.
    *[other] { $marked_count } importations n’ont pas pu être déplacées et sont signalées ci-dessous.
    }

journal.window.import.removal.receipt.moved.imports = { $quantity ->
    [one] { $import_count } importation placée dans la corbeille
    [many] { $import_count } d’importations placées dans la corbeille
    *[other] { $import_count } importations placées dans la corbeille
    }

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
    [one] cherche-la ci-dessous ou dans la corbeille.
    [many] cherche-les ci-dessous ou dans la corbeille.
    *[other] cherche-les ci-dessous ou dans la corbeille.
    }

journal.window.import.removal.receipt.none.gone = { $quantity ->
    [one] elle n’est plus dans cette liste.
    [many] elles ne sont plus dans cette liste.
    *[other] elles ne sont plus dans cette liste.
    }

journal.window.import.removal.receipt.none.still = { $quantity ->
    [one] { $still_listed } importation reste dans ton journal, signalée ci-dessous.
    [many] { $still_listed } d’importations restent dans ton journal, signalées ci-dessous.
    *[other] { $still_listed } importations restent dans ton journal, signalées ci-dessous.
    }

journal.window.import.removal.receipt.others.gone = { $quantity ->
    [one] l’autre n’est plus dans cette liste.
    [many] les autres ne sont plus dans cette liste.
    *[other] les autres ne sont plus dans cette liste.
    }

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
    [one] l’autre importation n’a pas été effacée. cherche-la ci-dessous ou dans la corbeille.
    [many] les autres importations n’ont pas été effacées. cherche-les ci-dessous ou dans la corbeille.
    *[other] les autres importations n’ont pas été effacées. cherche-les ci-dessous ou dans la corbeille.
    }

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
    [one] l’autre importation reste dans la corbeille. tu peux réessayer depuis la corbeille.
    [many] les autres importations restent dans la corbeille. tu peux réessayer depuis la corbeille.
    *[other] les autres importations restent dans la corbeille. tu peux réessayer depuis la corbeille.
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
    [one] { $completed_quantity ->
        [one] effacement : { $completed_count } sur { $import_count }
        [many] effacement : { $completed_count } sur { $import_count }
        *[other] effacement : { $completed_count } sur { $import_count }
        }
    [many] { $completed_quantity ->
        [one] effacement : { $completed_count } sur { $import_count }
        [many] effacement : { $completed_count } sur { $import_count }
        *[other] effacement : { $completed_count } sur { $import_count }
        }
    *[other] { $completed_quantity ->
        [one] effacement : { $completed_count } sur { $import_count }
        [many] effacement : { $completed_count } sur { $import_count }
        *[other] effacement : { $completed_count } sur { $import_count }
        }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
    [one] { $completed_quantity ->
        [one] mise à la corbeille : { $completed_count } sur { $import_count }
        [many] mise à la corbeille : { $completed_count } sur { $import_count }
        *[other] mise à la corbeille : { $completed_count } sur { $import_count }
        }
    [many] { $completed_quantity ->
        [one] mise à la corbeille : { $completed_count } sur { $import_count }
        [many] mise à la corbeille : { $completed_count } sur { $import_count }
        *[other] mise à la corbeille : { $completed_count } sur { $import_count }
        }
    *[other] { $completed_quantity ->
        [one] mise à la corbeille : { $completed_count } sur { $import_count }
        [many] mise à la corbeille : { $completed_count } sur { $import_count }
        *[other] mise à la corbeille : { $completed_count } sur { $import_count }
        }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
    [one] { $completed_quantity ->
        [one] récupération : { $completed_count } sur { $import_count }
        [many] récupération : { $completed_count } sur { $import_count }
        *[other] récupération : { $completed_count } sur { $import_count }
        }
    [many] { $completed_quantity ->
        [one] récupération : { $completed_count } sur { $import_count }
        [many] récupération : { $completed_count } sur { $import_count }
        *[other] récupération : { $completed_count } sur { $import_count }
        }
    *[other] { $completed_quantity ->
        [one] récupération : { $completed_count } sur { $import_count }
        [many] récupération : { $completed_count } sur { $import_count }
        *[other] récupération : { $completed_count } sur { $import_count }
        }
    }

journal.window.import.removal.receipt.recovered.import = importation récupérée

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
    [one] { $import_count } importation récupérée
    [many] { $import_count } d’importations récupérées
    *[other] { $import_count } importations récupérées
    }

journal.window.import.removal.receipt.still = { $quantity ->
    [one] { $still_listed } importation n’a pas pu être déplacée. elle reste dans ton journal et est signalée ci-dessous.
    [many] { $still_listed } d’importations n’ont pas pu être déplacées. elles restent dans ton journal et sont signalées ci-dessous.
    *[other] { $still_listed } importations n’ont pas pu être déplacées. elles restent dans ton journal et sont signalées ci-dessous.
    }

journal.window.import.removal.shared.erase = { $quantity ->
    [one] sur { $shared_days } jour, certains éléments ne sont pas effacés, car une importation précédente les a ajoutés à ton journal en premier. ils restent associés à cette importation.
    [many] sur { $shared_days } de jours, certains éléments ne sont pas effacés, car une importation précédente les a ajoutés à ton journal en premier. ils restent associés à cette importation.
    *[other] sur { $shared_days } jours, certains éléments ne sont pas effacés, car une importation précédente les a ajoutés à ton journal en premier. ils restent associés à cette importation.
    }

journal.window.import.removal.shared.move = { $quantity ->
    [one] sur { $shared_days } jour, certains éléments restent, car une importation précédente les a ajoutés à ton journal en premier. ils restent associés à cette importation.
    [many] sur { $shared_days } de jours, certains éléments restent, car une importation précédente les a ajoutés à ton journal en premier. ils restent associés à cette importation.
    *[other] sur { $shared_days } jours, certains éléments restent, car une importation précédente les a ajoutés à ton journal en premier. ils restent associés à cette importation.
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
    [one] { $waiting_segments } segment de ces importations, qui attend de son côté dans la corbeille, est effacé avec elles.
    [many] { $waiting_segments } de segments de ces importations, qui attendent chacun de son côté dans la corbeille, sont effacés avec elles.
    *[other] { $waiting_segments } segments de ces importations, qui attendent chacun de son côté dans la corbeille, sont effacés avec elles.
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
    [one] { $waiting_segments } segment de cette importation, qui attend de son côté dans la corbeille, est effacé avec elle.
    [many] { $waiting_segments } de segments de cette importation, qui attendent chacun de son côté dans la corbeille, sont effacés avec elle.
    *[other] { $waiting_segments } segments de cette importation, qui attendent chacun de son côté dans la corbeille, sont effacés avec elle.
    }

journal.window.import.response.apple.insufficient.space = il faut environ{ $slot1 }{ $need }{ $slot2 }de libre, et ce disque a{ $slot3 }{ $free }{ $slot4 }de libre, selon le système. libère environ{ $slot5 }{ $difference }, puis lance l’importation.

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    [one] { $count } photo HEIC a été laissée de côté. importe le dossier via l’app solstone sur ton iphone, ipad ou mac pour inclure les photos HEIC.
    [many] { $count } de photos HEIC ont été laissées de côté. importe le dossier via l’app solstone sur ton iphone, ipad ou mac pour inclure les photos HEIC.
   *[other] { $count } photos HEIC ont été laissées de côté. importe le dossier via l’app solstone sur ton iphone, ipad ou mac pour inclure les photos HEIC.
}

journal.window.import.response.error.a.required.field.is.missing = il manque un champ obligatoire.

journal.window.import.response.error.add.already.there = les photos de ce { $slot1 } sont déjà ajoutées.

journal.window.import.response.error.add.encrypted.chats = ce { $slot1 } est le téléchargement séparé de tes discussions chiffrées, qui ne peuvent pas encore être importées.

journal.window.import.response.error.add.holds.records = ce { $slot1 } contient des publications, des discussions ou d’autres activités et doit donc être importé à part. les photos qu’il contient et qui correspondent à cette importation ne peuvent pas être ajoutées.

journal.window.import.response.error.add.no.space = il n’y a pas assez d’espace libre sur l’ordinateur où tourne ton journal pour ajouter ce { $slot1 }. libère de l’espace, puis ajoute-le à nouveau.

journal.window.import.response.error.add.none.wanted = aucune photo de ce { $slot1 } ne correspond aux publications et aux discussions que tu as choisi d’importer.

journal.window.import.response.error.add.not.waiting = ce { $slot1 } n’a pas été ajouté, car cette importation a été lancée, abandonnée ou modifiée ailleurs. retourne à tes importations pour voir où elles en sont.

journal.window.import.response.error.add.several.folders = ce { $slot1 } contient plusieurs téléchargements, donc rien n’a été ajouté. ajoute chaque { $slot1 } tel que { $slot2 } te l’a donné.

journal.window.import.response.error.add.too.large = avec ce { $slot1 }, cette importation serait trop volumineuse. choisis ici une période plus courte et ajoute ce { $slot1 } à nouveau, ou lance l’importation avec ce qui est déjà là.

journal.window.import.response.error.add.unreadable = impossible de lire ce { $slot1 } ou les photos nécessaires qu’il contient. télécharge-le à nouveau, puis ajoute-le ici.

journal.window.import.response.error.could.not.read.progress = impossible de lire la progression de l’importation

journal.window.import.response.error.one.of.those.values.couldn.t = impossible d’utiliser l’une de ces valeurs.

journal.window.import.response.error.something.changed.so.choose.the.source = quelque chose a changé. choisis à nouveau la source.

journal.window.import.response.error.that.action.isn.t.available.in = cette action n’est pas disponible dans l’état actuel.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = impossible d’afficher l’aperçu de cette archive.

journal.window.import.response.error.that.delete.couldn.t.be.read = impossible de lire la demande de suppression. rien n’a été supprimé.

journal.window.import.response.error.that.file.is.too.large.to = ce fichier est trop volumineux pour être importé.

journal.window.import.response.error.that.file.isn.t.available = ce fichier n’est pas disponible.

journal.window.import.response.error.that.import.couldn.t.be.moved = impossible de déplacer cette importation. rien n’a été supprimé.

journal.window.import.response.error.that.import.couldn.t.be.started = cette importation n’a pas pu démarrer, car elle existe déjà.

journal.window.import.response.error.that.import.isn.t.in.your = cette importation ne figure pas dans ton journal.

journal.window.import.response.error.that.import.metadata.couldn.t.be = impossible de mettre à jour les métadonnées de cette importation.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = impossible de lire les métadonnées de cette importation.

journal.window.import.response.error.that.imported.content.couldn.t.be = impossible de lire le contenu importé.

journal.window.import.response.error.the.import.could.not.be.prepared = impossible de préparer l’importation.

journal.window.import.response.error.there.are.no.files.to.bring = aucun fichier à importer.

journal.window.import.response.error.there.is.nothing.new.in.this = cette source n’a rien de nouveau à importer.

journal.window.import.response.error.there.s.nothing.to.browse.for = cette importation n’a aucun contenu à parcourir.

journal.window.import.response.error.this.export.is.over.gb.in = cet export dépasse 2 { $slot1 }. relance l’export dans { $slot2 } en plus petites parties.

journal.window.import.response.error.this.import.can.t.be.deleted = cette importation ne peut pas être supprimée ici.

journal.window.import.response.error.this.import.has.already.started = cette importation a déjà démarré.

journal.window.import.response.error.this.import.or.its.source.wasn = importation ou source introuvable. choisis à nouveau la source.

journal.window.import.response.error.this.import.s.source.or.date = la source ou la date de cette importation est non valide.

journal.window.import.response.error.this.journal.couldn.t.be.exported = impossible d’exporter ce journal.

journal.window.import.response.error.this.looks.like.a.strava.download = cela ressemble à un téléchargement { $slot1 }. ton journal ne l’a pas gardé. utilise la carte { $slot2 } pour lire uniquement tes entraînements.

journal.window.import.response.error.your.journal.can.t.open.heic = ton journal n’ouvre pas directement les photos { $slot1 } ou { $slot2 }. ajoute-la via l’app solstone sur ton téléphone ou ton ordinateur, ou convertis-la d’abord en { $slot3 }.

journal.window.import.response.error.your.journal.couldn.t.finish.that = ton journal n’a pas pu terminer la suppression. recharge la page pour vérifier.

journal.window.import.response.error.your.journal.couldn.t.move.that = ton journal n’a pas pu mettre cet élément à la corbeille. rien n’a été supprimé.

journal.window.import.response.error.your.journal.s.background.service.isn = le service en arrière-plan de ton journal est à l’arrêt. démarre-le, puis réessaie.

journal.window.import.response.evernote.count.attachment = { $quantity ->
    [one] { $count } pièce jointe
    [many] { $count } de pièces jointes
    *[other] { $count } pièces jointes
    }

journal.window.import.response.evernote.count.note = { $quantity ->
    [one] { $count } note
    [many] { $count } de notes
    *[other] { $count } notes
    }

journal.window.import.response.evernote.empty = cet export ne contient aucune note.

journal.window.import.response.evernote.ended.empty = cet export s’est arrêté trop tôt. 0 note importée.

journal.window.import.response.evernote.finish.already.in.journal = ces notes sont déjà dans ton journal.

journal.window.import.response.evernote.finish.attachments = { $quantity ->
    [one] { $count } pièce jointe a été importée avec elles.
    [many] { $count } de pièces jointes ont été importées avec elles.
    *[other] { $count } pièces jointes ont été importées avec elles.
    }

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
    [one] { $count } pièce jointe a été importée avec elle.
    [many] { $count } de pièces jointes ont été importées avec elle.
    *[other] { $count } pièces jointes ont été importées avec elle.
    }

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
    [one] { $count } note importée.
    [many] { $count } de notes importées.
    *[other] { $count } notes importées.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
    [one] modifications importées pour { $count } note déjà présente.
    [many] modifications importées pour { $count } de notes déjà présentes.
    *[other] modifications importées pour { $count } notes déjà présentes.
    }

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
    [one] { $count } note datée après aujourd’hui a été laissée de côté.
    [many] { $count } de notes datées après aujourd’hui ont été laissées de côté.
    *[other] { $count } notes datées après aujourd’hui ont été laissées de côté.
    }

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
    [one] cet export s’est arrêté trop tôt. { $count } note importée.
    [many] cet export s’est arrêté trop tôt. { $count } de notes importées.
    *[other] cet export s’est arrêté trop tôt. { $count } notes importées.
    }

journal.window.import.response.evernote.finish.no.date = { $quantity ->
    [one] { $count } note sans date a été laissée de côté.
    [many] { $count } de notes sans date ont été laissées de côté.
    *[other] { $count } notes sans date ont été laissées de côté.
    }

journal.window.import.response.evernote.notebook = les notes qui portent ce nom restent ensemble.

journal.window.import.response.evernote.preview.dated = { $notes }, de { $first } à { $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
    [one] { $count } note contient une partie chiffrée qui sera laissée de côté.
    [many] { $count } de notes contiennent une partie chiffrée qui sera laissée de côté.
    *[other] { $count } notes contiennent une partie chiffrée qui sera laissée de côté.
    }

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = ce fichier n’est pas un export { $slot1 }.

journal.window.import.response.originals.read = impossible de charger ce choix.

journal.window.import.response.originals.unknown.source = source d’importation inconnue

journal.window.import.response.originals.write = impossible d’enregistrer ce choix. réessaie.

journal.window.import.response.preview.apple.go.ahead = enregistrer un export { $slot1 } nécessite ton accord. rien n’en a été importé.{ $slot2 }{ $where } : { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = éléments { $slot1 }

journal.window.import.response.preview.archive.other.files = autres fichiers de l’archive

journal.window.import.response.preview.embedded.body = seul un journal sur un ordinateur importe les exports { $slot1 } et les données { $slot2 }. rien n’a été importé.

journal.window.import.response.preview.force.day = attention : ce fichier date du{ $slot1 }{ $fileday } et une importation précédente a utilisé le{ $slot2 }{ $previous }. cette importation avec { $slot3 } utilisera le{ $slot4 }{ $planned }. les segments existants ne seront pas déplacés.{ $slot5 }

journal.window.import.response.removal.set.failed = ton journal n’a pas pu placer l’importation dans la corbeille.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = cette importation ne peut pas être supprimée ici.

journal.window.import.response.removal.set.unreadable = une partie de cette importation était illisible. rien n’en a été supprimé

journal.window.import.scope.audio.video = audio ou vidéo

journal.window.import.scope.blog.export = export de blog

journal.window.import.scope.calendar.file = fichier calendrier

journal.window.import.scope.desktop.export.zip = export ZIP · idéal sur ordinateur

journal.window.import.scope.document.file = document

journal.window.import.scope.export.csv = export CSV

journal.window.import.scope.export.zip = export ZIP

journal.window.import.scope.export.zip.csv = export ZIP ou CSV

journal.window.import.scope.export.zip.json = export ZIP ou JSON

journal.window.import.scope.image.file = image

journal.window.import.scope.local.folder = dossier local

journal.window.import.scope.notebook.file = fichier bloc-notes

journal.window.import.scope.paste.text = texte collé

journal.window.import.section.heading.confirm.import.details = confirmer les détails de l’importation

journal.window.import.section.heading.import.history = historique des importations

journal.window.import.section.heading.quick.import = importation rapide

journal.window.import.section.heading.sync.sources = sources de synchronisation

journal.window.import.selection.additional = { $quantity ->
    [one] et { $additional_count } de plus
    [many] et { $additional_count } de plus
    *[other] et { $additional_count } de plus
    }

journal.window.import.selection.count = { $quantity ->
    [one] { $selected_count } sélectionnée
    [many] { $selected_count } sélectionnées
    *[other] { $selected_count } sélectionnées
    }

journal.window.import.selection.file.name = sélectionner { $file_name }

journal.window.import.source.apple.health.description = importe tes entraînements, ton sommeil et tes mesures depuis un export { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = téléverse export.zip depuis l’app Santé sur ton iphone

journal.window.import.source.apple.journal.description = importe tes entrées, photos et enregistrements vocaux depuis un export { $slot1 }

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = téléverse { $slot1 } depuis ton iphone, ipad ou mac

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = importe des enregistrements { $slot1 } avec leurs heures d’origine

journal.window.import.source.audio.archive.name = archive audio

journal.window.import.source.audio.archive.upload.prompt = colle le chemin complet de ton dossier d’enregistrements

journal.window.import.source.blog.description = importe dans ton journal les billets et commentaires d’un ancien blog

journal.window.import.source.blog.name = anciens blogs

journal.window.import.source.blog.upload.prompt = choisis ton export de blog

journal.window.import.source.chatgpt.description = importe ton historique de conversations depuis { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = téléverse ton fichier d’export { $slot1 } au format { $slot2 }

journal.window.import.source.claude.description = importe ton historique de conversations depuis { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = téléverse ton fichier d’export { $slot1 } au format { $slot2 }

journal.window.import.source.day.one.description = entrées et pièces jointes d’un journal { $slot1 }

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = choisis le { $slot3 } d’un export { $slot1 } { $slot2 }

journal.window.import.source.daylio.choose = choisis ton fichier { $slot1 } { $slot2 }

journal.window.import.source.daylio.description = importe les humeurs, activités et notes de { $slot1 }

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = importe un document { $slot1 }

journal.window.import.source.document.name = document

journal.window.import.source.document.upload.prompt = téléverse un fichier { $slot1 }

journal.window.import.source.evernote.description = importe des notes depuis un export { $slot1 }

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = téléverse un export { $slot1 }

journal.window.import.source.facebook.description = publications, commentaires, évènements et discussions d’un export { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = choisis le { $slot2 } de ton export { $slot1 }

journal.window.import.source.gemini.description = importe ton historique d’activité depuis Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = téléverse ton fichier { $slot1 } au format { $slot2 }

journal.window.import.source.ics.description = importe les évènements depuis { $slot1 }, { $slot2 } ou { $slot3 }

journal.window.import.source.ics.name = calendrier

journal.window.import.source.ics.upload.prompt = téléverse ton fichier { $slot1 } ou ton export { $slot2 }

journal.window.import.source.image.description = ajoute une photo ou une capture d’écran et laisse un modèle décrire son contenu

journal.window.import.source.image.name = image

journal.window.import.source.image.upload.prompt = téléverse une image ({ $slot1 }, { $slot2 }, { $slot3 } ou { $slot4 })

journal.window.import.source.journal.archive.description = importe un export complet d’un autre journal

journal.window.import.source.journal.archive.name = journal

journal.window.import.source.journal.archive.upload.prompt = téléverse ton fichier d’export du journal au format { $slot1 }

journal.window.import.source.linkedin.description = publications, commentaires, relations, évènements et messages d’un export { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = choisis le { $slot1 } de ton export { $slot2 }

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = notes et images d’un export { $slot1 }

journal.window.import.source.mem.upload.prompt = choisis le { $slot1 } de ton export { $slot2 }

journal.window.import.source.quick.description = colle du texte ou dépose un fichier quelconque pour une importation rapide

journal.window.import.source.quick.name = importation rapide

journal.window.import.source.quick.upload.prompt = colle du texte ou dépose un fichier

journal.window.import.source.recording.description = importe l’audio de réunions ou de conversations

journal.window.import.source.recording.name = audio de réunion

journal.window.import.source.recording.upload.prompt = téléverse un fichier audio, vidéo ou image

journal.window.import.source.strava.description = importe tes entraînements depuis un téléchargement { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = téléverse ton fichier { $slot1 } { $slot2 } ou seulement le fichier { $slot3 } qu’il contient

journal.window.import.stage.names.audio.segmenting.splitting.audio = découpage de l’audio en cours…

journal.window.import.stage.names.cleanup.finishing.up = finalisation en cours…

journal.window.import.stage.names.detection.detecting.content.type = détection du type de contenu en cours…

journal.window.import.stage.names.entities.merging.entities = fusion des entités en cours…

journal.window.import.stage.names.execution.reading.the.import = lecture de l’importation en cours…

journal.window.import.stage.names.facets.merging.facets = fusion des facettes en cours…

journal.window.import.stage.names.importing.reading.the.import = lecture de l’importation en cours…

journal.window.import.stage.names.imports.copying.prior.imports = copie des importations précédentes en cours…

journal.window.import.stage.names.indexing.building.search.index = création de l’index de recherche en cours…

journal.window.import.stage.names.initialization.preparing = préparation en cours…

journal.window.import.stage.names.processing.processing.entries = traitement des entrées en cours…

journal.window.import.stage.names.segmenting.preparing.segments = préparation des segments en cours…

journal.window.import.stage.names.segments.merging.segments = fusion des segments en cours…

journal.window.import.stage.names.transcribing.transcribing.audio = transcription audio en cours…

journal.window.import.stage.names.transcription.transcribing.audio = transcription audio en cours…

journal.window.import.stage.names.writing.writing.to.journal = écriture dans le journal en cours…

journal.window.import.status.completed = terminé

journal.window.import.status.conflict.already.imported = tu as déjà importé ce fichier. si tu en as supprimé une partie, récupère-la dans la corbeille, ou supprime toute l’importation et réimporte le fichier.

journal.window.import.status.conflict.already.started = cette importation a déjà démarré. vérifie sa progression dans tes importations.

journal.window.import.status.conflict.changed = cette importation a changé. actualise la page et réessaie.

journal.window.import.status.error.failed = échec de l’importation

journal.window.import.status.error.never.completed = Importation jamais terminée

journal.window.import.status.error.unavailable = état de l’importation indisponible

journal.window.import.status.error.unconfirmed = impossible de confirmer la fin de cette importation.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = échec

journal.window.import.status.pending = en attente

journal.window.import.status.running = en cours

journal.window.import.status.stage.execution = traitement du fichier

journal.window.import.status.stage.finalization = finalisation

journal.window.import.status.stage.interrupted = interrompu

journal.window.import.status.stage.publication = enregistrement dans ton journal

journal.window.import.status.stage.storage = vérification de l’état enregistré

journal.window.import.status.stage.timeout = délai dépassé

journal.window.import.status.status.unavailable = état indisponible

journal.window.import.status.stopped = arrêté

journal.window.import.status.text.any.supported.file = tout fichier pris en charge

journal.window.import.status.text.failed = échec

journal.window.import.status.text.paste.the.full.path.to.your = colle le chemin complet de ton dossier

journal.window.import.status.text.please.provide.a.file.or.paste = Fournis un fichier ou colle du texte

journal.window.import.status.text.select.a.file.to.import = choisis un fichier à importer

journal.window.import.status.text.the.date.is.required.before.starting = indique la date avant de lancer l’importation.

journal.window.import.status.text.unknown.error = erreur inconnue

journal.window.import.status.text.validation.failed = Échec de la validation

journal.window.import.status.unconfirmed = non confirmé

journal.window.import.strings.activities.activities = activités

journal.window.import.strings.artifact.paths.artifact.paths = chemins des artefacts

journal.window.import.strings.body.didnt.start.didn.t.start = pas de démarrage

journal.window.import.strings.body.failed.not.brought.in = non importé

journal.window.import.strings.body.partly.saved.partly.saved = partiellement enregistré

journal.window.import.strings.body.stopped.stopped = arrêté

journal.window.import.strings.check.status.check.status = vérifier l’état

journal.window.import.strings.checking.status.checking.status = vérification de l’état en cours…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = l’identité du propriétaire diffère entre les journaux

journal.window.import.strings.completed.at.completed.at = terminé le

journal.window.import.strings.completed.completed = terminé

journal.window.import.strings.created.files.created.files = fichiers créés

journal.window.import.strings.date.range.date.range = plage de dates

journal.window.import.strings.date.source.date.source = origine de la date

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = heure d’importation (photo sans date)

journal.window.import.strings.date.source.owner.chosen.by.you = choisie par toi

journal.window.import.strings.date.source.photo.from.photo = issue de la photo

journal.window.import.strings.decisions.decisions = décisions

journal.window.import.strings.delete.import.delete.this.import = supprimer cette importation

journal.window.import.strings.detected.time.detected.time = heure détectée

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = affichage du volet indisponible

journal.window.import.strings.entities.entities = entités

journal.window.import.strings.entries.entries = entrées

journal.window.import.strings.error.error = erreur

journal.window.import.strings.facets.facets = facettes

journal.window.import.strings.failed.at.failed.at = échec le

journal.window.import.strings.failed.failed = échec

journal.window.import.strings.failed.line.failed.while.processing = échec pendant le traitement

journal.window.import.strings.failed.stage.failed.stage = étape en échec

journal.window.import.strings.file.file = fichier

journal.window.import.strings.file.size.file.size = taille du fichier

journal.window.import.strings.files.created.files.created = fichiers créés

journal.window.import.strings.files.files = fichiers

journal.window.import.strings.has.gaps.contains.gaps = présente des lacunes

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = image enregistrée sans description visuelle

journal.window.import.strings.import.time.import.time = heure d’importation

journal.window.import.strings.imports.imports = importations

journal.window.import.strings.merge.highlights.merge.highlights = points clés de la fusion

journal.window.import.strings.merge.summary.merge.summary = résumé de la fusion

journal.window.import.strings.mime.type.mime.type = type MIME

journal.window.import.strings.not.started.not.started = pas démarré

journal.window.import.strings.nothing.to.import.nothing.to.import = rien à importer

journal.window.import.strings.original.file.original.file = fichier d’origine

journal.window.import.strings.pending.pending = en attente

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = photo sans date · classée à l’heure d’importation

journal.window.import.strings.preparing.preview.preparing.preview = préparation de l’aperçu en cours…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = impossible de préparer l’aperçu. réessaie.

journal.window.import.strings.preview.import.preview.import = voir l’aperçu de l’importation

journal.window.import.strings.processing.facts.processing.facts = détails du traitement

journal.window.import.strings.processing.processing = traitement en cours…

journal.window.import.strings.profile.link.review.profile.settings = vérifier les paramètres du profil

journal.window.import.strings.raw.payload.raw.payload = charge utile brute

journal.window.import.strings.running.running = en cours

journal.window.import.strings.saved.saved = enregistré

journal.window.import.strings.segments.segments = segments

journal.window.import.strings.setting.setting = contexte

journal.window.import.strings.source.source = source

journal.window.import.strings.staged.entities.staged.entities = entités mises de côté, non ajoutées

journal.window.import.strings.staging.staging = préparation

journal.window.import.strings.start.import.start.import = lancer l’importation

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = impossible de confirmer le démarrage de l’importation. vérifie d’abord son état.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = ce fichier est enregistré, mais son historique ne confirme pas le démarrage de l’importation.

journal.window.import.strings.start.unknown.start.status.unknown = démarrage inconnu

journal.window.import.strings.starting.starting = démarrage en cours…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = impossible de charger l’état de l’importation. vérifie à nouveau.

journal.window.import.strings.status.unavailable.import.status.unavailable = état de l’importation indisponible

journal.window.import.strings.summary.errors.summary.errors = erreurs du résumé

journal.window.import.strings.target.day.target.day = journée de destination

journal.window.import.strings.unavailable.pages.unavailable.pages = pages indisponibles

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = impossible de confirmer la fin de cette importation.

journal.window.import.strings.unconfirmed.import.unconfirmed = importation non confirmée

journal.window.import.strings.untimed.transcript = aucune heure de tour de parole trouvée dans ce fichier ; il a donc été placé en un seul segment à l’heure de début de l’importation, chaque ligne telle qu’écrite. si tes transcriptions marquent les heures d’une façon que le journal ne lit pas encore, { $ask_start }demande-nous de l’ajouter{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = détails du téléversement

journal.window.import.strings.uploaded.at.uploaded.at = téléversé le

journal.window.import.strings.view.day.view.that.day = voir cette journée

journal.window.import.switcher.lede = les fichiers et les exports que tu as choisi d’importer.

journal.window.import.switcher.review.sr = ({ $count } à examiner)

journal.window.import.transfer.action.cancel = annuler

journal.window.import.transfer.browser.note = garde cette page ouverte jusqu’à la fin. si le transfert s’arrête, choisis le même fichier dans ce navigateur pour reprendre au même point.

journal.window.import.transfer.checking = { $filename } · vérification du fichier complet

journal.window.import.transfer.detail.progress = { $filename } · { $sent } sur { $total } ({ $percent } %)

journal.window.import.transfer.discard.action = abandonner le téléversement

journal.window.import.transfer.discard.body.device = cela supprime les { $sent } déjà téléversés dans ton journal. tu devras recommencer le téléversement. rien ne change sur ton { $device }.

journal.window.import.transfer.discard.body.empty = cela arrête ce téléversement. tu devras recommencer. rien ne change sur ton appareil.

journal.window.import.transfer.discard.body.generic = cela supprime les { $sent } déjà téléversés dans ton journal. tu devras recommencer le téléversement. rien ne change sur ton appareil.

journal.window.import.transfer.discard.keep.paused = garder le téléversement en pause

journal.window.import.transfer.discard.keep.uploading = continuer le téléversement

journal.window.import.transfer.discard.title = abandonner ce téléversement ?

journal.window.import.transfer.error.expired = cette importation inachevée n’est plus ouverte. réessaie pour recommencer.

journal.window.import.transfer.error.integrity = le fichier n’est pas arrivé intact. réessaie de l’envoyer.

journal.window.import.transfer.error.no.space = pas assez de place pour ce fichier de { $total } pour l’instant. libère de l’espace là où se trouve ton journal ou annule des importations inachevées, puis réessaie.

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } sur { $total } · reprise au même point quand ton appareil ({ $device }) reprend l’envoi

journal.window.import.transfer.paused.device.heading = en pause · depuis ton appareil ({ $device })

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } sur { $total } · reprise au même point quand l’envoi reprend

journal.window.import.transfer.paused.generic.heading = en pause · depuis un appareil associé

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } sur { $total } · choisis le même fichier dans le navigateur d’origine pour reprendre ici

journal.window.import.transfer.paused.other.browser.heading = en pause · depuis un navigateur

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } sur { $total } · les tentatives continuent tant que cette page reste ouverte

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } sur { $total } · choisis le même fichier dans ce navigateur pour reprendre ici

journal.window.import.transfer.paused.this.browser.heading = en pause · depuis ce navigateur

journal.window.import.transfer.receiving.browser = réception depuis un navigateur

journal.window.import.transfer.receiving.device = réception depuis ton appareil ({ $device })

journal.window.import.transfer.receiving.generic = réception depuis un appareil associé

journal.window.import.transfer.sending.this.browser = envoi depuis ce navigateur

journal.window.import.unit.record = élément

journal.window.import.unit.records = éléments

journal.window.import.upload.accepted.formats = formats acceptés : { $formats }

journal.window.import.upload.duplicate.running = cette importation est déjà en cours.

journal.window.import.upload.duplicate.running.named = cette importation est déjà en cours sous l’identifiant { $import_id }.

journal.window.import.upload.duplicate.saved = ce fichier a déjà été préparé.

journal.window.import.upload.duplicate.saved.named = ce fichier a déjà été préparé sous l’identifiant { $import_id }.

journal.window.import.upload.saved.named = { $name } : enregistré

journal.window.import.upload.saved.setup.unconfirmed = { $name } : enregistré, mais la configuration de l’importation n’a pas pu être confirmée. vérifie tes importations avant de le choisir à nouveau.

journal.window.import.visible.text.a.short.note.about.what.this = une courte note sur ce que c’est, pour retrouver cette importation plus facilement

journal.window.import.visible.text.checking.import = vérification de l’importation en cours…

journal.window.import.visible.text.completed = terminé

journal.window.import.visible.text.configure.and.start = options

journal.window.import.visible.text.contains.gaps = présente des lacunes

journal.window.import.visible.text.content = contenu

journal.window.import.visible.text.couldn.t.check.status.reload.to = impossible de vérifier l’état. recharge la page pour réessayer.

journal.window.import.visible.text.couldn.t.load.import.details = impossible de charger les détails de l’importation.

journal.window.import.visible.text.couldn.t.load.more.imports = impossible de charger d’autres importations.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = impossible de charger ce choix. rouvre l’importation pour réessayer.

journal.window.import.visible.text.couldn.t.save.this.choice.try = impossible d’enregistrer ce choix. réessaie.

journal.window.import.visible.text.date.range = plage de dates :

journal.window.import.visible.text.drop.a.file.here.or.choose = dépose un fichier ici ou choisis-en un

journal.window.import.visible.text.duration = durée :

journal.window.import.visible.text.entities.seeded = entités créées :

journal.window.import.visible.text.entries.written = entrées écrites :

journal.window.import.visible.text.error = erreur :

journal.window.import.visible.text.error.loading.content = erreur de chargement du contenu

journal.window.import.visible.text.error.loading.content.variant2 = Erreur de chargement du contenu

journal.window.import.visible.text.folder.saved.but.import.setup.could = dossier enregistré, mais la configuration n’a pas pu être confirmée. vérifie tes importations avant de le choisir à nouveau.

journal.window.import.visible.text.import.id = identifiant de l’importation :

journal.window.import.visible.text.leave.this.empty.to.use.recording = laisse vide pour utiliser les noms des enregistrements. le manifeste et ses enregistrements doivent être ensemble dans le dossier choisi. le manifeste peut indiquer ses propres heures.

journal.window.import.visible.text.loading = chargement en cours…

journal.window.import.visible.text.loading.content = chargement du contenu en cours…

journal.window.import.visible.text.loading.imports = chargement des importations en cours…

journal.window.import.visible.text.no.content.available = Aucun contenu disponible

journal.window.import.visible.text.no.creation.date.was.found.in = aucune date de création n’a été trouvée dans ce fichier. choisis sa date ou garde la date de téléversement.

journal.window.import.visible.text.no.items.found = aucun élément trouvé

journal.window.import.visible.text.optional = (facultatif)

journal.window.import.visible.text.original.saved.description.unavailable = fichier d’origine enregistré (description indisponible)

journal.window.import.visible.text.overview = vue d’ensemble

journal.window.import.visible.text.overview.unavailable = vue d’ensemble indisponible

journal.window.import.visible.text.paste.text.or.drop.a.file = colle du texte ou dépose un fichier. tu confirmeras la date avant l’importation.

journal.window.import.visible.text.preparing.preview = préparation de l’aperçu en cours…

journal.window.import.visible.text.preview.import = voir l’aperçu de l’importation

journal.window.import.visible.text.preview.then.merge.your.archive = afficher l’aperçu, puis fusionner ton archive

journal.window.import.visible.text.preview.your.recordings = voir l’aperçu de tes enregistrements

journal.window.import.visible.text.progress = progression

journal.window.import.visible.text.ready.to.sync.recordings.into.your = les enregistrements sont prêts à être synchronisés dans ton journal.

journal.window.import.visible.text.saving.folder.this.can.take.a = enregistrement du dossier en cours… un gros dossier peut prendre du temps.

journal.window.import.visible.text.select.this.tab.to.browse.imported = sélectionne cet onglet pour parcourir le contenu importé

journal.window.import.visible.text.stalled = sans progression

journal.window.import.visible.text.stalled.no.updates.in.minutes = sans progression : aucune mise à jour depuis 10 minutes.

journal.window.import.visible.text.start.import = lancer l’importation

journal.window.import.visible.text.starting = démarrage en cours

journal.window.import.visible.text.status.unavailable = état indisponible

journal.window.import.visible.text.still.working = toujours en cours…

journal.window.import.visible.text.the.zip.includes.your.settings.and = le ZIP inclut tes paramètres et identifiants. les logs de traitement, les index et caches reconstructibles, les verrous et les fichiers temporaires sont laissés de côté. la fusion garde les paramètres et connexions du journal qui reçoit.

journal.window.import.visible.text.this.import.could.not.be.confirmed = impossible de confirmer cette importation. vérifie tes importations avant de la choisir à nouveau.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = impossible de confirmer la fin de cette importation.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = ce { $slot1 } utilise ses propres dates. tu peux choisir une date pour le fichier.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = pour obtenir une copie de ce journal, prépare-la sur la page d’exportation.

journal.window.import.visible.text.turn.this.on.if.you.want = ce paramètre vaut pour cette importation et les prochaines de ce type. s’il est désactivé, les copies téléversées sont retirées de ton journal après lecture. les importations précédentes restent telles quelles.

journal.window.import.visible.text.unconfirmed = non confirmé

journal.window.import.visible.text.unknown.import.source = source d’importation inconnue

journal.window.import.visible.text.upload.your.file = téléverse ton fichier

journal.window.import.visible.text.uploading.your.file.keep.this.page = téléversement de ton fichier… garde cette page ouverte jusqu’à la fin.

journal.window.import.visible.text.validate = valider

journal.window.import.visible.text.validating = validation en cours

journal.window.import.waiting.heading = en attente de ta vérification

journal.window.import.waiting.review = vérifier

journal.window.import.window.explanation.could.not.preview.this.import = impossible d’afficher l’aperçu de cette importation

journal.window.import.window.explanation.failed.to.save.import = Impossible d’enregistrer l’importation

journal.window.import.window.explanation.failed.to.save.import.settings = Impossible d’enregistrer les paramètres d’importation

journal.window.import.window.explanation.failed.to.start.import = Impossible de lancer l’importation

journal.window.import.window.explanation.malformed.import.history.response = Réponse de l’historique d’importation mal formée

journal.window.import.window.explanation.stalled.no.updates.in.minutes = sans progression : aucune mise à jour depuis 10 minutes

journal.window.import.window.explanation.thinking.progress.is.unavailable = progression de la réflexion indisponible

journal.window.ingest.notice.app.newer = l’app solstone de cet appareil est plus récente que ton journal. mets ton journal à jour.

journal.window.ingest.notice.app.older = l’app solstone de cet appareil est trop ancienne pour ton journal. mets-la à jour sur cet appareil.

journal.window.ingest.notice.cleared.named = ton journal accepte à nouveau les envois de { $device_name }

journal.window.ingest.notice.cleared.unnamed = ton journal accepte à nouveau les envois de l’un de tes appareils

journal.window.ingest.notice.raised.named = ton journal refuse les envois de { $device_name }

journal.window.ingest.notice.raised.unnamed = ton journal refuse les envois de l’un de tes appareils

journal.window.ingest.notice.tmux.newer = solstone pour tmux de cet appareil est plus récent que ton journal. mets ton journal à jour.

journal.window.ingest.notice.tmux.older = solstone pour tmux de cet appareil est trop ancien pour ton journal. mets solstone pour tmux à jour.

journal.window.link.absent = ce n’est pas dans ton journal.

journal.window.link.back = ← retour

journal.window.link.heading = impossible d’ouvrir cette source

journal.window.link.invalid = ton journal ne suivra pas ce lien.

journal.window.link.open.journal = ouvrir ton journal

journal.window.link.read.error = ton journal n’a pas pu vérifier cette source.

journal.window.link.try.again = réessayer

journal.window.link.unsupported = ton journal ne peut pas afficher ce type de source.

journal.window.link.wrong.journal.detail = ce lien est peut-être pour un autre journal, ou il a peut-être changé.

journal.window.link.wrong.journal.heading = impossible d’ouvrir ce lien ici.

journal.window.stored.attachment.entry.numbered.audio = { $title } (enregistrement { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (vidéo { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    [one] { $count } entraînement, nuit de sommeil ou séance de pleine conscience n’est pas listé dans la vue des activités, car cette partie de ton journal n’a pas de facette.
    [many] { $count } des entraînements, nuits de sommeil et séances de pleine conscience ne sont pas listés dans la vue des activités, car ces parties de ton journal n’ont pas de facette.
   *[other] { $count } des entraînements, nuits de sommeil et séances de pleine conscience ne sont pas listés dans la vue des activités, car ces parties de ton journal n’ont pas de facette.
}

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
    [one] { $count } activité (entraînement, nuit de sommeil ou séance de pleine conscience) affiche le nouveau type ou les nouveaux horaires reçus lors de cette importation.
    [many] { $count } d’activités (entraînements, nuits de sommeil ou séances de pleine conscience) affichent les nouveaux types ou horaires reçus lors de cette importation.
    *[other] { $count } activités (entraînements, nuits de sommeil ou séances de pleine conscience) affichent les nouveaux types ou horaires reçus lors de cette importation.
    }

journal.window.stored.body.summary.activities.refused = Certains entraînements, nuits de sommeil ou séances de pleine conscience n’ont pas pu être affichés dans { $facets }. Le journal réessaiera à la prochaine importation.

journal.window.stored.body.summary.activities.shown = { $quantity ->
    [one] { $count } activité (entraînement, nuit de sommeil ou séance de pleine conscience) apparaît désormais à sa date.
    [many] { $count } d’activités (entraînements, nuits de sommeil ou séances de pleine conscience) apparaissent désormais à leur date.
    *[other] { $count } activités (entraînements, nuits de sommeil ou séances de pleine conscience) apparaissent désormais à leur date.
    }

journal.window.stored.body.summary.counts.base = écriture : { $written }, sans changement : { $unchanged }, illisibles et laissés en l’état : { $unreadable }.

journal.window.stored.body.summary.counts.stayed = écriture : { $written }, sans changement : { $unchanged }, toujours supprimés : { $stayed_deleted }, illisibles et laissés en l’état : { $unreadable }.

journal.window.stored.body.summary.deferred = { $quantity ->
    [one] { $source } a déplacé { $count } entrée de l’autre côté de minuit. ton journal garde l’heure enregistrée au départ.
    [many] { $source } a déplacé { $count } d’entrées de l’autre côté de minuit. ton journal garde les heures enregistrées au départ.
    *[other] { $source } a déplacé { $count } entrées de l’autre côté de minuit. ton journal garde les heures enregistrées au départ.
    }

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
    [one] { $count } ancien entraînement Strava n’a pas encore pu être mis à jour. jusque-là, il peut apparaître en double à côté des ajouts de cette importation.
    [many] { $count } d’anciens entraînements Strava n’ont pas encore pu être mis à jour. jusque-là, ils peuvent apparaître en double à côté des ajouts de cette importation.
    *[other] { $count } anciens entraînements Strava n’ont pas encore pu être mis à jour. jusque-là, ils peuvent apparaître en double à côté des ajouts de cette importation.
    }

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
    [one] { $count } entrée n’a pas été ajoutée, car tu as supprimé la partie du journal à laquelle elle appartient.
    [many] { $count } d’entrées n’ont pas été ajoutées, car tu as supprimé la partie du journal à laquelle elles appartiennent.
    *[other] { $count } entrées n’ont pas été ajoutées, car tu as supprimé la partie du journal à laquelle elles appartiennent.
    }

journal.window.stored.body.summary.facet.chosen = les nouvelles entrées sont classées dans la facette { $facet }.

journal.window.stored.body.summary.facet.none = aucune facette n’a été choisie pour cette importation. un agent qui peut lire tout ton journal peut lire les entrées sans facette. un agent limité à certaines facettes ne peut pas les lire.

journal.window.stored.body.summary.facets.another = une autre facette

journal.window.stored.body.summary.facets.earlier.only = un classement précédent

journal.window.stored.body.summary.facets.many = tes facettes { $rest } et { $last }

journal.window.stored.body.summary.facets.one = ta facette { $facet }

journal.window.stored.body.summary.facets.with.earlier = { $named } et un classement précédent

journal.window.stored.body.summary.heading = # importation { $source }

journal.window.stored.body.summary.held.back.reading = { $quantity ->
    [one] { $count } mesure n’a pas été ajoutée, car la partie du journal à laquelle elle appartient est illisible.
    [many] { $count } de mesures n’ont pas été ajoutées, car la partie du journal à laquelle elles appartiennent est illisible.
    *[other] { $count } mesures n’ont pas été ajoutées, car la partie du journal à laquelle elles appartiennent est illisible.
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place } : Oura a modifié l’heure depuis. le journal n’a pas terminé le déplacement. une importation de cette journée le terminera

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place } : Oura a déplacé cet élément de l’autre côté de minuit. ton journal garde l’heure enregistrée au départ

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place } : pas encore ajouté, car cet élément peut déjà se trouver dans une partie illisible du journal. le journal réessaiera à la prochaine importation de cette journée

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place } : Oura a décalé cet élément de plus d’un jour. ton journal le garde à sa date d’enregistrement initiale

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place } : impossible de l’afficher à sa date. le journal réessaiera à la prochaine importation de cette journée

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place } : la partie du journal où cet élément devrait se trouver est illisible. le journal réessaiera à la prochaine importation de cette journée

journal.window.stored.body.summary.joined.hidden = { $quantity ->
    [one] { $count } élément a rejoint un entraînement que tu avais masqué et a été masqué à son tour.
    [many] { $count } d’éléments ont rejoint un entraînement que tu avais masqué et ont été masqués à leur tour.
    *[other] { $count } éléments ont rejoint un entraînement que tu avais masqué et ont été masqués à leur tour.
    }

journal.window.stored.body.summary.kept.facet = { $quantity ->
    [one] { $count } partie de ton journal a déjà une facette d’une importation précédente. les ajouts de cette importation sont aussi lisibles dans cette facette.
    [many] { $count } de parties de ton journal ont déjà une facette d’une importation précédente. les ajouts de cette importation sont aussi lisibles dans cette facette.
    *[other] { $count } parties de ton journal ont déjà une facette d’une importation précédente. les ajouts de cette importation sont aussi lisibles dans cette facette.
    }

journal.window.stored.body.summary.kept.unfiled = certaines entrées antérieures restent sans facette. seul un agent qui peut lire tout ton journal peut les lire.

journal.window.stored.body.summary.listed.moved = { $quantity ->
    [one] { $count } élément déjà listé dans la vue des activités a été déplacé vers la facette de cette importation, depuis { $facets }.
    [many] { $count } d’éléments déjà listés dans la vue des activités ont été déplacés vers la facette de cette importation, depuis { $facets }.
   *[other] { $count } éléments déjà listés dans la vue des activités ont été déplacés vers la facette de cette importation, depuis { $facets }.
}

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
    [one] aucun élément déjà affiché n’a changé de facette. { $count } élément aurait été déplacé, mais l’aperçu n’en indiquait aucun.
    [many] aucun élément déjà affiché n’a changé de facette. { $count } d’éléments auraient été déplacés, mais l’aperçu n’en indiquait aucun.
    *[other] aucun élément déjà affiché n’a changé de facette. { $count } éléments auraient été déplacés, mais l’aperçu n’en indiquait aucun.
    }

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
    [one] aucun élément déjà affiché n’a été déplacé. { $count } élément l’aurait été et l’aperçu en indiquait { $shown }.
    [many] aucun élément déjà affiché n’a été déplacé. { $count } d’éléments l’auraient été et l’aperçu en indiquait { $shown }.
    *[other] aucun élément déjà affiché n’a été déplacé. { $count } éléments l’auraient été et l’aperçu en indiquait { $shown }.
    }

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
    [one] le reste des éléments déjà affichés n’a pas bougé. { $count } élément au total aurait été déplacé, mais l’aperçu n’en indiquait aucun.
    [many] le reste des éléments déjà affichés n’a pas bougé. { $count } d’éléments au total auraient été déplacés, mais l’aperçu n’en indiquait aucun.
    *[other] le reste des éléments déjà affichés n’a pas bougé. { $count } éléments au total auraient été déplacés, mais l’aperçu n’en indiquait aucun.
    }

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
    [one] le reste des éléments déjà affichés n’a pas bougé. { $count } élément au total aurait été déplacé et l’aperçu en indiquait { $shown }.
    [many] le reste des éléments déjà affichés n’a pas bougé. { $count } d’éléments au total auraient été déplacés et l’aperçu en indiquait { $shown }.
    *[other] le reste des éléments déjà affichés n’a pas bougé. { $count } éléments au total auraient été déplacés et l’aperçu en indiquait { $shown }.
    }

journal.window.stored.body.summary.metric.daily.activity = activité quotidienne

journal.window.stored.body.summary.metric.daily.cardiovascular.age = âge cardiovasculaire

journal.window.stored.body.summary.metric.daily.readiness = préparation

journal.window.stored.body.summary.metric.daily.resilience = résilience

journal.window.stored.body.summary.metric.daily.sleep = scores de sommeil

journal.window.stored.body.summary.metric.daily.spo2 = oxygène sanguin

journal.window.stored.body.summary.metric.daily.stress = stress

journal.window.stored.body.summary.metric.heartrate = fréquence cardiaque

journal.window.stored.body.summary.metric.rest.mode.period = périodes de repos

journal.window.stored.body.summary.metric.ring.configuration = détails de la bague

journal.window.stored.body.summary.metric.session = séances

journal.window.stored.body.summary.metric.sleep.time = heures de coucher suggérées

journal.window.stored.body.summary.metric.tags = étiquettes

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = entraînements

journal.window.stored.body.summary.moved = { $quantity ->
    [one] { $source } a depuis changé l’heure de { $count } entrée. le journal l’affiche à la nouvelle heure.
    [many] { $source } a depuis changé l’heure pour { $count } d’entrées. le journal les affiche aux nouvelles heures.
    *[other] { $source } a depuis changé l’heure de { $count } entrées. le journal les affiche aux nouvelles heures.
    }

journal.window.stored.body.summary.moved.far = { $quantity ->
    [one] { $source } a décalé { $count } entrée de plus d’un jour. ton journal la garde à sa date d’enregistrement initiale.
    [many] { $source } a décalé { $count } d’entrées de plus d’un jour. ton journal les garde à leur date d’enregistrement initiale.
    *[other] { $source } a décalé { $count } entrées de plus d’un jour. ton journal les garde à leur date d’enregistrement initiale.
    }

journal.window.stored.body.summary.oura.days.heartrate = la période du { $from } au { $to }

journal.window.stored.body.summary.oura.days.other = les journées Oura du { $from } au { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint } : aucun élément pour { $days }

journal.window.stored.body.summary.oura.failed = - { $endpoint } : échec : { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint } : échec en cours de route : lecture complète jusqu’à { $through }, puis { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
    [one] - { $endpoint } : { $count } entrée lue pour { $days }
    [many] - { $endpoint } : { $count } d’entrées lues pour { $days }
    *[other] - { $endpoint } : { $count } entrées lues pour { $days }
    }

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
    [one] - { $endpoint } : { $count } mesure lue pour { $days }
    [many] - { $endpoint } : { $count } de mesures lues pour { $days }
    *[other] - { $endpoint } : { $count } mesures lues pour { $days }
    }

journal.window.stored.body.summary.oura.refusal.documented = l’autorisation "{ $scope }" est requise. reconnecte Oura et accorde-la pour importer ces données

journal.window.stored.body.summary.oura.refusal.named = Oura demande cette autorisation : { $scopes }. reconnecte Oura et accorde-la pour importer ces données

journal.window.stored.body.summary.oura.refusal.not.named = Oura n’a pas indiqué l’autorisation requise

journal.window.stored.body.summary.oura.refusal.said = réponse d’Oura : { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint } : refus : { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint } : refus en cours de route : lecture complète jusqu’à { $through }, puis { $why }

journal.window.stored.body.summary.oura.through.day = la journée Oura du { $day }

journal.window.stored.body.summary.overlapping.nights = nuits Oura qui se chevauchent dans cette importation : { $count }. chacune est conservée telle qu’Oura l’a fournie. si Oura a classé une nuit modifiée comme nouvelle, les deux apparaissent.

journal.window.stored.body.summary.placed.zone = Les journées et les heures ont été placées selon le fuseau { $zone }.

journal.window.stored.body.summary.refiled = { $quantity ->
    [one] { $count } partie de ton journal contenait déjà des éléments. ils sont désormais classés dans cette facette à la place de l’ancienne.
    [many] { $count } de parties de ton journal contenaient déjà des éléments. ils sont désormais classés dans cette facette à la place de l’ancienne.
    *[other] { $count } parties de ton journal contenaient déjà des éléments. ils sont désormais classés dans cette facette à la place de l’ancienne.
    }

journal.window.stored.body.summary.replaced = Une importation plus récente a remplacé celle-ci avant la fin.

journal.window.stored.body.summary.retained.revisions = { $quantity ->
    [one] { $count } entrée mise à jour est restée dans { $facets }, où elle était déjà classée.
    [many] { $count } d’entrées mises à jour sont restées dans { $facets }, où elles étaient déjà classées.
    *[other] { $count } entrées mises à jour sont restées dans { $facets }, où elles étaient déjà classées.
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## éléments illisibles

journal.window.stored.body.summary.section.from.oura = ## Données Oura

journal.window.stored.body.summary.section.held.back = ## Éléments mis de côté

journal.window.stored.body.summary.section.held.back.intro = Éléments non ajoutés pour l’instant. Chacun peut déjà se trouver dans une partie illisible du journal. Le journal réessaiera à la prochaine importation.

journal.window.stored.body.summary.section.not.read = ## éléments non lus

journal.window.stored.body.summary.section.not.saved.yet = ## pas encore enregistrés

journal.window.stored.body.summary.section.not.written.in.full = ## Écriture incomplète

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura a répondu pour ces éléments et le journal n’a pas pu tout écrire.

journal.window.stored.body.summary.section.read = ## éléments lus

journal.window.stored.body.summary.split.rows = { $quantity ->
    [one] { $count } nouvelle entrée a été enregistrée à part des entrées déjà présentes sur la même période. chacune garde sa facette.
    [many] { $count } de nouvelles entrées ont été enregistrées à part des entrées déjà présentes sur la même période. chacune garde sa facette.
    *[other] { $count } nouvelles entrées ont été enregistrées à part des entrées déjà présentes sur la même période. chacune garde sa facette.
    }

journal.window.stored.body.summary.stage.end.before.start = fin avant le début

journal.window.stored.body.summary.stage.row.too.large = trop volumineux pour être conservé

journal.window.stored.body.summary.stage.span.too.long = couvre une période trop longue

journal.window.stored.body.summary.stage.time = pas d’heure lisible par le journal

journal.window.stored.body.summary.stage.type = pas de type lisible par le journal

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
    [one] { $added }. { $updated } entraînement modifié depuis la dernière importation a été mis à jour.
    [many] { $added }. { $updated } d’entraînements modifiés depuis la dernière importation ont été mis à jour.
    *[other] { $added }. { $updated } entraînements modifiés depuis la dernière importation ont été mis à jour.
    }

journal.window.stored.body.summary.strava.added.count = { $quantity ->
    [one] { $count } entraînement ajouté
    [many] { $count } d’entraînements ajoutés
    *[other] { $count } entraînements ajoutés
    }

journal.window.stored.body.summary.strava.added.none = aucun nouvel entraînement.

journal.window.stored.body.summary.strava.added.only = { $quantity ->
    [one] { $count } entraînement ajouté.
    [many] { $count } d’entraînements ajoutés.
    *[other] { $count } entraînements ajoutés.
    }

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
    [one] le déplacement de { $count } élément n’est pas terminé. ton journal réessaiera à son prochain démarrage. tu pourras alors le modifier.
    [many] le déplacement de { $count } d’éléments n’est pas terminé. ton journal réessaiera à son prochain démarrage. tu pourras alors les modifier.
    *[other] le déplacement de { $count } éléments n’est pas terminé. ton journal réessaiera à son prochain démarrage. tu pourras alors les modifier.
    }

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
    [one] { $count } ancien élément est resté inchangé. ton journal n’a pas pu confirmer l’entraînement auquel il appartenait.
    [many] { $count } d’anciens éléments sont restés inchangés. ton journal n’a pas pu confirmer les entraînements auxquels ils appartenaient.
    *[other] { $count } anciens éléments sont restés inchangés. ton journal n’a pas pu confirmer les entraînements auxquels ils appartenaient.
    }

journal.window.stored.body.summary.strava.conversion.waiting = certains anciens entraînements n’ont pas encore pu être mis à jour. ton journal réessaiera à son prochain démarrage.

journal.window.stored.body.summary.strava.facet.chosen = tu as choisi la facette { $facet } pour cette importation.

journal.window.stored.body.summary.strava.facet.chosen.none = tu n’as choisi aucune facette pour cette importation : un entraînement sans facette n’est pas listé dans la vue des activités, aucune personne ni aucun objet n’en provient, et les agents limités à certaines facettes ne le voient pas. la recherche et la vue corps l’affichent toujours.

journal.window.stored.body.summary.strava.facet.default = les nouveaux entraînements sont classés dans la facette { $facet }, celle que tu as choisie pour les importations Strava.

journal.window.stored.body.summary.strava.facet.unset = les nouveaux entraînements n’ont pas de facette, parce qu’aucune n’a été choisie pour cette importation et qu’aucune n’est définie pour les importations Strava, ou parce que celle définie est en pause ou a disparu : un entraînement sans facette n’est pas listé dans la vue des activités, aucune personne ni aucun objet n’en provient, et les agents limités à certaines facettes ne le voient pas. la recherche et la vue corps l’affichent toujours.

journal.window.stored.body.summary.strava.filed = { $quantity ->
    [one] { $count } entraînement est désormais classé dans { $facet }.
    [many] { $count } d’entraînements sont désormais classés dans { $facet }.
    *[other] { $count } entraînements sont désormais classés dans { $facet }.
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 entraînement est désormais classé dans { $facet }. il vient d’une autre facette.

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
    [one] { $count } entraînement est désormais classé dans { $facet }. nombre déplacé depuis une autre facette : { $moved }.
    [many] { $count } d’entraînements sont désormais classés dans { $facet }. nombre déplacé depuis une autre facette : { $moved }.
    *[other] { $count } entraînements sont désormais classés dans { $facet }. nombre déplacé depuis une autre facette : { $moved }.
    }

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
    [one] { $count } entraînement est resté dans { $facet }, où il était déjà classé.
    [many] { $count } d’entraînements sont restés dans { $facet }, où ils étaient déjà classés.
    *[other] { $count } entraînements sont restés dans { $facet }, où ils étaient déjà classés.
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    [one] { $count } entraînement est resté en place, car il est déjà listé dans la vue des activités.
    [many] { $count } d’entraînements sont restés en place, car ils sont déjà listés dans la vue des activités.
   *[other] { $count } entraînements sont restés en place, car ils sont déjà listés dans la vue des activités.
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    [one] { $count } entraînement est resté en place, car ton journal n’a pas pu lire ce qui est listé dans la vue des activités ce jour-là. une nouvelle importation réessaiera.
    [many] { $count } d’entraînements sont restés en place, car ton journal n’a pas pu lire ce qui est listé dans la vue des activités ces jours-là. une nouvelle importation réessaiera.
   *[other] { $count } entraînements sont restés en place, car ton journal n’a pas pu lire ce qui est listé dans la vue des activités ces jours-là. une nouvelle importation réessaiera.
}

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
    [one] { $count } entraînement est passé à la facette de cette importation, depuis { $facets }.
    [many] { $count } d’entraînements sont passés à la facette de cette importation, depuis { $facets }.
    *[other] { $count } entraînements sont passés à la facette de cette importation, depuis { $facets }.
    }

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
    [one] aucun entraînement déjà classé n’a été déplacé. { $count } entraînement l’aurait été, mais l’aperçu n’en indiquait aucun.
    [many] aucun entraînement déjà classé n’a été déplacé. { $count } d’entraînements l’auraient été, mais l’aperçu n’en indiquait aucun.
    *[other] aucun entraînement déjà classé n’a été déplacé. { $count } entraînements l’auraient été, mais l’aperçu n’en indiquait aucun.
    }

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
    [one] aucun entraînement déjà classé n’a été déplacé. { $count } entraînement l’aurait été et l’aperçu en indiquait { $shown }.
    [many] aucun entraînement déjà classé n’a été déplacé. { $count } d’entraînements l’auraient été et l’aperçu en indiquait { $shown }.
    *[other] aucun entraînement déjà classé n’a été déplacé. { $count } entraînements l’auraient été et l’aperçu en indiquait { $shown }.
    }

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
    [one] le texte de { $count } entraînement a été lu lors d’une importation précédente.
    [many] le texte de { $count } d’entraînements a été lu lors d’une importation précédente.
    *[other] le texte de { $count } entraînements a été lu lors d’une importation précédente.
    }

journal.window.stored.body.summary.strava.names.created = { $quantity ->
    [one] { $count } personne ou objet a été ajouté à partir de tes entraînements.
    [many] { $count } de personnes et d’objets ont été ajoutés à partir de tes entraînements.
    *[other] { $count } personnes et objets ont été ajoutés à partir de tes entraînements.
    }

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu, car une autre importation lit déjà le texte des entraînements. il sera lu à la prochaine importation.
    [many] le texte de { $count } d’entraînements n’a pas été lu, car une autre importation lit déjà le texte des entraînements. il sera lu à la prochaine importation.
    *[other] le texte de { $count } entraînements n’a pas été lu, car une autre importation lit déjà le texte des entraînements. il sera lu à la prochaine importation.
    }

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
    [one] impossible de lire { $count } entraînement. le journal réessaiera à la prochaine importation.
    [many] impossible de lire { $count } d’entraînements. le journal réessaiera à la prochaine importation.
    *[other] impossible de lire { $count } entraînements. le journal réessaiera à la prochaine importation.
    }

journal.window.stored.body.summary.strava.names.none.created = aucune personne ni aucun objet n’a été ajouté cette fois.

journal.window.stored.body.summary.strava.names.promotion.unavailable = aucune personne ni aucun objet n’a pu être ajouté, car ton journal n’a pas pu lire tes facettes. il réessaiera à la prochaine importation.

journal.window.stored.body.summary.strava.names.read = { $quantity ->
    [one] le texte de { $count } entraînement a été lu pour retrouver les personnes et le matériel mentionnés.
    [many] le texte de { $count } d’entraînements a été lu pour retrouver les personnes et le matériel mentionnés.
    *[other] le texte de { $count } entraînements a été lu pour retrouver les personnes et le matériel mentionnés.
    }

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu, car sa facette est en pause ou a disparu. il sera lu si cette facette est réactivée, ou si une importation le classe dans une autre facette.
    [many] le texte de { $count } d’entraînements n’a pas été lu, car leur facette est en pause ou a disparu. il sera lu si cette facette est réactivée, ou si une importation le classe dans une autre facette.
    *[other] le texte de { $count } entraînements n’a pas été lu, car leur facette est en pause ou a disparu. il sera lu si cette facette est réactivée, ou si une importation le classe dans une autre facette.
    }

journal.window.stored.body.summary.strava.names.store.unavailable = ton journal n’a pas pu ouvrir ou enregistrer ses notes sur tes entraînements. certaines personnes ou certains équipements n’ont donc pas été lus ou ajoutés. il réessaiera à la prochaine importation.

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu. aucune réflexion autorisée à le lire n’est configurée. il sera lu après configuration et nouvelle importation.
    [many] le texte de { $count } d’entraînements n’a pas été lu. aucune réflexion autorisée à le lire n’est configurée. il sera lu après configuration et nouvelle importation.
    *[other] le texte de { $count } entraînements n’a pas été lu. aucune réflexion autorisée à le lire n’est configurée. il sera lu après configuration et nouvelle importation.
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu. ton journal attend une plage de traitement et aucune n’est définie. il sera lu après configuration et nouvelle importation.
    [many] le texte de { $count } d’entraînements n’a pas été lu. ton journal attend une plage de traitement et aucune n’est définie. il sera lu après configuration et nouvelle importation.
    *[other] le texte de { $count } entraînements n’a pas été lu. ton journal attend une plage de traitement et aucune n’est définie. il sera lu après configuration et nouvelle importation.
    }

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu, car les paramètres de ton journal étaient illisibles. il sera lu à la prochaine importation.
    [many] le texte de { $count } d’entraînements n’a pas été lu, car les paramètres de ton journal étaient illisibles. il sera lu à la prochaine importation.
    *[other] le texte de { $count } entraînements n’a pas été lu, car les paramètres de ton journal étaient illisibles. il sera lu à la prochaine importation.
    }

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu cette fois. il sera lu à la prochaine importation.
    [many] le texte de { $count } d’entraînements n’a pas été lu cette fois. il sera lu à la prochaine importation.
    *[other] le texte de { $count } entraînements n’a pas été lu cette fois. il sera lu à la prochaine importation.
    }

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
    [one] le texte de { $count } entraînement n’a pas été lu cette fois. il sera lu si tu importes pendant ta plage de traitement.
    [many] le texte de { $count } d’entraînements n’a pas été lu cette fois. il sera lu si tu importes pendant ta plage de traitement.
    *[other] le texte de { $count } entraînements n’a pas été lu cette fois. il sera lu si tu importes pendant ta plage de traitement.
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    [one] { $count } entraînement n’a pas de facette, il n’est donc pas listé dans la vue des activités.
    [many] { $count } d’entraînements n’ont pas de facette, ils ne sont donc pas listés dans la vue des activités.
   *[other] { $count } entraînements n’ont pas de facette, ils ne sont donc pas listés dans la vue des activités.
}

journal.window.stored.body.summary.strava.records.refused = certains entraînements n’ont pas pu être listés dans la vue des activités cette fois-ci. une nouvelle importation réessaiera.

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    [one] { $count } entraînement est nouvellement listé dans la vue des activités à sa date.
    [many] { $count } d’entraînements sont nouvellement listés dans la vue des activités à leurs dates.
   *[other] { $count } entraînements sont nouvellement listés dans la vue des activités à leurs dates.
}

journal.window.stored.body.summary.strava.replaced = { $quantity ->
    [one] { $count } entraînement a été replacé à la bonne heure. une ancienne version de ton journal l’avait placé à la mauvaise heure.
    [many] { $count } d’entraînements ont été replacés à la bonne heure. une ancienne version de ton journal les avait placés à la mauvaise heure.
    *[other] { $count } entraînements ont été replacés à la bonne heure. une ancienne version de ton journal les avait placés à la mauvaise heure.
    }

journal.window.stored.body.summary.strava.section.activities = ## activités

journal.window.stored.body.summary.strava.section.facet = ## facette

journal.window.stored.body.summary.strava.section.people.and.gear = ## personnes et matériel

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
    [one] aucun nouvel entraînement. { $updated } entraînement modifié depuis la dernière importation a été mis à jour.
    [many] aucun nouvel entraînement. { $updated } d’entraînements modifiés depuis la dernière importation ont été mis à jour.
    *[other] aucun nouvel entraînement. { $updated } entraînements modifiés depuis la dernière importation ont été mis à jour.
    }

journal.window.stored.body.summary.took.facet = { $quantity ->
    [one] { $count } partie de ton journal a pris la facette de l’entrée qu’Oura y a déplacée. son contenu est lisible dans cette facette.
    [many] { $count } de parties de ton journal ont chacune pris la facette de l’entrée qu’Oura y a déplacée. leur contenu est lisible dans la facette correspondante.
    *[other] { $count } parties de ton journal ont chacune pris la facette de l’entrée qu’Oura y a déplacée. leur contenu est lisible dans la facette correspondante.
    }

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
    [one] - { $endpoint } : { $count } élément non ajouté. le journal ignore s’il faisait partie des données que tu as supprimées pour { $days }
    [many] - { $endpoint } : { $count } d’éléments non ajoutés. le journal ignore s’ils faisaient partie des données que tu as supprimées pour { $days }
    *[other] - { $endpoint } : { $count } éléments non ajoutés. le journal ignore s’ils faisaient partie des données que tu as supprimées pour { $days }
    }

journal.window.stored.body.summary.windows.count = { $quantity ->
    [one] { $count } partie de ton journal
    [many] { $count } de parties de ton journal
    *[other] { $count } parties de ton journal
    }

journal.window.stored.daylio.activities.line = activités dans { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name } : { $value }

journal.window.stored.daylio.mood.line = humeur dans { $daylio } · { $mood }

journal.window.stored.document.calls.count = { $quantity ->
    [one] { $count } appel au modèle
    [many] { $count } d’appels au modèle
    *[other] { $count } appels au modèle
    }

journal.window.stored.document.date = **Date :** { $date } ({ $source })

journal.window.stored.document.engine.unknown = inconnu

journal.window.stored.document.extraction = **Extraction :** { $engine } ({ $pages }). avec couche de texte : { $text_layer }, extraites par le modèle : { $model_extracted }, indisponibles : { $unavailable }, avec description d’image : { $image_described }. { $model_calls }

journal.window.stored.document.extraction.recognized = **Extraction :** { $engine } — { $pages } ; avec couche de texte : { $text_layer }, avec texte reconnu : { $recognized }, extraites par le modèle : { $model_extracted }, indisponibles : { $unavailable }, avec description d’image : { $image_described } ; { $model_calls }

journal.window.stored.document.marker.image.description = > [description de l’image — générée par un modèle]

journal.window.stored.document.marker.image.description.raster = > [description de l’image — générée par un modèle ; fichier d’origine : { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [description de l’image indisponible — { $reason } ; impossible de produire une image de la page]

journal.window.stored.document.marker.image.description.unavailable.raster = > [description de l’image indisponible — { $reason } ; image de la page conservée dans { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [description de l’image indisponible — { $reason }]

journal.window.stored.document.marker.model.extracted = > [texte extrait de l’image de la page par un modèle — peut contenir des erreurs]

journal.window.stored.document.marker.model.extracted.raster = > [texte extrait de l’image de la page par un modèle — peut contenir des erreurs ; fichier d’origine : { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [texte de la page indisponible — { $reason } ; impossible de produire une image de la page]

journal.window.stored.document.marker.page.text.unavailable.raster = > [texte de la page indisponible — { $reason } ; image de la page conservée dans { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [texte de la page indisponible — { $reason }]

journal.window.stored.document.page.heading = ## Page { $page }

journal.window.stored.document.pages = **Pages :** { $count }

journal.window.stored.document.pages.count = { $quantity ->
    [one] { $count } page
    [many] { $count } de pages
    *[other] { $count } pages
    }

journal.window.stored.document.type = **Type :** Document

journal.window.stored.document.worker.warnings = **Avertissements du processus d’extraction :**

journal.window.stored.event.all.day.multi = { $quantity ->
    [one] **{ $date }** ({ $days } jour)
    [many] **{ $date }** ({ $days } de jours)
    *[other] **{ $date }** ({ $days } jours)
    }

journal.window.stored.event.all.day.single = **{ $date }** (toute la journée)

journal.window.stored.event.preview.all.day = toute la journée

journal.window.stored.event.preview.days = { $quantity ->
    [one] { $days } jour
    [many] { $days } de jours
    *[other] { $days } jours
    }

journal.window.stored.event.repeats = Récurrence : { $rule }

journal.window.stored.event.rrule.count = { $quantity ->
    [one] { $base } · répétitions : { $count }
    [many] { $base } · répétitions : { $count }
    *[other] { $base } · répétitions : { $count }
    }

journal.window.stored.event.rrule.daily = chaque jour

journal.window.stored.event.rrule.every.days = Tous les { $interval } jours

journal.window.stored.event.rrule.every.months = Tous les { $interval } mois

journal.window.stored.event.rrule.every.weeks = Toutes les { $interval } semaines

journal.window.stored.event.rrule.every.years = Tous les { $interval } ans

journal.window.stored.event.rrule.in.months = { $base } en { $months }

journal.window.stored.event.rrule.month.apr = avr.

journal.window.stored.event.rrule.month.aug = août

journal.window.stored.event.rrule.month.dec = déc.

journal.window.stored.event.rrule.month.feb = févr.

journal.window.stored.event.rrule.month.jan = janv.

journal.window.stored.event.rrule.month.jul = juil.

journal.window.stored.event.rrule.month.jun = juin

journal.window.stored.event.rrule.month.mar = mars

journal.window.stored.event.rrule.month.may = mai

journal.window.stored.event.rrule.month.nov = nov.

journal.window.stored.event.rrule.month.oct = oct.

journal.window.stored.event.rrule.month.sep = sept.

journal.window.stored.event.rrule.monthly = Chaque mois

journal.window.stored.event.rrule.on.days = { $base }, les { $days }

journal.window.stored.event.rrule.on.monthday = { $base }, jour du mois : { $days }

journal.window.stored.event.rrule.until = { $base }, jusqu’au { $until }

journal.window.stored.event.rrule.weekday.fri = ven.

journal.window.stored.event.rrule.weekday.mon = lun.

journal.window.stored.event.rrule.weekday.sat = sam.

journal.window.stored.event.rrule.weekday.sun = dim.

journal.window.stored.event.rrule.weekday.thu = jeu.

journal.window.stored.event.rrule.weekday.tue = mar.

journal.window.stored.event.rrule.weekday.wed = mer.

journal.window.stored.event.rrule.weekly = chaque semaine

journal.window.stored.event.rrule.yearly = Chaque année

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } min)

journal.window.stored.event.where = Lieu : { $location }

journal.window.stored.event.with = Avec : { $names }

journal.window.stored.evernote.attachment.missing = il manque une pièce jointe dans cet export.

journal.window.stored.evernote.attachment.oversized = une pièce jointe dépasse 25 Mo et a été exclue.

journal.window.stored.evernote.attachment.unmatched = une pièce jointe ne correspondait pas à cette note et a été exclue.

journal.window.stored.evernote.author = auteur : { $author }

journal.window.stored.evernote.encrypted = une partie de cette note est chiffrée dans Evernote. elle n’a pas été importée.

journal.window.stored.evernote.tags = étiquettes : { $tags }

journal.window.stored.evernote.task.due = { $title }, échéance le { $due }

journal.window.stored.evernote.url = url : { $url }

journal.window.stored.image.caption = **Légende :**

journal.window.stored.image.date = **Date :** { $date }

journal.window.stored.image.description.header = > [description de l’image — issue d’un modèle]

journal.window.stored.image.description.unavailable = > indisponible — { $reason }

journal.window.stored.image.dimensions = **Dimensions :** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (photo { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **Format :** { $format }

journal.window.stored.image.type = **Type :** Image

journal.window.import.takeoutphotos.action.cancel = annuler l’importation
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
    [one] importer { $display } photo
    [many] importer { $display } de photos
   *[other] importer { $display } photos
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
    [one] importer { $display } photo restante
    [many] importer { $display } de photos restantes
   *[other] importer { $display } photos restantes
}
journal.window.import.takeoutphotos.action.finish = terminer l’importation
journal.window.import.takeoutphotos.action.tryagain = réessayer
journal.window.import.takeoutphotos.action.viewimport = voir cette importation
journal.window.import.takeoutphotos.back = retour aux importations
journal.window.import.takeoutphotos.cancelled.heading = importation annulée
journal.window.import.takeoutphotos.cancelled.nomore = aucune autre photo ne sera importée. ton exportation reste à sa place.
journal.window.import.takeoutphotos.cancelled.none = rien n’a été ajouté à ton journal. ton exportation reste à sa place.
journal.window.import.takeoutphotos.checked = { $quantity ->
    [one] { $display } photo vérifiée sur place.
    [many] { $display } de photos vérifiées sur place.
   *[other] { $display } photos vérifiées sur place.
}
journal.window.import.takeoutphotos.confirmed.body = c’est confirmé. l’app solstone sur ton ordinateur peut maintenant importer les photos choisies. retourne dans l’app solstone pour suivre la progression. ton exportation reste à sa place et demeure ta copie principale.
journal.window.import.takeoutphotos.confirmed.bodydevice = c’est confirmé. l’app solstone sur { $device } peut maintenant importer les photos choisies. retourne dans l’app solstone pour suivre la progression. ton exportation reste à sa place et demeure ta copie principale.
journal.window.import.takeoutphotos.confirmed.heading = importation de tes photos Google Takeout
journal.window.import.takeoutphotos.confirmed.waitingclaim = en attendant que l’app solstone commence à les importer.
journal.window.import.takeoutphotos.fromdevice = depuis { $device }
journal.window.import.takeoutphotos.heading = examiner les photos Google Takeout
journal.window.import.takeoutphotos.heading.finish = terminer l’importation des photos Google Takeout
journal.window.import.takeoutphotos.heading.resuming = confirmer les photos Google Takeout restantes
journal.window.import.takeoutphotos.idle.body = lance une analyse depuis "importation" dans l’app solstone sur ton ordinateur, puis ouvre le lien d’examen qui s’y affiche.
journal.window.import.takeoutphotos.idle.heading = aucune photo Google Takeout en attente d’examen
journal.window.import.takeoutphotos.leftout.ambiguous = date ou correspondance peu claire
journal.window.import.takeoutphotos.leftout.busymoments = prises de vue en trop dans les moments chargés
journal.window.import.takeoutphotos.leftout.footer = aucun contenu photo n’est conservé pour ce qui est laissé de côté. ton exportation reste intacte.
journal.window.import.takeoutphotos.leftout.localdups = copies en double dans cette exportation
journal.window.import.takeoutphotos.leftout.localdupsnote = copies supplémentaires dans l’exportation regroupées en local
journal.window.import.takeoutphotos.leftout.neardups = quasi-doublons
journal.window.import.takeoutphotos.leftout.noise = autres photos laissées de côté
journal.window.import.takeoutphotos.leftout.other = autres éléments laissés de côté
journal.window.import.takeoutphotos.leftout.outsiderange = hors de la plage de dates choisie
journal.window.import.takeoutphotos.leftout.rejected = dans la corbeille ou exclus
journal.window.import.takeoutphotos.leftout.screenshots = captures d’écran
journal.window.import.takeoutphotos.leftout.shared = photos partagées
journal.window.import.takeoutphotos.leftout.sharednote = photos que tu n’as pas ajoutées aux favoris et qui sont partagées ou proviennent d’un partenaire
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
    [one] { $display } élément laissé de côté
    [many] { $display } d’éléments laissés de côté
   *[other] { $display } éléments laissés de côté
}
journal.window.import.takeoutphotos.leftout.uncertain = origine ou détails incertains
journal.window.import.takeoutphotos.leftout.undated = sans date de prise de vue
journal.window.import.takeoutphotos.leftout.undatednote = les éléments sans date de prise de vue fiable restent exclus
journal.window.import.takeoutphotos.leftout.unreadable = éléments illisibles
journal.window.import.takeoutphotos.leftout.unsupportedformat = photos dans des formats non pris en charge
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = formats autres que JPEG et PNG, comme HEIC
journal.window.import.takeoutphotos.leftout.videos = vidéos
journal.window.import.takeoutphotos.localdups = { $quantity ->
    [one] { $display } copie en double dans cette exportation a été regroupée en local.
    [many] { $display } de copies en double dans cette exportation ont été regroupées en local.
   *[other] { $display } copies en double dans cette exportation ont été regroupées en local.
}
journal.window.import.takeoutphotos.pinnedrange = la plage de dates que tu avais choisie a été conservée : { $range }.
journal.window.import.takeoutphotos.range.all = tout
journal.window.import.takeoutphotos.range.allsince = tout (depuis { $earliest })
journal.window.import.takeoutphotos.range.empty = aucune photo choisie dans cette plage de dates. choisis une plage plus large pour importer des photos.
journal.window.import.takeoutphotos.range.heading = dates à inclure dans l’importation
journal.window.import.takeoutphotos.range.oneyear = les 12 derniers mois
journal.window.import.takeoutphotos.range.sixmonths = les 6 derniers mois
journal.window.import.takeoutphotos.range.thirtydays = les 30 derniers jours
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
    [one] { $display } photo choisie avait déjà été laissée de côté dans ton journal et l’est restée.
    [many] { $display } de photos choisies avaient déjà été laissées de côté dans ton journal et le sont restées.
   *[other] { $display } photos choisies avaient déjà été laissées de côté dans ton journal et le sont restées.
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
    [one] { $display } photo choisie correspondait à une photo déjà dans ton journal et reste liée.
    [many] { $display } de photos choisies correspondaient à des photos déjà dans ton journal et restent liées.
   *[other] { $display } photos choisies correspondaient à des photos déjà dans ton journal et restent liées.
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
    [one] { $display } photo est déjà arrivée dans ton journal et y reste.
    [many] { $display } de photos sont déjà arrivées dans ton journal et y restent.
   *[other] { $display } photos sont déjà arrivées dans ton journal et y restent.
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
    [one] { $display } photo choisie avait déjà été retirée de ton journal et est restée exclue.
    [many] { $display } de photos choisies avaient déjà été retirées de ton journal et sont restées exclues.
   *[other] { $display } photos choisies avaient déjà été retirées de ton journal et sont restées exclues.
}
journal.window.import.takeoutphotos.resuming.lostack = toutes les photos choisies ont déjà été prises en compte dans ton journal. confirme pour terminer cette importation sans envoyer d’autres photos.
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
    [one] il reste { $display } photo à importer.
    [many] il reste { $display } de photos à importer.
   *[other] il reste { $display } photos à importer.
}
journal.window.import.takeoutphotos.stale.body = il se peut que cet examen soit terminé, qu’il ait été annulé ou qu’il ait expiré. lance ou relance une analyse depuis "importation" dans l’app solstone sur ton ordinateur.
journal.window.import.takeoutphotos.stale.heading = ce lien d’examen n’est plus actif
journal.window.import.takeoutphotos.stalenotice = cet examen a changé ; les nombres affichés ci-dessous sont donc à jour.
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
    [one] ton journal a choisi { $display } photo mémorable.
    [many] ton journal a choisi { $display } de photos mémorables.
   *[other] ton journal a choisi { $display } photos mémorables.
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
    [one] ton journal a choisi { $display } photo mémorable ({ $date }).
    [many] ton journal a choisi { $display } de photos mémorables ({ $date }).
   *[other] ton journal a choisi { $display } photos mémorables ({ $date }).
}
journal.window.import.takeoutphotos.summary.span = ton journal a choisi { $display } photos mémorables ({ $earliest } – { $latest }).
journal.window.import.takeoutphotos.tgznote = les archives TGZ nécessitent une seconde lecture locale sur ton ordinateur après ta confirmation.
journal.window.import.takeoutphotos.thinkingnotsetup = la réflexion n’est pas encore configurée. ces photos peuvent quand même arriver maintenant et attendre d’être décrites.
journal.window.import.takeoutphotos.unavailable.body = ton journal ne prend pas encore en charge l’examen des photos Google Takeout. mets ton journal à jour, puis lance une analyse depuis "importation" dans l’app solstone sur ton ordinateur.
journal.window.import.takeoutphotos.unavailable.heading = mets ton journal à jour pour examiner les photos Google Takeout
journal.window.import.takeoutphotos.units.days = { $quantity ->
    [one] { $display } jour
    [many] { $display } de jours
   *[other] { $display } jours
}
journal.window.import.takeoutphotos.units.gloss = chaque nouvelle photo est décrite une fois pour que tu puisses la rechercher. quand ton journal trouve une copie exacte déjà présente, il lie la photo à cette copie dès son arrivée, sans en ajouter d’autre. après les jours récents, les jours plus anciens sont traités du plus récent au plus ancien. ton exportation reste à sa place et demeure ta copie principale.
journal.window.import.takeoutphotos.units.heading = ce que cette importation va traiter
journal.window.import.takeoutphotos.units.photos = { $quantity ->
    [one] { $display } photo
    [many] { $display } de photos
   *[other] { $display } photos
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
    [one] environ { $display } segment
    [many] environ { $display } de segments
   *[other] environ { $display } segments
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
    [one] environ { $display } réflexion
    [many] environ { $display } de réflexions
   *[other] environ { $display } réflexions
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
    [one] { $display } élément n’a pas pu être lu pendant l’analyse et a été ignoré.
    [many] { $display } d’éléments n’ont pas pu être lus pendant l’analyse et ont été ignorés.
   *[other] { $display } éléments n’ont pas pu être lus pendant l’analyse et ont été ignorés.
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
    [one] { $display } photo dans un format non pris en charge a été ignorée pendant l’analyse.
    [many] { $display } de photos dans des formats non pris en charge ont été ignorées pendant l’analyse.
   *[other] { $display } photos dans des formats non pris en charge ont été ignorées pendant l’analyse.
}
journal.window.import.takeoutphotos.updateerror = impossible de joindre ton journal pour mettre à jour cet examen. réessaie.
journal.window.import.status.stage.detect = vérification du fichier
journal.window.import.status.stage.unknown = traitement
journal.window.import.strings.stage.stage = étape
journal.window.import.status.failed.line.execution = échec pendant le traitement du fichier
journal.window.import.status.failed.line.publication = échec pendant l’enregistrement dans ton journal
journal.window.import.status.unconfirmed.line.publication = impossible de confirmer l’enregistrement dans ton journal
journal.window.import.status.unconfirmed.line.finalization = impossible de confirmer la fin
journal.window.import.status.failed.line.timeout = délai dépassé avant la fin
journal.window.import.status.unconfirmed.line.timeout = délai dépassé sans confirmation
journal.window.import.status.unconfirmed.line.interrupted = interrompue avant la fin
journal.window.import.status.unavailable.line.storage = impossible de vérifier l’état enregistré
journal.window.import.status.failed.line.detect = échec pendant la vérification du fichier
journal.window.import.detail.failed.lead.execution = cette importation a échoué pendant le traitement du fichier.
journal.window.import.detail.failed.lead.publication = cette importation a échoué pendant l’enregistrement dans ton journal.
journal.window.import.detail.unconfirmed.lead.publication = ton journal n’a pas pu confirmer que l’enregistrement de cette importation est terminé.
journal.window.import.detail.unconfirmed.lead.finalization = ton journal n’a pas pu confirmer que cette importation est terminée.
journal.window.import.detail.failed.lead.timeout = cette importation a dépassé le délai d’attente avant de se terminer.
journal.window.import.detail.unconfirmed.lead.timeout = le délai d’attente de cette importation a été dépassé avant que ton journal puisse confirmer qu’elle est terminée.
journal.window.import.detail.unconfirmed.lead.interrupted = cette importation a été interrompue avant la fin.
journal.window.import.detail.unavailable.lead.storage = ton journal n’a pas pu vérifier l’état enregistré de cette importation.
journal.window.import.detail.failed.lead.detect = cette importation a échoué pendant la vérification du fichier.
journal.window.import.detail.failed.lead.generic = cette importation a échoué pendant le traitement.
journal.window.import.detail.outcome.next.execution = vérifie que le fichier s’ouvre normalement et qu’il est dans un format pris en charge, et vérifie ton journal avant de l’importer à nouveau.
journal.window.import.detail.outcome.next.detect = vérifie que le fichier s’ouvre normalement et qu’il est dans un format pris en charge, puis réessaie de l’importer.
journal.window.import.detail.outcome.next.publication.failed = vérifie que ton journal dispose d’espace libre, et vérifie si quelque chose de ce fichier s’y trouve déjà avant de l’importer à nouveau.
journal.window.import.detail.outcome.next.check.before.reimport = vérifie dans ton journal si quelque chose de ce fichier s’y trouve déjà avant de l’importer à nouveau.
journal.window.import.detail.outcome.next.timeout = vérifie dans ton journal si quelque chose de ce fichier s’y trouve déjà avant de réessayer.
journal.window.import.detail.outcome.next.interrupted = ton journal a peut-être redémarré pendant cette importation. vérifie si quelque chose de ce fichier s’y trouve déjà avant de l’importer à nouveau.
journal.window.import.detail.outcome.next.reload.or.check = recharge cette page, ou vérifie dans ton journal si quelque chose de ce fichier s’y trouve déjà.
journal.window.import.detail.outcome.next.failed.generic = vérifie le fichier et ton journal, puis réessaie de l’importer.
journal.window.import.link.label.view.import.details = voir les détails de l’importation
journal.window.backup.history.details = à propos de cette sauvegarde
journal.window.backup.verification.passed = aucun problème trouvé dans les données vérifiées

journal.window.import.history.label.added = ajouté

journal.window.backup.copy.operation.reason.labels.backup.running = une tâche de sauvegarde est en cours, rien n’a donc été désactivé ni supprimé. attends qu’elle se termine, puis réessaie.

journal.window.backup.copy.operation.reason.labels.teardown.not.started = la désactivation et la suppression de ta sauvegarde n’ont pas pu démarrer. aucune modification n’a été apportée à ta sauvegarde. réessaie, et si elles ne démarrent toujours pas, demande de l’aide.

journal.window.backup.copy.operation.reason.labels.teardown.partial = la désactivation et la suppression de ta sauvegarde se sont arrêtées en cours de route ; une partie ou la totalité de ta sauvegarde a peut-être été supprimée. si la sauvegarde est encore activée, réessaie pour terminer. si cela s’arrête encore, demande de l’aide.

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } créée
    [many] { $count } créées
   *[other] { $count } créées
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } fusionnée
    [many] { $count } fusionnées
   *[other] { $count } fusionnées
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } créée
    [many] { $count } créées
   *[other] { $count } créées
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } fusionnée
    [many] { $count } fusionnées
   *[other] { $count } fusionnées
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } copiée
    [many] { $count } copiées
   *[other] { $count } copiées
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } ignorée
    [many] { $count } ignorées
   *[other] { $count } ignorées
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
    [one] { $count } entrée mise à jour est restée sans facette.
    [many] { $count } d’entrées mises à jour sont restées sans facette.
   *[other] { $count } entrées mises à jour sont restées sans facette.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
    [one] { $count } entraînement est resté sans facette.
    [many] { $count } d’entraînements sont restés sans facette.
   *[other] { $count } entraînements sont restés sans facette.
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] le premier vendredi
    [second] le deuxième vendredi
    [third] le troisième vendredi
    [fourth] le quatrième vendredi
    [fifth] le cinquième vendredi
   *[last] le dernier vendredi
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] le premier lundi
    [second] le deuxième lundi
    [third] le troisième lundi
    [fourth] le quatrième lundi
    [fifth] le cinquième lundi
   *[last] le dernier lundi
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] le premier samedi
    [second] le deuxième samedi
    [third] le troisième samedi
    [fourth] le quatrième samedi
    [fifth] le cinquième samedi
   *[last] le dernier samedi
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] le premier dimanche
    [second] le deuxième dimanche
    [third] le troisième dimanche
    [fourth] le quatrième dimanche
    [fifth] le cinquième dimanche
   *[last] le dernier dimanche
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] le premier jeudi
    [second] le deuxième jeudi
    [third] le troisième jeudi
    [fourth] le quatrième jeudi
    [fifth] le cinquième jeudi
   *[last] le dernier jeudi
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] le premier mardi
    [second] le deuxième mardi
    [third] le troisième mardi
    [fourth] le quatrième mardi
    [fifth] le cinquième mardi
   *[last] le dernier mardi
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] le premier mercredi
    [second] le deuxième mercredi
    [third] le troisième mercredi
    [fourth] le quatrième mercredi
    [fifth] le cinquième mercredi
   *[last] le dernier mercredi
    }

journal.window.stored.event.rrule.on.nth = { $base }, { $days }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = une configuration précédente y a été interrompue et ne peut pas être terminée : rien n’a été enregistré. utilise un dossier vide dans ton compartiment.

journal.window.backup.copy.destination.existing.action = utiliser cette sauvegarde

journal.window.backup.copy.destination.existing.back = saisir une autre destination

journal.window.backup.copy.destination.existing.lead = ton journal a déjà une sauvegarde à cet endroit. si tu l’utilises, les nouvelles copies s’ajoutent à celles qui s’y trouvent.

journal.window.backup.copy.destination.existing.saved = enregistré. ton journal a déjà une sauvegarde à cet endroit, une question te sera donc posée quand tu activeras la sauvegarde.

journal.window.backup.copy.destination.existing.shared = si un autre ordinateur y sauvegarde aussi ton journal, les deux partagent une seule sauvegarde : la désactiver et la supprimer sur l’un la supprime pour les deux.

journal.window.backup.copy.destination.existing.title = utiliser la sauvegarde déjà présente ?

journal.window.backup.copy.destination.in.use.saved = l’activation utilise la destination enregistrée :

journal.window.backup.copy.destination.in.use.unsaved = enregistre cette destination avant d’activer la sauvegarde, ou vide ces champs pour utiliser celle que tu as enregistrée :

journal.window.backup.copy.destination.in.use.unsaved.first = enregistre cette destination avant d’activer la sauvegarde.

journal.window.backup.copy.destination.reason.labels.repository.key.refused = il y a déjà à cet endroit une sauvegarde que ta clé de récupération ne peut pas ouvrir. choisis une autre destination.

journal.window.backup.copy.destination.reason.labels.setup.cut.short = une configuration précédente y a été interrompue et ne peut pas être terminée. utilise un dossier vide dans ton compartiment.

journal.window.backup.copy.operation.reason.labels.backup.changed = quelque chose a changé dans ta sauvegarde ou dans ton journal pendant l’opération, donc cette tentative n’a rien supprimé. réessaie.

journal.window.backup.copy.operation.reason.labels.backup.unread = ton journal ne peut pas savoir, d’après son propre relevé, ce que la libération d’espace a déplacé dans ta sauvegarde, et il n’a pas pu la parcourir pour le vérifier : cette tentative n’a rien supprimé. réessaie, et si cela recommence, vérifie ta connexion et le stockage de ta sauvegarde.

journal.window.backup.copy.operation.reason.labels.portal.error = le portail des services n’a pas renvoyé de réponse utilisable par ton journal. réessaie dans un instant.

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = ton journal a été restauré, mais ses paramètres de sauvegarde n’ont pas pu être confirmés. vérifie que la sauvegarde chiffrée est activée.

journal.window.backup.offload.restore.unreadable.file = impossible de lire depuis ta sauvegarde

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    [one] { $files } fichier n’a pas pu être lu depuis ta sauvegarde.
    [many] { $files } de fichiers n’ont pas pu être lus depuis ta sauvegarde.
   *[other] { $files } fichiers n’ont pas pu être lus depuis ta sauvegarde.
    }

journal.window.backup.offload.restore.unreadable.heading = impossible de tout restaurer

journal.window.backup.offload.restore.unreadable.step = choisis "restaurer cette journée" pour réessayer. si tout ne revient pas, demande de l’aide. tant que tout n’est pas revenu, laisse ta sauvegarde telle quelle : ne la désactive pas et ne change pas sa destination. elle contient peut-être la seule copie de ce qui n’est pas revenu.

journal.window.backup.response.backup.refusal.your.destination.changed.since = ta destination de sauvegarde a changé depuis la demande : rien n’a été activé ni enregistré.

journal.window.backup.response.destination.result.message.saved.without.being.checked = enregistré, non vérifié : le programme de sauvegarde n’a pas démarré

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = ton journal a déjà une sauvegarde à cet endroit

journal.window.backup.status.check.unfinished.date.known = impossible de terminer, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = impossible de terminer, date inconnue

journal.window.backup.status.check.unfinished.weekly.date.known = impossible de terminer, { $recorded_at }. ton journal vérifie de nouveau chaque semaine.

journal.window.backup.status.check.unfinished.weekly.date.unknown = impossible de terminer, date inconnue. ton journal vérifie de nouveau chaque semaine.

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] ta dernière sauvegarde s’est terminée { $completed_at }. la suivante était prévue { $due_at } et n’est pas encore terminée.
   *[ahead] ta dernière sauvegarde s’est terminée { $completed_at }. la suivante est prévue { $due_at }.
    }

journal.window.backup.status.no.message = aucun message d’erreur n’a été enregistré avec ceci.

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] la prochaine sauvegarde était prévue { $due_at } et n’est pas encore terminée.
   *[ahead] la prochaine sauvegarde est prévue { $due_at }.
    }

journal.window.backup.status.step.check.cannot.finish = la vérification n’a pas pu aboutir. cela ne signifie pas que ta sauvegarde est endommagée, mais demande de l’aide pour celle-ci.

journal.window.backup.status.step.check.computer.online = vérifie que l’ordinateur de ton journal est en ligne. si c’est le cas, demande de l’aide.

journal.window.backup.status.step.check.not.explained = une ancienne version de ton journal n’a pas enregistré pourquoi cette vérification a échoué, donc cela ne dit pas si ta sauvegarde est endommagée. si la prochaine vérification hebdomadaire réussit, cet avertissement disparaît. s’il est encore là après, demande de l’aide.

journal.window.backup.status.step.check.storage = si ton stockage ou ses identifiants ont changé, choisis "changer de destination" dans la sauvegarde. pour tout autre cas, demande de l’aide.

journal.window.backup.status.step.find.storage = vérifie que ton compartiment et ton dossier existent toujours. s’ils ont été déplacés, choisis "changer de destination" dans la sauvegarde. s’ils ont disparu, demande de l’aide avant de configurer une nouvelle sauvegarde.

journal.window.backup.status.step.get.help = demande de l’aide pour ce problème.

journal.window.backup.status.step.key.is.kept = ton journal conserve cette clé lui-même. ce n’est pas ta clé de récupération, tu n’as donc rien à vérifier ni à remplacer. demande de l’aide pour ce problème.

journal.window.backup.status.step.leave.damaged = la vérification a détecté un dommage dans la copie de sauvegarde. demande de l’aide pour celle-ci et laisse la sauvegarde telle quelle d’ici là : ne la désactive pas et ne change pas sa destination. pour une copie distincte de ce qui est encore dans ton journal, exporte-le.

journal.window.backup.status.step.leave.replaced.storage = cette vérification portait sur ton ancien stockage. d’anciens fichiers d’origine peuvent n’exister que là-bas : laisse-le tel quel et demande de l’aide pour ce problème.

journal.window.backup.status.step.link.again = si c’est une ancienne copie de ton journal, arrête-la sans la lier. sinon, ouvre la sauvegarde et choisis "configurer la sauvegarde" pour la lier à nouveau. si sol pbc ne détient plus ton ancienne sauvegarde, cela en démarre une nouvelle. si la liaison est encore refusée, demande de l’aide.

journal.window.backup.status.step.moved.computer = si tu as déplacé ton journal sur un autre ordinateur, il n’y a rien à faire ici. si tu veux sauvegarder depuis celui-ci, ou si tu ignores l’existence d’une autre copie, demande de l’aide avant de reconfigurer la sauvegarde.

journal.window.backup.status.step.reload = recharge cette page pour réessayer. si le problème persiste, demande de l’aide.

journal.window.backup.status.step.restart.computer = redémarre l’ordinateur de ton journal. si le problème persiste, demande de l’aide.

journal.window.backup.status.step.stay.online = garde ton journal en ligne jusqu’à la fin d’une sauvegarde. si le délai expire encore, demande de l’aide.

journal.window.backup.status.step.try.by.hand = choisis "sauvegarder maintenant" dans la sauvegarde pour réessayer. si cela se reproduit, demande de l’aide.

journal.window.backup.status.step.turn.on.in.portal = active-la à cet endroit et la sauvegarde reprendra toute seule. 30 jours après l’arrêt de la sauvegarde chiffrée, sol pbc supprime la sauvegarde qu’il détient.

journal.window.backup.status.step.turn.on.in.portal.then.try = active-la là-bas, puis choisis "sauvegarder maintenant" dans la sauvegarde. 30 jours après l’arrêt de la sauvegarde chiffrée, sol pbc supprime la sauvegarde qu’il détient.

journal.window.backup.status.step.wait = ton journal réessaie tout seul. si le problème persiste, demande de l’aide.

journal.window.backup.teardown.question.again = ce que ton journal a trouvé ne correspond pas à ce que tu as confirmé : vérifie de nouveau. une partie du contenu de ta sauvegarde n’existe peut-être nulle part ailleurs. cette tentative n’a rien supprimé.

journal.window.backup.teardown.question.copies = { $files_quantity ->
    [one] la libération d’espace a copié { $files } ancien fichier d’origine ({ $details }) dans ta sauvegarde, et ton journal ne peut pas le faire correspondre à un enregistrement qu’il possède encore.
    [many] la libération d’espace a copié { $files } d’anciens fichiers d’origine ({ $details }) dans ta sauvegarde, et ton journal ne peut pas les faire correspondre à des enregistrements qu’il possède encore.
   *[other] la libération d’espace a copié { $files } anciens fichiers d’origine ({ $details }) dans ta sauvegarde, et ton journal ne peut pas les faire correspondre à des enregistrements qu’il possède encore.
    }

journal.window.backup.teardown.question.details.day = { $size }, envoi le { $date }

journal.window.backup.teardown.question.details.range = { $size }, envois du { $first } au { $last }

journal.window.backup.teardown.question.details.undated = { $size }, date d’envoi inconnue

journal.window.backup.teardown.question.keep = supprimer ta sauvegarde supprime aussi tout cela. ton journal ne peut pas le restaurer depuis ta sauvegarde, donc tout restaurer d’abord ne le sauvera pas. pour le garder, conserve ta sauvegarde. pour arrêter les nouvelles sauvegardes sans rien supprimer, mets plutôt la sauvegarde en pause.

journal.window.backup.teardown.question.lead = une partie du contenu de ta sauvegarde n’existe peut-être nulle part ailleurs : ton journal s’est donc arrêté pour vérifier avec toi. cette tentative n’a rien supprimé.

journal.window.backup.teardown.question.others = { $backups_quantity ->
    [one] le stockage de ta sauvegarde contient aussi { $backups } sauvegarde ({ $details }) que ton journal ne reconnaît pas.
    [many] le stockage de ta sauvegarde contient aussi { $backups } de sauvegardes ({ $details }) que ton journal ne reconnaît pas.
   *[other] le stockage de ta sauvegarde contient aussi { $backups } sauvegardes ({ $details }) que ton journal ne reconnaît pas.
    }

journal.window.backup.teardown.question.size.unknown = taille inconnue

journal.window.backup.teardown.question.unlooked = ton journal n’a pas pu parcourir toute ta sauvegarde, elle contient donc peut-être des éléments qu’il ignore.

journal.window.export.offload.unconfirmed.body = { $size } d’enregistrements déplacés pour libérer de l’espace sont absents de ce journal et ne seront pas dans ce ZIP. ton journal ne peut pas confirmer que ta sauvegarde peut les restaurer. avant de mettre ce journal hors service, ouvre la sauvegarde et essaie de les restaurer.

journal.window.export.offload.unconfirmed.title = impossible de confirmer qu’on peut restaurer { $days } d’anciens enregistrements

journal.window.export.ready.meta.dated = { $mode } · { $size } · préparée le { $day } à { $time }

journal.window.export.sized.counting.again = compté le { $measured_at } · { $days } · { $files }. nouveau comptage en cours.

journal.window.export.sized.on.date = compté le { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] elles s’effacent aujourd’hui sauf si tu les récupères.
    [tomorrow] elles s’effacent demain sauf si tu les récupères.
   *[date] elles s’effacent le { $erase_day } sauf si tu les récupères.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] s’efface aujourd’hui sauf si tu la récupères.
    [tomorrow] s’efface demain sauf si tu la récupères.
   *[date] s’efface le { $erase_day } sauf si tu la récupères.
    }

journal.window.backup.copy.destination.edit.refusals.access = ton stockage a refusé l’accès ; rien n’a donc été enregistré. vérifie le nom du compartiment, et vérifie que ces identifiants permettent d’y lire, d’y écrire et d’y supprimer.

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = ton stockage a accepté ces identifiants, mais la clé propre à ton journal n’a pas pu ouvrir la sauvegarde à cet endroit ; rien n’a donc été enregistré. demande de l’aide pour ce problème.

journal.window.backup.copy.destination.reason.labels.access = ton stockage a refusé l’accès. vérifie le nom du compartiment, et vérifie que ces identifiants permettent d’y lire, d’y écrire et d’y supprimer.

journal.window.backup.copy.destination.reason.labels.credentials.refused = la destination a refusé les identifiants. vérifie-les, puis réessaie.

journal.window.backup.copy.management.rotate.failed.changing = le remplacement par une nouvelle clé de récupération ne s’est pas terminé. choisis "voir la clé de récupération" et enregistre la nouvelle clé, tout en gardant aussi l’ancienne. remplace à nouveau la clé pour terminer avec la même nouvelle clé. si cela ne fonctionne pas, demande de l’aide.

journal.window.backup.copy.management.rotate.failed.replaced = choisis "voir la clé de récupération" et enregistre-la. c’est ta clé actuelle ; elle peut restaurer ton journal dès la fin d’une sauvegarde faite avec elle.

journal.window.backup.copy.management.rotate.failed.unchanged = ta clé de récupération n’a pas été remplacée. garde celle que tu as enregistrée.

journal.window.backup.copy.management.status.labels.last.prune.failed = n’a pas abouti

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = ton journal n’a pas pu ouvrir ta sauvegarde.

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = la sauvegarde chiffrée n’est pas activée dans le portail des services ; la restauration des médias s’est donc arrêtée.

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = ton journal n’a pas pu rattacher certains fichiers à un de ses enregistrements ; ils n’ont donc pas été restaurés.

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = la configuration de ta sauvegarde a changé avant la fin du remplacement de la clé de récupération ; remplacer la clé à nouveau ne pourra donc pas le terminer. choisis "voir la clé de récupération" et enregistre la nouvelle clé, tout en gardant aussi l’ancienne. puis demande de l’aide.

journal.window.backup.copy.operation.reason.labels.destination.changed = les paramètres de ta sauvegarde ont changé pendant cette opération, qui s’est donc arrêtée. réessaie.

journal.window.backup.copy.operation.reason.labels.journal.busy = une autre modification de ton journal est encore en cours. réessaie dans un instant.

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = impossible de remplacer ta clé de récupération, car le serveur de données personnelles de ton journal en dépend.

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = la clé de récupération de ton journal n’ouvre pas cette sauvegarde ; impossible de remplacer la clé ici. demande de l’aide pour ce problème.

journal.window.backup.copy.operation.reason.labels.teardown.unknown = ton journal ne peut pas savoir où en est la désactivation ; une partie ou la totalité de ta sauvegarde a peut-être été supprimée. redémarre ton journal, puis ouvre à nouveau la sauvegarde. si la sauvegarde est encore activée, réessaie pour terminer.

journal.window.backup.offload.restore.step.again = rien n’a été retiré de ta sauvegarde. réessaie, et si cela se reproduit, demande de l’aide.

journal.window.backup.offload.restore.step.conflict = si le fichier dans ton journal n’est pas celui que tu veux, demande de l’aide. d’ici là, laisse ta sauvegarde telle quelle.

journal.window.backup.offload.restore.step.keep = demande de l’aide pour ce problème. d’ici là, laisse ta sauvegarde telle quelle : ne la désactive pas et ne change pas sa destination. elle contient peut-être la seule copie de ce qui n’est pas revenu.

journal.window.backup.offload.restore.step.online = rien n’a été retiré de ta sauvegarde. vérifie que l’ordinateur de ton journal est en ligne, puis réessaie. si cela se reproduit, demande de l’aide.

journal.window.backup.offload.restore.step.portal = active-la là-bas, puis réessaie. 30 jours après l’arrêt de la sauvegarde chiffrée, sol pbc supprime la sauvegarde qu’il détient.

journal.window.backup.offload.restore.step.restart = rien n’a été retiré de ta sauvegarde. redémarre ton journal, puis réessaie. si cela se reproduit, demande de l’aide.

journal.window.backup.offload.restore.step.space = rien n’a été retiré de ta sauvegarde. libère de l’espace sur l’ordinateur de ton journal, puis réessaie. si cela se reproduit, demande de l’aide.

journal.window.backup.offload.stopped.step.daily = elle ne retire aucun fichier d’origine tant que sa copie dans ta sauvegarde n’a pas été vérifiée. elle réessaie chaque jour. si le problème persiste, demande de l’aide.

journal.window.backup.offload.stopped.step.once = elle ne retire aucun fichier d’origine tant que sa copie dans ta sauvegarde n’a pas été vérifiée. demande de l’aide si cela se reproduit.

journal.window.backup.response.destination.result.message.the.destination.refused.access = la destination a refusé l’accès

journal.window.backup.restored.aside = { $files_quantity ->
    [one] la restauration de ton journal a mis de côté { $files } fichier qu’elle n’a pas pu rattacher à un enregistrement. il s’agit peut-être d’un enregistrement que tu veux récupérer, ou d’une copie d’un élément effacé depuis.
    [many] la restauration de ton journal a mis de côté { $files } de fichiers qu’elle n’a pas pu rattacher à un enregistrement. il s’agit peut-être d’enregistrements que tu veux récupérer, ou de copies d’éléments effacés depuis.
   *[other] la restauration de ton journal a mis de côté { $files } fichiers qu’elle n’a pas pu rattacher à un enregistrement. il s’agit peut-être d’enregistrements que tu veux récupérer, ou de copies d’éléments effacés depuis.
}

journal.window.backup.restored.aside.step = { $files_quantity ->
    [one] demande de l’aide pour le remettre ou le retirer.
    [many] demande de l’aide pour les remettre ou les retirer.
   *[other] demande de l’aide pour les remettre ou les retirer.
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
    [one] le stockage de ta sauvegarde le contient peut-être encore aussi.
    [many] le stockage de ta sauvegarde les contient peut-être encore aussi.
   *[other] le stockage de ta sauvegarde les contient peut-être encore aussi.
}

journal.window.backup.restored.hide = masquer ceci

journal.window.backup.restored.untold = { $files_quantity ->
    [one] lors de la restauration de ton journal, { $files } fichier n’est pas revenu, et ton journal ne peut pas dire s’il a été retiré volontairement. demande de l’aide pour le chercher et conserve le stockage de ta sauvegarde jusqu’à ce que tu l’aies cherché : il s’y trouve peut-être encore.
    [many] lors de la restauration de ton journal, { $files } de fichiers ne sont pas revenus, et ton journal ne peut pas dire s’ils ont été retirés volontairement. demande de l’aide pour les chercher et conserve le stockage de ta sauvegarde jusqu’à ce que tu les aies cherchés : ils s’y trouvent peut-être encore.
   *[other] lors de la restauration de ton journal, { $files } fichiers ne sont pas revenus, et ton journal ne peut pas dire s’ils ont été retirés volontairement. demande de l’aide pour les chercher et conserve le stockage de ta sauvegarde jusqu’à ce que tu les aies cherchés : ils s’y trouvent peut-être encore.
}

journal.window.backup.restored.untold.unknown = lors de la restauration de ton journal, il n’a pas pu vérifier si des fichiers manquent. demande de l’aide pour chercher d’éventuels fichiers manquants et conserve le stockage de ta sauvegarde jusqu’à ce que quelqu’un ait pu t’aider à chercher : ils s’y trouvent peut-être encore.

journal.window.export.err.busy.body = une autre copie est déjà en cours de préparation ou de téléchargement. réessaie une fois qu’elle est terminée.

journal.window.export.err.busy.title = une autre copie est en cours

journal.window.export.err.download.body = le ZIP préparé a disparu ou est illisible. prépare une nouvelle copie, et si cela se reproduit, demande de l’aide.

journal.window.export.err.download.title = impossible de télécharger cette copie

journal.window.import.consent.removal.never.started.many = elles n’ont jamais démarré et n’ont donc rien apporté dans ton journal.

journal.window.import.consent.removal.never.started.one = elle n’a jamais démarré et n’a donc rien apporté dans ton journal.

journal.window.import.consent.removal.never.started.own.erase = cela efface tout fichier d’origine conservé par chaque importation, ainsi que sa ligne dans ton historique d’importation.

journal.window.import.consent.removal.never.started.own.move = cela déplace tout fichier d’origine conservé par chaque importation, ainsi que sa ligne dans ton historique d’importation.

journal.window.import.detail.audio.gap.part = de { $start } à { $end } dans l’enregistrement

journal.window.import.detail.audio.gap.recording = de { $start } à { $end } dans l’enregistrement du { $recorded }

journal.window.import.detail.audio.gap.said = { $quantity ->
    [one] { $count } enregistrement comporte une partie illisible, qui ne figure donc pas dans ton journal. le reste de l’enregistrement y est.
    [many] { $count } d’enregistrements comportent des parties illisibles, qui ne figurent donc pas dans ton journal. le reste de chacun y est.
   *[other] { $count } enregistrements comportent des parties illisibles, qui ne figurent donc pas dans ton journal. le reste de chacun y est.
}

journal.window.import.detail.audio.gap.step.app = si le fichier d’origine est encore dans { $app }, lis-le là-bas pour vérifier ce qui manque. ton journal ne réessaiera pas.

journal.window.import.detail.audio.gap.step.file = si tu as encore le fichier d’origine, lis-le pour vérifier ce qui manque. ton journal ne réessaiera pas.

journal.window.import.detail.details.label = détails

journal.window.import.history.count.imports = { $import_quantity ->
    [one] { $imports } importation
    [many] { $imports } d’importations
   *[other] { $imports } importations
}

journal.window.import.import.delete.copy.waits.erase = cet élément n’a pas été effacé, car une importation ou une autre suppression est encore en cours. réessaie une fois qu’elle est terminée.

journal.window.import.import.delete.copy.waits.move = cet élément n’a pas été déplacé, car une importation ou une autre suppression est encore en cours. réessaie une fois qu’elle est terminée.

journal.window.import.removal.date.added = ajouté { $day }

journal.window.import.import.delete.copy.originals.go.many = parmi les médias d’origine de leurs segments, ceux qui sont dans la corbeille sont effacés avec les importations.

journal.window.import.import.delete.copy.originals.go.one = parmi les médias d’origine de ses segments, ceux qui sont dans la corbeille sont effacés avec l’importation.

journal.window.import.import.delete.copy.originals.stay.many = les originaux endommagés de leurs segments restent dans la corbeille jusqu’à leur date d’effacement. une fois les importations effacées, tu ne peux plus récupérer ces originaux.

journal.window.import.import.delete.copy.originals.stay.one = les originaux endommagés de ses segments restent dans la corbeille jusqu’à leur date d’effacement. une fois l’importation effacée, tu ne peux plus récupérer ces originaux.

journal.window.import.import.delete.copy.shared.note = cette importation est restée en place, car l’élément de ton journal pour son entrée de { $time } ({ $day }) est endommagé. cette entrée, partagée avec une autre importation, est peut-être la seule copie restante. supprime cette entrée dans la vue souvenirs, puis réessaie.

journal.window.import.leave.file.question = le fichier que tu as choisi n’a pas été importé. si tu quittes maintenant, tu devras le choisir à nouveau. quitter quand même ?

journal.window.backup.offload.storage.elsewhere = ton journal a sauvegardé certains enregistrements ({ $dates }) sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.

journal.window.backup.offload.storage.restore = ton journal va essayer de restaurer les enregistrements présents dans la sauvegarde qu’il utilise actuellement.

journal.window.backup.offload.storage.skipped = certains enregistrements que ton journal avait sauvegardés sur un stockage précédent n’ont pas été restaurés.

journal.window.backup.offload.storage.unknown = ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements ({ $dates }). conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    [one] ton journal a sauvegardé certains enregistrements datant de { $days } jour sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.
    [many] ton journal a sauvegardé certains enregistrements datant de { $days } de jours différents sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.
   *[other] ton journal a sauvegardé certains enregistrements datant de { $days } jours différents sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    [one] ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements datant de { $days } jour. conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.
    [many] ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements datant de { $days } de jours différents. conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.
   *[other] ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements datant de { $days } jours différents. conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.
}

journal.window.import.ox.detail.document.choice = ce fichier n’est pas un export reconnu par ton journal. tu peux quand même l’importer comme document pour le lire et y faire des recherches.

journal.window.backup.linked.chronicle = la sauvegarde s’est arrêtée, car chronicle est un dossier lié. la sauvegarde ne peut pas inclure son contenu.

journal.window.backup.linked.folders = la dernière sauvegarde a enregistré les liens vers ces dossiers, mais a exclu leur contenu : { $folders }

journal.window.import.detail.merge.choices.hidden = les lieux ou noms que tu as masqués dans l’archive sont aussi masqués ici.

journal.window.backup.copy.action.labels.confirm.key = confirmer la clé

journal.window.backup.copy.management.rotate.confirm.leak = une personne qui a déjà ouvert ou copié ta sauvegarde peut toujours lire ce qu’elle a copié. si elle peut aussi accéder à l’endroit où ta sauvegarde est stockée, elle peut lire le reste ainsi que toutes les sauvegardes plus récentes, et pourrait tout supprimer.

journal.window.backup.copy.management.rotate.confirm.leak.hosted = l’endroit où ta sauvegarde est stockée est accessible à toute personne qui peut se connecter au portail des services à ta place. si quelqu’un d’autre le peut, bloque-lui l’accès au portail avant de remplacer ta clé. assure-toi que personne d’autre que toi ne peut ouvrir tes e-mails, car les codes de connexion y sont envoyés. ensuite, retire du portail toute adresse e-mail ou clé d’accès qui ne t’appartient pas, et déconnecte tous les autres appareils. si tu ne peux pas en retirer une, remplace quand même ta clé et demande de l’aide. maintenant, remplace ta clé, même si tu l’as déjà fait avant ces étapes. une personne qui a déjà ouvert ta sauvegarde peut encore, pendant trois jours supplémentaires au maximum, accéder à l’endroit où ta sauvegarde est stockée, et pourrait trouver ta nouvelle clé dans ta prochaine sauvegarde. si une personne a pu l’ouvrir, remplace ta clé une nouvelle fois au bout de trois jours.

journal.window.backup.copy.management.rotate.confirm.leak.own = pour l’empêcher d’accéder à ton stockage, commence par terminer le remplacement de ta clé et enregistre la nouvelle. crée ensuite de nouveaux identifiants chez ton fournisseur de stockage, saisis-les ici avec "changer de destination", et supprime aussitôt les anciens chez ce fournisseur.

journal.window.backup.copy.management.rotate.confirm.leak.title = si quelqu’un d’autre a peut-être ton ancienne clé, la remplacer peut ne pas suffire

journal.window.backup.copy.management.rotate.confirm.leak.wait = termine d’abord ce remplacement. une fois terminé, tu pourras lire ici comment empêcher quelqu’un d’accéder à ton stockage.

journal.window.backup.copy.management.rotate.failed.left = ta clé de récupération n’a pas été remplacée, car la configuration de ta sauvegarde a changé ou n’a pas pu être vérifiée. choisis de nouveau "remplacer la clé de récupération" et lis d’abord ce qui s’affiche. si cela se reproduit, demande de l’aide.

journal.window.backup.copy.management.rotate.left.at = un remplacement de clé ne s’est jamais terminé sur ton ancien stockage, "{ $where }".

journal.window.backup.copy.management.rotate.left.body = tu peux remplacer ta clé ici. si ton ancienne sauvegarde existe encore, ton journal l’abandonne alors : il ne pourra plus l’utiliser, ta nouvelle clé ne l’ouvrira pas, et une personne qui a une ancienne clé le pourrait encore. si tu peux encore en avoir besoin, demande d’abord de l’aide.

journal.window.backup.copy.management.rotate.left.earlier = un remplacement de clé ne s’est jamais terminé sur ton ancien stockage.

journal.window.backup.copy.management.rotate.left.hosted = un remplacement de clé ne s’est jamais terminé dans ton ancienne sauvegarde chiffrée, exploitée par sol pbc.

journal.window.backup.copy.management.rotate.left.refused = ton journal ne peut pas sauvegarder sur ce stockage, rien n’a donc été enregistré. il contient peut-être une sauvegarde qui nécessite une ancienne clé de récupération, ou il n’a pas pu être vérifié. réessaie, ou choisis un autre compartiment ou dossier. si cela ne fonctionne pas, demande de l’aide.

journal.window.backup.copy.management.rotate.left.refused.enable = ton journal ne peut pas sauvegarder sur ce stockage. il contient une sauvegarde que ton journal a abandonnée quand tu as remplacé ta clé de récupération. choisis un autre compartiment ou dossier.

journal.window.backup.copy.management.rotate.left.refused.hosted = ton journal ne peut pas revenir à ton ancienne sauvegarde chiffrée, exploitée par sol pbc, ou elle n’a pas pu être vérifiée. réessaie, et si cela ne fonctionne pas, demande de l’aide.
