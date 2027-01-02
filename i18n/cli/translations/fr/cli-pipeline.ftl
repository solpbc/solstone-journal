journal.cli.backup.config.canonical.recovery.characters = la clé de récupération au format canonique contient des caractères { $Crockford } non valides

journal.cli.backup.config.canonical.recovery.length = la clé de récupération au format canonique doit contenir exactement 64 caractères

journal.cli.backup.config.entropy = impossible de générer la clé de sauvegarde.

journal.cli.backup.config.hosted.delete = impossible de supprimer les détails enregistrés pour ta sauvegarde chiffrée.

journal.cli.backup.config.hosted.read = impossible de lire les détails enregistrés pour ta sauvegarde chiffrée.

journal.cli.backup.config.hosted.write = impossible d’enregistrer les détails de ta sauvegarde chiffrée.

journal.cli.backup.config.invalid.destination.shape = la destination de sauvegarde doit être un objet { $JSON }

journal.cli.backup.config.invalid.mode = le mode de sauvegarde doit être { $byo } ou { $operated }

journal.cli.backup.config.invalid.offload.bytes = les tailles en octets de la libération d’espace doivent être des entiers positifs ou null

journal.cli.backup.config.invalid.offload.enabled = la valeur activant la libération d’espace doit être un booléen

journal.cli.backup.config.invalid.offload.shape = la configuration de libération d’espace doit inclure { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = l’état de la libération d’espace doit être { $ok_value }, { $skipped_value }, { $stalled_value } ou { $error_value }

journal.cli.backup.config.invalid.restore.counters = les compteurs de restauration de sauvegarde doivent être des entiers positifs ou nuls

journal.cli.backup.config.invalid.restore.scope = la portée de la restauration doit être { $day_value }, { $all_value } ou { $journal_value }

journal.cli.backup.config.invalid.restore.status = l’état de la restauration doit être { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } ou { $error_value }

journal.cli.backup.config.invalid.retention.shape = les règles de conservation de la sauvegarde doivent inclure { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = les valeurs de conservation de la sauvegarde doivent être des entiers positifs ou nuls

journal.cli.backup.config.invalid.verification.status = l’état de la vérification de la sauvegarde doit être { $ok_value }, { $skipped_value } ou { $error_value }

journal.cli.backup.config.lock.timeout = impossible d’obtenir le verrou pour { $path } en { $seconds } s

journal.cli.backup.config.missing.credential = identifiant de sauvegarde manquant : { $key }

journal.cli.backup.config.recovery.parse = la clé de récupération doit contenir exactement 64 caractères { $Crockford } après nettoyage

journal.cli.backup.config.stored.keys = les clés de sauvegarde doivent être des chaînes lorsqu’elles sont présentes

journal.cli.backup.config.teardown.recovery.corrupt = le fichier qui consigne la désactivation et la suppression de ta sauvegarde est endommagé ou non valide.

journal.cli.backup.config.teardown.recovery.delete = impossible de supprimer le fichier qui consigne la désactivation et la suppression de ta sauvegarde.

journal.cli.backup.config.teardown.recovery.read = impossible de lire le fichier qui consigne la désactivation et la suppression de ta sauvegarde.

journal.cli.backup.config.teardown.recovery.write = impossible d’enregistrer le fichier qui consigne la désactivation et la suppression de ta sauvegarde.

journal.cli.backup.config.unsupported.backend = type de stockage de sauvegarde non pris en charge

journal.cli.backup.destination.backend.prefix = Le dépôt doit commencer par { $backend } : (par exemple { $example }).

journal.cli.backup.destination.hosted = { $company } exploite le stockage de ta sauvegarde. tu ne peux donc pas changer la destination ici. gère ce stockage dans le portail des services.

journal.cli.backup.destination.refused.auth.failed = la destination a refusé les identifiants. rien n’a été enregistré.

journal.cli.backup.destination.refused.bucket.not.found = ces identifiants ne permettent pas d’ouvrir un compartiment de ce nom. vérifie son nom dans le dépôt. rien n’a été enregistré.

journal.cli.backup.destination.refused.locked = la sauvegarde à cette destination est occupée. réessaie dans un instant. rien n’a été enregistré.

journal.cli.backup.destination.refused.other = impossible d’ouvrir la destination. vérifie le dépôt et les identifiants, puis réessaie. rien n’a été enregistré.

journal.cli.backup.destination.refused.repo.missing = aucune sauvegarde n’a été trouvée à cette destination avec ces identifiants. rien n’a été enregistré.

journal.cli.backup.destination.refused.repository.key.refused = il y a déjà une sauvegarde à cette destination que ta clé de récupération ne peut pas ouvrir. choisis une autre destination. rien n’a été enregistré.

journal.cli.backup.destination.refused.timeout = la destination n’a pas répondu à temps. vérifie le dépôt et les identifiants, puis réessaie. rien n’a été enregistré.

journal.cli.backup.destination.setup.failed = impossible de configurer une sauvegarde à cette destination ({ $reason }). rien n’a été enregistré.

journal.cli.backup.destination.switch.confirm = pour changer de dépôt, relance la commande avec { $confirm_new_repository_flag }.

journal.cli.backup.destination.switch.lead = c’est un autre dépôt. ta sauvegarde actuelle reste intacte à sa destination. ton journal ne l’utilisera pas pour sauvegarder ni pour restaurer.

journal.cli.backup.enable.complete = Sauvegarde activée.

journal.cli.backup.enable.complete.key = Sauvegarde activée. Ta clé de récupération :{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = Ta clé de récupération (note-la, c’est le seul moyen de restaurer) :{ $line_break }{ $key_grid }{ $line_break }Pour confirmer, renvoie la clé par un tube à cette commande : { $command_enable }

journal.cli.backup.enable.destination.required = Définis d’abord une destination : { $command_destination_set }

journal.cli.backup.enable.key.mismatch = Clé de récupération différente de celle attendue.

journal.cli.backup.enable.repository.missing = Dépôt introuvable ; initialise-le ou définis { $recovery_setting } dans la configuration.

journal.cli.backup.error = Erreur : { $message }

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = Champ manquant : { $name }.

journal.cli.backup.init.code = Échec de l’initialisation du dépôt ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = échec de l’initialisation du dépôt.

journal.cli.backup.init.retained = échec de l’initialisation du dépôt ; l’état conservé de l’opération est à vérifier.

journal.cli.backup.input.io = Erreur d’E/S sur { $stdin_stream }.

journal.cli.backup.input.json = { $json_format } non valide sur { $stdin_stream } : { $error }

journal.cli.backup.input.limit = la requête sur { $stdin_stream } dépasse la taille maximale de l’entrée { $json_format }.

journal.cli.backup.input.object = objet { $json_format } attendu sur { $stdin_stream }.

journal.cli.backup.offload.media.byte.overflow = dépassement de capacité du total d’octets des médias

journal.cli.backup.offload.media.file.overflow = dépassement de capacité du total de fichiers multimédias

journal.cli.backup.offload.preview.held = impossible de prévisualiser en lecture seule la libération d’espace. aucune libération d’espace n’a commencé.

journal.cli.backup.offload.restore.day.invalid = Jour non valide.

journal.cli.backup.offload.restore.day.or.all = Indique soit un jour, soit { $all_flag }, pas les deux.

journal.cli.backup.offload.restore.day.required = Indique un jour ou { $all_flag }.

journal.cli.backup.offload.restore.heading = restauration des fichiers déplacés vers la sauvegarde :

journal.cli.backup.offload.restore.reason.archive.unbound = ton journal ne sait pas dans quelle sauvegarde se trouvent certains fichiers ; ils n’ont donc pas été restaurés

journal.cli.backup.offload.restore.reason.backup.not.ready = ta sauvegarde n’est pas configurée, impossible de récupérer les fichiers déplacés pour libérer de l’espace

journal.cli.backup.offload.restore.reason.destination.admission.failed = ton journal n’a pas pu ouvrir ta sauvegarde

journal.cli.backup.offload.restore.reason.failed = la restauration s’est arrêtée avant la fin

journal.cli.backup.offload.restore.reason.insufficient.free.space = il n’y a pas assez d’espace libre sur cet ordinateur pour restaurer les fichiers

journal.cli.backup.offload.restore.reason.ledger.degraded = une partie du registre de ce que contient ta sauvegarde est illisible ; ton journal ne peut donc pas savoir quoi restaurer

journal.cli.backup.offload.restore.reason.legacy.read.failed = impossible de lire la copie de sauvegarde des médias déplacés pour libérer de l’espace par une version antérieure de ton journal. ils n’ont pas été restaurés

journal.cli.backup.offload.restore.reason.legacy.review.held = impossible de vérifier dans ta sauvegarde les médias déplacés pour libérer de l’espace par une version antérieure de ton journal. ils n’ont pas été restaurés

journal.cli.backup.offload.restore.reason.legacy.verification.failed = la copie de sauvegarde des médias déplacés pour libérer de l’espace par une version antérieure de ton journal ne correspondait pas à son registre. les médias n’ont pas été restaurés

journal.cli.backup.offload.restore.reason.locked = ton journal ou ta sauvegarde était occupé, la restauration s’est donc arrêtée. réessaie dans quelques minutes, et si cela se reproduit, demande de l’aide

journal.cli.backup.offload.restore.reason.missing.file.after.restore = il manque un fichier que la restauration aurait dû remettre en place

journal.cli.backup.offload.restore.reason.nothing.to.restore = aucun fichier déplacé pour libérer de l’espace à restaurer

journal.cli.backup.offload.restore.reason.rclone.unavailable = le programme { $rclone_program } est indisponible

journal.cli.backup.offload.restore.reason.repo.missing = ton journal n’a pas trouvé ta sauvegarde à sa destination

journal.cli.backup.offload.restore.reason.restic.unavailable = le programme de sauvegarde { $restic_program } est indisponible

journal.cli.backup.offload.restore.reason.restore.conflict = un autre fichier occupait déjà l’emplacement d’au moins un fichier à restaurer. le fichier en place a été conservé et la copie de sauvegarde n’a pas été restaurée

journal.cli.backup.offload.restore.reason.restore.held = ton journal n’a pas pu poursuivre la restauration

journal.cli.backup.offload.restore.reason.restore.not.published = impossible de remettre au moins un fichier dans ton journal cette fois-ci. rien n’a été mis à sa place. réessaie plus tard

journal.cli.backup.offload.restore.reason.segment.identity = ton journal n’a pas pu rattacher certains fichiers à un de ses enregistrements ; ils n’ont donc pas été restaurés

journal.cli.backup.offload.restore.reason.segment.missing = l’enregistrement auquel certains fichiers appartiennent n’est plus dans ton journal ; ils n’ont donc pas été restaurés

journal.cli.backup.offload.restore.reason.stream.marker.failed = les fichiers ont été restaurés, mais la mise à jour du registre du journal a échoué

journal.cli.backup.offload.restore.reason.timeout = ta sauvegarde a mis trop de temps à répondre ; la restauration s’est donc arrêtée

journal.cli.backup.offload.restore.reason.unknown.code = arrêt sans raison indiquée ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = un fichier restauré ne correspond pas au fichier attendu. il est peut-être endommagé

journal.cli.backup.offload.restore.unfinished = la restauration ne s’est pas terminée correctement. réessaie plus tard.

journal.cli.backup.offload.status.heading = libération d’espace par la sauvegarde :

journal.cli.backup.offload.status.invalid = état de la libération d’espace non valide.

journal.cli.backup.offload.status.overflow = dépassement de capacité du total de l’état des médias

journal.cli.backup.offload.use.installed = lance `{ $command_offload_run }` avec la commande { $program } installée.

journal.cli.backup.output.json = impossible de produire la sortie { $json_format }.

journal.cli.backup.pause.already = la sauvegarde est déjà en pause.

journal.cli.backup.pause.complete = sauvegarde en pause. lance `{ $command_resume }` pour la reprendre.

journal.cli.backup.pause.off = la sauvegarde est désactivée. il n’y a rien à mettre en pause.

journal.cli.backup.payload.backend = Type de stockage manquant.

journal.cli.backup.payload.credential = Identifiant manquant : { $key }.

journal.cli.backup.payload.credentials = Identifiants manquants.

journal.cli.backup.payload.recovery.key = Champ manquant : { $key_field }.

journal.cli.backup.payload.repository = Dépôt manquant.

journal.cli.backup.payload.unsupported = Type de stockage non pris en charge.

journal.cli.backup.prune.complete = Purge de conservation terminée.

journal.cli.backup.prune.detail.failure.rclone.unavailable = Échec de la purge : le programme { $rclone_program } est indisponible. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = Échec de la purge : le programme de sauvegarde { $restic_program } est indisponible. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = Échec de la purge : la destination a refusé l’autorisation d’écriture.

journal.cli.backup.prune.failure.auth.failed = Échec de la purge : la clé de sauvegarde n’a pas pu ouvrir la destination.

journal.cli.backup.prune.failure.binding.invalid = échec de la purge : la liaison de ton journal à la sauvegarde chiffrée a été refusée.

journal.cli.backup.prune.failure.binding.superseded = Échec de la purge : une autre copie de ton journal a pris en charge la sauvegarde chiffrée.

journal.cli.backup.prune.failure.broker.error = Échec de la purge : le service de sauvegarde exploité par { $company } n’a pas pu traiter la demande.

journal.cli.backup.prune.failure.broker.unreachable = Échec de la purge : impossible de joindre le service de sauvegarde exploité par { $company }.

journal.cli.backup.prune.failure.bucket.not.found = Échec de la purge : tes identifiants ne permettent pas d’ouvrir le compartiment nommé dans le dépôt.

journal.cli.backup.prune.failure.failed = Échec de la purge : elle s’est arrêtée sur une erreur.

journal.cli.backup.prune.failure.journal.path.unresolved = Échec de la purge : impossible de trouver ton journal.

journal.cli.backup.prune.failure.locked = Échec de la purge : la sauvegarde à cette destination est verrouillée, généralement par une opération en cours ou interrompue.

journal.cli.backup.prune.failure.rclone.unavailable = Échec de la purge : le programme { $rclone_program } est indisponible.

journal.cli.backup.prune.failure.repo.exists = Échec de la purge : il y a déjà une sauvegarde à cette destination.

journal.cli.backup.prune.failure.repo.missing = Échec de la purge : destination de sauvegarde introuvable.

journal.cli.backup.prune.failure.repository.unsupported = Échec de la purge : le dépôt dans tes paramètres de sauvegarde ne commence ni par { $s3_backend } ni par { $b2_backend } comme l’exige son type de stockage.

journal.cli.backup.prune.failure.restic.unavailable = Échec de la purge : le programme de sauvegarde { $restic_program } est indisponible.

journal.cli.backup.prune.failure.timeout = Échec de la purge : l’opération a pris trop de temps et s’est arrêtée.

journal.cli.backup.prune.failure.unknown.code = Échec de la purge : arrêt sans raison indiquée ({ $code }).

journal.cli.backup.prune.failure.unreachable = Échec de la purge : impossible de joindre la destination.

journal.cli.backup.prune.skipped = Purge ignorée (non activée ou non configurée).

journal.cli.backup.recovery.key.missing = Aucune clé de récupération définie.

journal.cli.backup.restore.already.set.up = impossible de démarrer la restauration : ton journal est déjà configuré et ne peut pas être remplacé par la restauration. pour utiliser une sauvegarde, crée un nouveau journal et choisis la restauration pendant la configuration.

journal.cli.backup.restore.complete = restauration terminée : { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = la restauration s’est terminée avec un problème : { $counters } ; la sauvegarde a échoué au contrôle d’intégrité et pourrait être endommagée. ton journal n’est donc pas configuré sur cette sauvegarde ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = la restauration s’est terminée avec un problème : { $counters } ; la vérification effectuée ensuite n’a pas pu confirmer que la sauvegarde est intacte, ton journal n’est donc pas configuré sur cette sauvegarde ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = la restauration s’est terminée avec un problème : { $counters } ; les preuves de restauration sont dégradées ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = la restauration s’est terminée avec un problème : { $counters } ; le résumé de restauration était absent ou mal formé ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = échec de la restauration : { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = échec de la restauration : impossible de reconstruire ton journal à partir des fichiers restaurés ; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = échec de la restauration : impossible de joindre la destination de sauvegarde ; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = échec de la restauration : la destination de sauvegarde n’est pas valide ; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = échec de la restauration : impossible d’enregistrer le journal restauré à sa destination ; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = échec de la restauration : échec de l’analyse complète du journal restauré ; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = échec de la restauration : espace libre insuffisant pour cette restauration, rien n’a changé ; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = échec de la restauration : impossible de vérifier les fichiers restaurés ; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = échec de la restauration : la sauvegarde a échoué au contrôle d’intégrité et pourrait être endommagée. ton journal n’est donc pas configuré sur cette sauvegarde ; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = échec de la restauration : la vérification effectuée ensuite n’a pas pu confirmer que la sauvegarde est intacte, ton journal n’est donc pas encore prêt à être utilisé ; { $counters }. relance la même restauration, ou crée plutôt un nouveau journal.

journal.cli.backup.restore.failure.invalid.key = échec de la restauration : la clé de récupération saisie ne correspond pas à cette sauvegarde ; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = échec de la restauration : ton journal est déjà configuré et ne peut pas être remplacé par la restauration. pour utiliser une sauvegarde, crée un nouveau journal et choisis la restauration pendant la configuration ; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = échec de la restauration : aucune sauvegarde de ton journal trouvée ; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = échec de la restauration : impossible d’enregistrer la confirmation de récupération ; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = échec de la restauration : impossible d’enregistrer la clé de récupération ; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = échec de la restauration : le programme de sauvegarde { $restic_program } est indisponible ; { $counters }.

journal.cli.backup.restore.failure.restore.failed = échec de la restauration : la restauration n’est pas allée au bout ; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = échec de la restauration : impossible d’écrire des fichiers pendant la restauration ; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = échec de la restauration : impossible d’enregistrer le résultat de la restauration ; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = échec de la restauration : la restauration s’est terminée mais il manque son résumé ; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = échec de la restauration : la liste des sauvegardes n’est pas valide ; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = échec de la restauration : impossible de récupérer la liste des sauvegardes ; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = échec de la restauration : impossible de lire la liste des sauvegardes ; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = échec de la restauration : plusieurs sauvegardes correspondaient et aucune n’a pu être choisie automatiquement ; { $counters }.

journal.cli.backup.restore.failure.unknown.code = échec de la restauration : arrêt sans raison indiquée ({ $code }) ; { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = l’instantané "{ $snapshot }" correspond à plusieurs sauvegardes et ne peut pas être choisi pour la restauration.

journal.cli.backup.restore.hosted.choose.cancelled = restauration annulée avant le choix d’une sauvegarde.

journal.cli.backup.restore.hosted.choose.empty = aucune sauvegarde n’a été trouvée pour cette restauration.

journal.cli.backup.restore.hosted.choose.heading = sauvegardes disponibles :

journal.cli.backup.restore.hosted.choose.invalid = saisis un numéro de la liste, un identifiant d’instantané ou { $quit } pour annuler.

journal.cli.backup.restore.hosted.choose.missing = aucune sauvegarde correspondante n’a été trouvée pour l’instantané "{ $snapshot }".

journal.cli.backup.restore.hosted.choose.noninteractive = plusieurs sauvegardes sont disponibles. relance avec { $flag } pour en choisir une.

journal.cli.backup.restore.hosted.choose.prompt = saisis le numéro de la sauvegarde ou l’identifiant d’instantané (ou { $quit } pour annuler) :

journal.cli.backup.restore.hosted.done = restauration terminée.

journal.cli.backup.restore.hosted.done.snapshot = sauvegarde { $snapshot } restaurée.

journal.cli.backup.restore.hosted.error.capability = ton journal n’a pas pu démarrer la session de restauration.

journal.cli.backup.restore.hosted.error.degraded = la restauration s’est terminée avec un problème et demande une vérification.

journal.cli.backup.restore.hosted.error.failed = échec de la restauration.

journal.cli.backup.restore.hosted.error.operation.missing = la restauration a cessé de signaler son état avant d’aboutir.

journal.cli.backup.restore.hosted.error.portal.url = ton journal a renvoyé une URL d’approbation manquante ou non sécurisée.

journal.cli.backup.restore.hosted.error.recovery.mismatch = l’instantané ou le sous-arbre demandé ne correspond pas à la récupération en attente ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = ton journal est en pause pendant une récupération depuis ton propre stockage, pas depuis une sauvegarde chiffrée exploitée par { $company }. exécute plutôt { $cmd }.

journal.cli.backup.restore.hosted.error.recovery.state = ton journal est en pause pour récupération ({ $state }) et ne peut pas démarrer la restauration d’une sauvegarde chiffrée exploitée par { $company } pour l’instant. exécute { $cmd } pour vérifier.

journal.cli.backup.restore.hosted.error.refused = la restauration a été refusée.

journal.cli.backup.restore.hosted.error.subscription = la sauvegarde chiffrée n’est pas encore activée. termine son activation dans le portail des services, puis réessaie la restauration.

journal.cli.backup.restore.hosted.error.timeout = délai d’attente dépassé pour l’approbation de la restauration.

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }restaurer une sauvegarde chiffrée exploitée par { $company } pendant la configuration ou une récupération en pause de cette sauvegarde, via la connexion locale du journal en cours d’exécution.{ $line_break }{ $line_break }options :{ $line_break }  { $flag_file }  lire la clé de récupération depuis un fichier{ $line_break }  { $flag_stdin }        lire la clé de récupération depuis l’entrée standard{ $line_break }  { $flag_snap }           identifiant d’instantané à restaurer (ou vérifier en récupération){ $line_break }  { $flag_sub }       vérifier le sous-arbre attendu{ $line_break }  { $flag_wait }       secondes d’attente pour l’approbation dans le portail des services (900 par défaut){ $line_break }  { $flag_poll }      secondes entre vérifications d’état (2 par défaut){ $line_break }  { $flag_no_qr }                     ne pas afficher de code QR dans le terminal{ $line_break }  { $flag_ascii }                  dessiner le code QR du terminal en ASCII simple{ $line_break }  { $flag_json }                      afficher un résultat JSON unique (le lien d’approbation va sur stderr)

journal.cli.backup.restore.hosted.portal = approuve la restauration dans le portail des services (dans n’importe quel navigateur) : { $url }

journal.cli.backup.restore.hosted.prompt.key = clé de récupération :

journal.cli.backup.restore.hosted.usage.missing.value = valeur manquante pour { $flag }.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } doit être un nombre entier positif de secondes.

journal.cli.backup.restore.hosted.usage.unknown = option ou argument inconnu pour { $cmd } : { $arg }

journal.cli.backup.restore.hosted.waiting = en attente d’approbation dans le portail des services…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = L’enregistrement du résultat a aussi échoué : impossible de reconstruire ton journal à partir des fichiers restaurés.

journal.cli.backup.restore.recording.failure.destination.admission.failed = L’enregistrement du résultat a aussi échoué : impossible de joindre la destination de sauvegarde.

journal.cli.backup.restore.recording.failure.destination.invalid = L’enregistrement du résultat a aussi échoué : la destination de sauvegarde n’est pas valide.

journal.cli.backup.restore.recording.failure.destination.publish.failed = L’enregistrement du résultat a aussi échoué : impossible d’enregistrer le journal restauré à sa destination.

journal.cli.backup.restore.recording.failure.full.scan.failed = L’enregistrement du résultat a aussi échoué : échec de l’analyse complète du journal restauré.

journal.cli.backup.restore.recording.failure.insufficient.free.space = L’enregistrement du résultat a aussi échoué : espace libre insuffisant pour cette restauration, rien n’a changé.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = L’enregistrement du résultat a aussi échoué : impossible de vérifier les fichiers restaurés.

journal.cli.backup.restore.recording.failure.integrity.failed = L’enregistrement du résultat a aussi échoué : la sauvegarde a échoué au contrôle d’intégrité et pourrait être endommagée. Ton journal n’est donc pas configuré sur cette sauvegarde.

journal.cli.backup.restore.recording.failure.integrity.unverified = L’enregistrement du résultat a aussi échoué : la vérification effectuée ensuite n’a pas pu confirmer que la sauvegarde est intacte, ton journal n’est donc pas encore prêt à être utilisé.

journal.cli.backup.restore.recording.failure.invalid.key = L’enregistrement du résultat a aussi échoué : la clé de récupération saisie ne correspond pas à cette sauvegarde.

journal.cli.backup.restore.recording.failure.journal.already.set.up = L’enregistrement du résultat a aussi échoué : ton journal est déjà configuré et ne peut pas être remplacé par la restauration. Pour utiliser une sauvegarde, crée un nouveau journal et choisis la restauration pendant la configuration.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = L’enregistrement du résultat a aussi échoué : aucune sauvegarde de ton journal trouvée.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = L’enregistrement du résultat a aussi échoué : impossible d’enregistrer la confirmation de récupération.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = L’enregistrement du résultat a aussi échoué : impossible d’enregistrer la clé de récupération.

journal.cli.backup.restore.recording.failure.restic.unavailable = L’enregistrement du résultat a aussi échoué : le programme de sauvegarde { $restic_program } est indisponible.

journal.cli.backup.restore.recording.failure.restore.failed = L’enregistrement du résultat a aussi échoué : la restauration n’est pas allée au bout.

journal.cli.backup.restore.recording.failure.restore.io.failed = L’enregistrement du résultat a aussi échoué : impossible d’écrire des fichiers pendant la restauration.

journal.cli.backup.restore.recording.failure.restore.record.failed = L’enregistrement du résultat a aussi échoué : impossible d’enregistrer le résultat de la restauration.

journal.cli.backup.restore.recording.failure.restore.summary.missing = L’enregistrement du résultat a aussi échoué : la restauration s’est terminée mais il manque son résumé.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = L’enregistrement du résultat a aussi échoué : la liste des sauvegardes n’est pas valide.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = L’enregistrement du résultat a aussi échoué : impossible de récupérer la liste des sauvegardes.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = L’enregistrement du résultat a aussi échoué : impossible de lire la liste des sauvegardes.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = L’enregistrement du résultat a aussi échoué : plusieurs sauvegardes correspondaient et aucune n’a pu être choisie automatiquement.

journal.cli.backup.restore.recording.failure.unknown.code = L’enregistrement du résultat a aussi échoué : arrêt sans raison indiquée ({ $code }).

journal.cli.backup.restore.unrecorded = restauration terminée, mais impossible d’enregistrer le résultat : { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = sauvegarde reprise. la prochaine sauvegarde suivra son calendrier habituel.

journal.cli.backup.resume.not.paused = la sauvegarde n’est pas en pause.

journal.cli.backup.rotation.failed = Échec du remplacement de la clé : échec.

journal.cli.backup.rotation.failure.access = Échec du remplacement de la clé : la destination a refusé l’autorisation d’écriture.

journal.cli.backup.rotation.failure.auth.failed = Échec du remplacement de la clé : la clé de sauvegarde n’a pas pu ouvrir la destination.

journal.cli.backup.rotation.failure.binding.invalid = échec du remplacement de la clé : la liaison de ton journal à la sauvegarde chiffrée a été refusée.

journal.cli.backup.rotation.failure.binding.superseded = Échec du remplacement de la clé : une autre copie de ton journal a pris en charge la sauvegarde chiffrée.

journal.cli.backup.rotation.failure.broker.error = Échec du remplacement de la clé : le service de sauvegarde exploité par { $company } n’a pas pu traiter la demande.

journal.cli.backup.rotation.failure.broker.unreachable = Échec du remplacement de la clé : impossible de joindre le service de sauvegarde exploité par { $company }.

journal.cli.backup.rotation.failure.bucket.not.found = Échec du remplacement de la clé : tes identifiants ne permettent pas d’ouvrir le compartiment nommé dans le dépôt.

journal.cli.backup.rotation.failure.failed = Échec du remplacement de la clé : l’opération s’est arrêtée sur une erreur.

journal.cli.backup.rotation.failure.journal.path.unresolved = Échec du remplacement de la clé : impossible de trouver ton journal.

journal.cli.backup.rotation.failure.locked = Échec du remplacement de la clé : la sauvegarde à cette destination est verrouillée, généralement par une opération en cours ou interrompue.

journal.cli.backup.rotation.failure.rclone.unavailable = Échec du remplacement de la clé : le programme { $rclone_program } est indisponible.

journal.cli.backup.rotation.failure.repo.exists = Échec du remplacement de la clé : il y a déjà une sauvegarde à cette destination.

journal.cli.backup.rotation.failure.repo.missing = Échec du remplacement de la clé : destination de sauvegarde introuvable.

journal.cli.backup.rotation.failure.repository.unsupported = Échec du remplacement de la clé : le dépôt dans tes paramètres de sauvegarde ne commence ni par { $s3_backend } ni par { $b2_backend } comme l’exige son type de stockage.

journal.cli.backup.rotation.failure.restic.unavailable = Échec du remplacement de la clé : le programme de sauvegarde { $restic_program } est indisponible.

journal.cli.backup.rotation.failure.timeout = Échec du remplacement de la clé : l’opération a pris trop de temps et s’est arrêtée.

journal.cli.backup.rotation.failure.unknown.code = Échec du remplacement de la clé : arrêt sans raison indiquée ({ $code }).

journal.cli.backup.rotation.failure.unreachable = Échec du remplacement de la clé : impossible de joindre la destination.

journal.cli.backup.rotation.key = Nouvelle clé de récupération (note-la) :{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = Remplacement de la clé de récupération ignoré (sauvegarde non configurée).

journal.cli.backup.run.complete = Sauvegarde terminée (instantané { $snapshot }).

journal.cli.backup.run.failure.access = Échec de la sauvegarde : la destination a refusé l’autorisation d’écriture.

journal.cli.backup.run.failure.auth.failed = Échec de la sauvegarde : la clé de sauvegarde n’a pas pu ouvrir la destination.

journal.cli.backup.run.failure.binding.invalid = échec de la sauvegarde : le lien de ton journal vers la sauvegarde chiffrée a été refusé.

journal.cli.backup.run.failure.binding.superseded = Échec de la sauvegarde : une autre copie de ton journal a pris en charge la sauvegarde chiffrée.

journal.cli.backup.run.failure.broker.error = Échec de la sauvegarde : le service de sauvegarde exploité par { $company } n’a pas pu traiter la demande.

journal.cli.backup.run.failure.broker.unreachable = Échec de la sauvegarde : impossible de joindre le service de sauvegarde exploité par { $company }.

journal.cli.backup.run.failure.bucket.not.found = Échec de la sauvegarde : tes identifiants ne permettent pas d’ouvrir le compartiment nommé par le dépôt.

journal.cli.backup.run.failure.failed = Échec de la sauvegarde : elle s’est arrêtée sur une erreur.


journal.cli.backup.run.failure.journal.path.unresolved = Échec de la sauvegarde : impossible de trouver ton journal.

journal.cli.backup.run.failure.locked = Échec de la sauvegarde : la sauvegarde à cette destination est verrouillée, généralement par une opération en cours ou interrompue.

journal.cli.backup.run.failure.rclone.unavailable = Échec de la sauvegarde : le programme { $rclone_program } est indisponible.

journal.cli.backup.run.failure.repo.exists = Échec de la sauvegarde : il y a déjà une sauvegarde à cette destination.

journal.cli.backup.run.failure.repo.missing = Échec de la sauvegarde : ta destination de sauvegarde est introuvable.

journal.cli.backup.run.failure.repository.unsupported = Échec de la sauvegarde : le dépôt dans tes paramètres de sauvegarde ne commence ni par { $s3_backend } ni par { $b2_backend } comme l’exige son type de stockage.

journal.cli.backup.run.failure.restic.unavailable = Échec de la sauvegarde : le programme de sauvegarde { $restic_program } est indisponible.

journal.cli.backup.run.failure.timeout = Échec de la sauvegarde : l’opération a pris trop de temps et s’est arrêtée.

journal.cli.backup.run.failure.unknown.code = Échec de la sauvegarde : arrêt sans raison indiquée ({ $code }).

journal.cli.backup.run.failure.unreachable = Échec de la sauvegarde : impossible de joindre la destination.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] Sauvegarde partielle (instantané { $snapshot }). Impossible de lire { $count } fichier, absent de la sauvegarde. Lance à nouveau `{ $command }` une fois le problème résolu.
    [many] Sauvegarde partielle (instantané { $snapshot }). Impossible de lire { $count } de fichiers, absents de la sauvegarde. Lance à nouveau `{ $command }` une fois le problème résolu.
   *[other] Sauvegarde partielle (instantané { $snapshot }). Impossible de lire { $count } fichiers, absents de la sauvegarde. Lance à nouveau `{ $command }` une fois le problème résolu.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] Sauvegarde partielle (instantané { $snapshot }). Impossible de lire { $count } fichier, absent de la sauvegarde. Premier problème : { $reason }. Lance à nouveau `{ $command }` une fois le problème résolu.
    [many] Sauvegarde partielle (instantané { $snapshot }). Impossible de lire { $count } de fichiers, absents de la sauvegarde. Premier problème : { $reason }. Lance à nouveau `{ $command }` une fois le problème résolu.
   *[other] Sauvegarde partielle (instantané { $snapshot }). Impossible de lire { $count } fichiers, absents de la sauvegarde. Premier problème : { $reason }. Lance à nouveau `{ $command }` une fois le problème résolu.
}

journal.cli.backup.run.partial.snapshot.unmeasured = Sauvegarde partielle (instantané { $snapshot }). impossible de lire certains fichiers, absents de la sauvegarde. Lance à nouveau `{ $command_run }` une fois le problème résolu.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] Sauvegarde partielle. Impossible de lire { $count } fichier, absent de la sauvegarde. Impossible de confirmer l’instantané. Lance à nouveau `{ $command }` une fois le problème résolu.
    [many] Sauvegarde partielle. Impossible de lire { $count } de fichiers, absents de la sauvegarde. Impossible de confirmer l’instantané. Lance à nouveau `{ $command }` une fois le problème résolu.
   *[other] Sauvegarde partielle. Impossible de lire { $count } fichiers, absents de la sauvegarde. Impossible de confirmer l’instantané. Lance à nouveau `{ $command }` une fois le problème résolu.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] Sauvegarde partielle. Impossible de lire { $count } fichier, absent de la sauvegarde. Impossible de confirmer l’instantané. Premier problème : { $reason }. Lance à nouveau `{ $command }` une fois le problème résolu.
    [many] Sauvegarde partielle. Impossible de lire { $count } de fichiers, absents de la sauvegarde. Impossible de confirmer l’instantané. Premier problème : { $reason }. Lance à nouveau `{ $command }` une fois le problème résolu.
   *[other] Sauvegarde partielle. Impossible de lire { $count } fichiers, absents de la sauvegarde. Impossible de confirmer l’instantané. Premier problème : { $reason }. Lance à nouveau `{ $command }` une fois le problème résolu.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = Sauvegarde partielle. impossible de lire certains fichiers, absents de la sauvegarde. Impossible de confirmer l’instantané. Lance à nouveau `{ $command_run }` une fois le problème résolu.

journal.cli.backup.run.skipped = Sauvegarde ignorée (non activée ou non configurée).

journal.cli.backup.teardown.backup.only.held = ta sauvegarde contient la seule copie de certains de tes médias. aucun changement n’a donc été apporté à la sauvegarde. restaure tout depuis la page de sauvegarde, puis réessaie.

journal.cli.backup.teardown.confirm = Refus de désactiver et de supprimer la sauvegarde sans { $yes_flag }. Cette opération oublie tous les instantanés.

journal.cli.backup.teardown.prelaunch.held = désactiver et supprimer ta sauvegarde n’est pas disponible ici. aucun changement n’a été apporté à la sauvegarde.

journal.cli.backup.usage.destination = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.backup.usage.missing.destination = { $command } : erreur : arguments obligatoires : { $required }

journal.cli.backup.usage.missing.offload = { $command } : erreur : arguments obligatoires : { $required }

journal.cli.backup.usage.missing.recovery.key = { $command } : erreur : arguments obligatoires : { $required }

journal.cli.backup.usage.missing.root = { $command } : erreur : arguments obligatoires : { $required }

journal.cli.backup.usage.offload = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.backup.usage.recovery.key = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.backup.usage.root = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.client.date.short = { $weekday } { $day } { $month }

journal.cli.client.date.short.year = { $weekday } { $day } { $month } ’{ $year }

journal.cli.client.erase.backups.conflict = Erreur : choisis soit { $from_backups }, soit { $skip_backups }, pas les deux.

journal.cli.client.erase.backups.missing = Erreur : la sauvegarde n’est pas configurée. Il n’y a donc aucune sauvegarde d’où retirer cet élément.

journal.cli.client.erase.backups.next = Prochaine étape : retrait de cet élément de tes sauvegardes.

journal.cli.client.erase.backups.resume = Retrait de cet élément de tes sauvegardes à la reprise de la sauvegarde.

journal.cli.client.erase.backups.unchecked = Erreur : ton journal n’a pas pu vérifier tes sauvegardes à l’instant. Réessaie, ou passe { $skip_backups } pour effacer cet élément sans le retirer de tes sauvegardes.

journal.cli.client.error.detail = Erreur : { $detail }

journal.cli.client.error.malformed = impossible de lire la réponse du journal.

journal.cli.client.error.not.set.up = ton journal n’est pas encore configuré. termine la configuration, puis réessaie.

journal.cli.client.error.target.unavailable = impossible de joindre le journal sélectionné. vérifie qu’il est en cours d’exécution et que le socket ou le port lui appartient. pour choisir un port TCP, définis { $variable }.

journal.cli.client.error.target.unavailable.v2 = impossible de joindre le journal sélectionné. assure-toi que ton journal est en cours d’exécution (lance { $up_cmd }, ouvre l’app journal ou vérifie avec { $doctor_cmd }), ou définis { $variable } pour choisir un port TCP. pour connecter un agent de programmation, lance { $mcp_cmd }.

journal.cli.client.error.timeout = Le journal n’a pas répondu à temps.

journal.cli.client.error.unreachable = impossible de joindre ton journal via { $http }.

journal.cli.client.error.unreachable.v2 = impossible de joindre ton journal via { $http }. assure-toi que ton journal est en cours d’exécution (lance { $up_cmd }, ouvre l’app journal ou vérifie avec { $doctor_cmd }). pour connecter un agent de programmation, lance { $mcp_cmd }.

journal.cli.client.error.unreadable = Le journal a renvoyé une erreur illisible.

journal.cli.client.lock.acquire = impossible d’acquérir le verrou du fichier annexe : { $error }

journal.cli.client.lock.open = impossible d’ouvrir le fichier de verrouillage : { $error }

journal.cli.client.missing.argument = Erreur : argument { $argument } manquant

journal.cli.client.network.cli.pair.join.hint = pour associer cet appareil :

journal.cli.client.network.cli.pair.local.network.closed = impossible de commencer l’association. ton journal est fermé aux appareils de ton réseau. lance `{ $call_open }` pour associer un autre appareil sur ton réseau, ou active ton réseau privé pour l’associer via le relais.

journal.cli.client.network.cli.pair.no.lan.address = impossible de commencer l’association. ton journal n’est pas encore joignable à une adresse réseau. active ton réseau privé pour l’associer de n’importe où, ou connecte cet appareil à ton réseau domestique.

journal.cli.client.network.clients.empty = Aucun client autorisé.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  vu pour la dernière fois { $when }

journal.cli.client.network.device.fingerprint.absent = Aucun appareil associé avec l’empreinte { $fingerprint }

journal.cli.client.network.device.label.absent = Aucun appareil associé avec le nom { $label }

journal.cli.client.network.device.label.cleared = Nom de l’appareil : (effacé)

journal.cli.client.network.device.label.set = Nom de l’appareil : { $label }

journal.cli.client.network.devices.empty = Aucun appareil associé pour l’instant.

journal.cli.client.network.devices.seen = - { $label } · ajouté { $added } · vu pour la dernière fois { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = Appareils associés : { $total }

journal.cli.client.network.journal.id = identifiant du journal :     { $id }

journal.cli.client.network.label.options = Erreur : indique soit { $label }, soit { $clear }

journal.cli.client.network.linked.systems.heading = Systèmes associés :

journal.cli.client.network.listen.state = état de { $protocol } : (interroge { $convey } { $path } pour l’état en direct)

journal.cli.client.network.local.network.open = ton journal est ouvert aux appareils de ton réseau. les appareils sur le même réseau peuvent s’y associer directement.

journal.cli.client.network.local.network.this.pc = ton journal est fermé aux appareils de ton réseau. l’app { $brand } sur cet ordinateur peut toujours s’y associer, tout comme les appareils via le relais une fois ton réseau privé activé.

journal.cli.client.network.local.network.windows.asks = windows peut te demander si journal peut utiliser ton réseau. avec un compte standard, il faut l’autorisation d’un compte administrateur. si windows n’a rien demandé et qu’un appareil ne peut toujours pas joindre ton journal, un choix antérieur dans windows bloque peut-être journal. un compte administrateur peut l’autoriser dans { $security }, sous { $firewall }.

journal.cli.client.network.mark.none = l’identité de ton journal est créée quand sa marque est fixée pendant la configuration.

journal.cli.client.network.mark.unavailable = marque de ton journal : indisponible pour l’instant

journal.cli.client.network.observer.pause = { $verb } n’est pas encore disponible.

journal.cli.client.network.operation = opération : { $phase }

journal.cli.client.network.option.float = Erreur : l’option exige une valeur à virgule flottante.

journal.cli.client.network.pair.complete = Demande d’association terminée. L’appareil devrait apparaître dans `{ $command }`.

journal.cli.client.network.pair.device = Appareil : { $device }

journal.cli.client.network.pair.expired = Délai dépassé. Le code d’association a expiré.

journal.cli.client.network.pair.fingerprint = empreinte { $ca } : { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = Marque : { $mark }

journal.cli.client.network.pair.paired = Appareil associé : { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }fingerprint: { $fingerprint }

journal.cli.client.network.pair.wait = En attente du système associé…

journal.cli.client.network.portal.approve = continue pour autoriser → { $url }

journal.cli.client.network.posture.direct = mode d’accès : direct

journal.cli.client.network.posture.private = mode d’accès : réseau privé

journal.cli.client.network.private.enrolled = inscription : oui

journal.cli.client.network.private.link.needs.subscription = ton réseau privé est encore désactivé. ton consentement a été enregistré. termine l’activation dans le portail des services, puis réactive-le ici :

journal.cli.client.network.private.link.setting.up = configuration de ton réseau privé en cours...

journal.cli.client.network.private.link.subscribing = ton réseau privé est encore désactivé. ton consentement a été enregistré. termine l’activation dans le portail des services dans l’heure et ton journal la prendra en compte automatiquement :

journal.cli.client.network.private.state.enabled = état : activé

journal.cli.client.network.private.state.inconsistent = état : réparation nécessaire

journal.cli.client.network.private.state.not.enabled = état : désactivé

journal.cli.client.network.private.state.other = état : { $state }

journal.cli.client.network.private.state.unknown = état : inconnu

journal.cli.client.network.private.unenrolled = inscription : non

journal.cli.client.network.reach.direct = Mode d’accès : direct

journal.cli.client.network.reach.private = Mode d’accès : réseau privé

journal.cli.client.network.relay.url = URL du relais : { $url }

journal.cli.client.network.role.invalid = rôle non valide ; valeurs attendues : { $phone }, { $observer }

journal.cli.client.network.status.enrolled = Inscription :  oui

journal.cli.client.network.status.network.enabled = Réseau privé : activé

journal.cli.client.network.status.network.inconsistent = Réseau privé : réparation nécessaire

journal.cli.client.network.status.network.not.enabled = Réseau privé : désactivé

journal.cli.client.network.status.network.other = Réseau privé : { $state }

journal.cli.client.network.status.network.unknown = Réseau privé : inconnu

journal.cli.client.network.status.relay = URL du relais : { $url }

journal.cli.client.network.status.relay.absent = URL du relais : aucune

journal.cli.client.network.status.unenrolled = Inscription :  non

journal.cli.client.network.time.day = { $quantity ->
    [one] il y a { $quantity } jour
    [many] il y a { $quantity } de jours
   *[other] il y a { $quantity } jours
}

journal.cli.client.network.time.hour = { $quantity ->
    [one] il y a { $quantity } heure
    [many] il y a { $quantity } d’heures
   *[other] il y a { $quantity } heures
}

journal.cli.client.network.time.minute = { $quantity ->
    [one] il y a { $quantity } minute
    [many] il y a { $quantity } de minutes
   *[other] il y a { $quantity } minutes
}

journal.cli.client.network.time.month = { $quantity ->
    [one] il y a { $quantity } mois
    [many] il y a { $quantity } de mois
   *[other] il y a { $quantity } mois
}

journal.cli.client.network.time.second = { $quantity ->
    [one] il y a { $quantity } seconde
    [many] il y a { $quantity } de secondes
   *[other] il y a { $quantity } secondes
}

journal.cli.client.network.time.week = { $quantity ->
    [one] il y a { $quantity } semaine
    [many] il y a { $quantity } de semaines
   *[other] il y a { $quantity } semaines
}

journal.cli.client.network.timeout.integer = Erreur : l’option { $flag } exige un entier.

journal.cli.client.network.unpaired = Appareil dissocié.

journal.cli.client.option.required = Erreur : l’option { $option } est obligatoire.

journal.cli.client.option.unknown = Erreur : option inconnue { $option }.

journal.cli.client.option.value = Erreur : l’option { $option } exige un argument.

journal.cli.client.port.invalid = { $variable } doit être un entier de 1 à 65535.

journal.cli.client.qr.too.large = le lien est trop long pour être affiché sous forme de code { $qr } dans le terminal ; copie le lien ci-dessus.

journal.cli.client.stdin.read = échec de lecture de { $input } dans { $brand } natif : { $error }

journal.cli.client.transport.timeout = { $method } { $path } a dépassé le délai local de { $service } (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } a dépassé le délai local de { $service } (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = "{ $name }" a été placé dans la corbeille.

journal.cli.client.trash.moved.day = "{ $name }" a été placé dans la corbeille. Il sera effacé { $day } à moins d’être récupéré.

journal.cli.client.trash.moved.failed = "{ $name }" a été placé dans la corbeille. Impossible de l’effacer maintenant.

journal.cli.client.trash.moved.failed.day = "{ $name }" a été placé dans la corbeille. Impossible de l’effacer maintenant. Il sera effacé { $day } à moins d’être récupéré.

journal.cli.importer.arg.archive.conflict.commands = arguments non reconnus : commandes d’archive audio incompatibles

journal.cli.importer.arg.archive.conflict.flags = arguments non reconnus : options d’archive audio incompatibles

journal.cli.importer.arg.archive.identity.scope = --archive-identity s’utilise uniquement avec --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity doit être une identité SHA-256

journal.cli.importer.arg.error = solstone journal importer : erreur : { $detail }

journal.cli.importer.arg.expected.one = argument { $argument } : un argument attendu

journal.cli.importer.arg.facet.scope = --facet s’utilise uniquement pour importer un fichier audio ou texte, ou des données du corps

journal.cli.importer.arg.invalid.int = argument { $flag } : entier non valide : "{ $value }"

journal.cli.importer.arg.media.required = argument obligatoire : media

journal.cli.importer.arg.offset.limit.scope = arguments non reconnus : --offset/--limit s’utilisent uniquement avec --audio-archive-members

journal.cli.importer.arg.resume.scope = arguments non reconnus : --resume s’utilise uniquement avec --audio-archive

journal.cli.importer.arg.source.zone.scope = arguments non reconnus : --source-zone s’utilise uniquement avec --audio-archive

journal.cli.importer.arg.unrecognized = arguments non reconnus : { $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = archive { $run_id } : { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = l’archive a changé depuis l’aperçu. affiche un nouvel aperçu

journal.cli.importer.audio.archive.complete.line2 = enregistré { $parts } dans { $tiles } ; { $pending } en attente de traitement, { $processed } traitées, { $unavailable } indisponibles, { $rejected } refusées

journal.cli.importer.audio.archive.dry.run.resume = utilise --audio-archive-status pour examiner une importation admise

journal.cli.importer.audio.archive.failed = échec de l’archive audio : { $error }

journal.cli.importer.audio.archive.folder.needs.zone = un dossier exige --source-zone

journal.cli.importer.audio.archive.left.out.header = omis :

journal.cli.importer.audio.archive.left.out.inline = omis : { $counts }

journal.cli.importer.audio.archive.members.failed = impossible de lister les membres de l’archive audio : { $error }

journal.cli.importer.audio.archive.members.summary = membres de l’archive audio : run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = aperçu de l’archive audio : { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = enregistrement : { $saved } sur { $total } ({ $tiles })

journal.cli.importer.audio.archive.span.line = période : { $span }

journal.cli.importer.audio.archive.span.none = aucune

journal.cli.importer.audio.archive.span.range = du { $first } au { $last }

journal.cli.importer.audio.archive.status.failed = impossible d’obtenir l’état de l’archive audio : { $error }

journal.cli.importer.audio.archive.status.summary = état de l’archive audio : run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = le fuseau horaire a changé depuis l’aperçu. affiche un nouvel aperçu

journal.cli.importer.audio.complete = Importation audio générique terminée : { $outcome }

journal.cli.importer.audio.dropped.notice = impossible d’importer une partie de cet enregistrement : { $ranges } après le début. les autres parties sont dans ton journal. réimporter le fichier les ajouterait une seconde fois.

journal.cli.importer.audio.dropped.range = de { $start } à { $end }

journal.cli.importer.audio.failed = échec de l’importation audio : { $error }

journal.cli.importer.audio.manifest.failed = l’importation audio a été enregistrée dans ton journal, mais impossible de marquer ce fichier comme importé. si tu le réimportes, il sera ajouté une seconde fois : { $error }

journal.cli.importer.audio.processing.failed = échec du traitement de l’importation audio : { $segments }

journal.cli.importer.audio.processing.stalled = le traitement de l’importation audio était encore en cours quand l’importateur a cessé d’attendre : { $segments }

journal.cli.importer.audio.runtime.failed = échec de l’exécution de l’importation audio : { $error }

journal.cli.importer.backends.header = Sources synchronisables :

journal.cli.importer.blog.by = par { $value }

journal.cli.importer.blog.choose = choisir…

journal.cli.importer.blog.clock = au passage à l’heure d’hiver, quelle occurrence de cette heure ces entrées doivent-elles utiliser ?

journal.cli.importer.blog.comments = inclure les commentaires avec leurs auteurs

journal.cli.importer.blog.conflict = ajouter aussi cette version de { $value } à ton journal ?

journal.cli.importer.blog.current.mood = humeur notée : { $value }

journal.cli.importer.blog.current.music = musique : { $value }

journal.cli.importer.blog.description = importer les billets et commentaires d’un ancien blog dans ton journal

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = la première occurrence

journal.cli.importer.blog.future = entrées datées dans le futur

journal.cli.importer.blog.kept = ton journal a gardé une copie de ton export de blog

journal.cli.importer.blog.later = la seconde occurrence

journal.cli.importer.blog.links = références médias gardées comme liens : { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = entrées sans date exploitable

journal.cli.importer.blog.missingid = entrées sans identifiant

journal.cli.importer.blog.name = nom de ce blog (utilise le même nom pour ses autres exports)

journal.cli.importer.blog.no = non

journal.cli.importer.blog.on = réponse au billet { $value }

journal.cli.importer.blog.originals = garder une copie des médias joints

journal.cli.importer.blog.orphans = réponses sans billet correspondant dans cet export : { $value }

journal.cli.importer.blog.other = un autre site de blogs

journal.cli.importer.blog.partial = continuer sans les éléments listés ci-dessus ?

journal.cli.importer.blog.platform = d’où vient ce blog ?

journal.cli.importer.blog.reply = réponse

journal.cli.importer.blog.revised = autre version de cette entrée

journal.cli.importer.blog.revision = ajouter cette version

journal.cli.importer.blog.skip = ignorer cette version

journal.cli.importer.blog.skipped = entrées ignorées : { $value }

journal.cli.importer.blog.undated = date de réponse inconnue, affichée à la date du billet

journal.cli.importer.blog.unplacedmedia = médias sans billet correspondant

journal.cli.importer.blog.untitled = billet sans titre

journal.cli.importer.blog.yes = oui

journal.cli.importer.blog.zone = fuseau horaire utilisé par le blog

journal.cli.importer.body.apple.already.ran = cette importation a déjà eu lieu. rien n’a été importé. démarre une nouvelle importation depuis la carte Apple Health.

journal.cli.importer.body.apple.card.only = --import-id sert uniquement à enregistrer un export Apple Health depuis sa carte. rien n’a été importé.

journal.cli.importer.body.apple.preview.intro = ceci ressemble à un export Apple Health. données lues si tu l’enregistres : { $head } et { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] si tu réponds oui, jusqu’à { $count } élément déjà listé dans une autre facette pourrait être déplacé.
    [many] si tu réponds oui, jusqu’à { $count } d’éléments déjà listés dans une autre facette pourraient être déplacés.
   *[other] si tu réponds oui, jusqu’à { $count } éléments déjà listés dans une autre facette pourraient être déplacés.
}

journal.cli.importer.body.apple.preview.span = l’export va du { $first } au { $last } : { $workouts }, { $nights } (d’après les phases de sommeil), { $mindful }, { $readings }, { $daily } et { $logged }.

journal.cli.importer.body.apple.reads.daily = totaux quotidiens, comme les pas et la distance

journal.cli.importer.body.apple.reads.logged = entrées consignées, comme les repas et les symptômes

journal.cli.importer.body.apple.reads.mindful = minutes de pleine conscience

journal.cli.importer.body.apple.reads.readings = fréquence cardiaque et autres mesures

journal.cli.importer.body.apple.reads.sleep = sommeil

journal.cli.importer.body.apple.reads.workouts = entraînements

journal.cli.importer.body.apple.unknown.import = aucune importation ne correspond à --import-id. rien n’a été importé.

journal.cli.importer.body.apple.whole = une importation Apple Health lit toujours l’export complet et n’accepte donc ni --date-from, ni --date-to, ni --force. rien n’a été enregistré. relance sans ces options.

journal.cli.importer.body.apple.wrong.export = cette importation ne contient pas cet export. rien n’a été importé.

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] { $count } jour de données du corps était masqué dans l’archive et reste masqué dans ce journal.
    [many] { $count } de jours de données du corps étaient masqués dans l’archive et restent masqués dans ce journal.
    *[other] { $count } jours de données du corps étaient masqués dans l’archive et restent masqués dans ce journal.
    }

journal.cli.importer.body.facet.ask.existing = classer tes entraînements, ton sommeil et tes autres données du corps dans la facette que tu as nommée { $facet } ?

journal.cli.importer.body.facet.ask.make.body = créer une facette corps pour tes entraînements, ton sommeil et tes autres données du corps ?

journal.cli.importer.body.facet.ask.unmute = ta facette corps est en pause. la réactiver pour tes entraînements, ton sommeil et tes autres données du corps ?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] si tu réponds oui, jusqu’à { $count } élément déjà listé dans la vue des activités peut être déplacé depuis { $from }.
    [many] si tu réponds oui, jusqu’à { $count } d’éléments déjà listés dans la vue des activités peuvent être déplacés depuis { $from }.
   *[other] si tu réponds oui, jusqu’à { $count } éléments déjà listés dans la vue des activités peuvent être déplacés depuis { $from }.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] si tu réponds oui, { $count } entraînement déjà classé sera déplacé depuis { $from }.
    [many] si tu réponds oui, { $count } d’entraînements déjà classés seront déplacés depuis { $from }.
   *[other] si tu réponds oui, { $count } entraînements déjà classés seront déplacés depuis { $from }.
}

journal.cli.importer.body.facet.no.means.body = si tu réponds non, les nouveaux entraînements et le sommeil ne sont pas listés dans la vue des activités, et les agents limités à certaines facettes ne les voient pas. la recherche et la vue corps les affichent toujours.

journal.cli.importer.body.facet.no.means.strava = si tu réponds non, les nouveaux entraînements ne sont pas listés dans la vue des activités, aucune personne ni aucun objet n’en provient, et les agents limités à certaines facettes ne les voient pas. la recherche et la vue corps les affichent toujours.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = impossible d’enregistrer ta réponse : { $error }

journal.cli.importer.body.oura.bad.date = { $flag } attend une date comme 2026-01-31, et { $text } n’en est pas une. rien n’a été lu.

journal.cli.importer.body.oura.date.to.needs.from = --date-to doit être accompagné de --date-from. rien n’a été lu.

journal.cli.importer.body.oura.range.future = cette période va au-delà d’aujourd’hui et Oura n’a encore aucune donnée pour ces dates. rien n’a été lu.

journal.cli.importer.body.oura.window.conflict = utilise --window-days ou des dates, pas les deux. rien n’a été lu.

journal.cli.importer.body.oura.window.zero = --window-days exige au moins un jour. rien n’a été lu.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] { $count } heure de données { $source } pourrait s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.
    [many] { $count } d’heures de données { $source } pourraient s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.
   *[other] { $count } heures de données { $source } pourraient s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.
}

journal.cli.importer.body.zones.under.hour = moins d’une heure de données { $source } pourrait s’afficher au mauvais horaire : ces données ont été enregistrées dans un autre fuseau horaire que celui conservé par ce journal pour { $source }.

journal.cli.importer.connect.available = Sources auxquelles se connecter : oura, plaud

journal.cli.importer.connect.oura.both.required = Oura exige l’identifiant client et le secret client. Rien n’a été enregistré.

journal.cli.importer.connect.oura.done = La connexion à Oura est active et enregistrée dans les paramètres de ce journal.

journal.cli.importer.connect.oura.scopes = autorisations demandées : { $scopes }

journal.cli.importer.connect.unknown.backend = Source inconnue pour la connexion : { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    [one] { $count } personne participante distincte
    [many] { $count } de personnes participantes distinctes
   *[other] { $count } personnes participantes distinctes
}

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] { $count } évènement de calendrier
    [many] { $count } d’évènements de calendrier
   *[other] { $count } évènements de calendrier
}

journal.cli.importer.count.conversation = { $quantity ->
    [one] { $count } conversation
    [many] { $count } de conversations
   *[other] { $count } conversations
}

journal.cli.importer.count.daily.total = { $quantity ->
    [one] { $count } total quotidien
    [many] { $count } de totaux quotidiens
   *[other] { $count } totaux quotidiens
}

journal.cli.importer.count.day = { $quantity ->
    [one] { $count } jour
    [many] { $count } de jours
   *[other] { $count } jours
}

journal.cli.importer.count.entity = { $quantity ->
    [one] { $count } entité
    [many] { $count } d’entités
   *[other] { $count } entités
}

journal.cli.importer.count.event = { $quantity ->
    [one] { $count } évènement
    [many] { $count } d’évènements
   *[other] { $count } évènements
}

journal.cli.importer.count.facet = { $quantity ->
    [one] { $count } facette
    [many] { $count } de facettes
   *[other] { $count } facettes
}

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] { $count } entrée consignée
    [many] { $count } d’entrées consignées
   *[other] { $count } entrées consignées
}

journal.cli.importer.count.member = { $quantity ->
    [one] { $count } membre
    [many] { $count } de membres
   *[other] { $count } membres
}

journal.cli.importer.count.message = { $quantity ->
    [one] { $count } message
    [many] { $count } de messages
   *[other] { $count } messages
}

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] { $count } séance de pleine conscience
    [many] { $count } de séances de pleine conscience
   *[other] { $count } séances de pleine conscience
}

journal.cli.importer.count.night = { $quantity ->
    [one] { $count } nuit
    [many] { $count } de nuits
   *[other] { $count } nuits
}

journal.cli.importer.count.part = { $quantity ->
    [one] { $count } partie
    [many] { $count } de parties
   *[other] { $count } parties
}

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] { $count } document
    [many] { $count } de documents
   *[other] { $count } documents
}

journal.cli.importer.count.reading = { $quantity ->
    [one] { $count } mesure
    [many] { $count } de mesures
   *[other] { $count } mesures
}

journal.cli.importer.count.recording = { $quantity ->
    [one] { $count } enregistrement
    [many] { $count } d’enregistrements
   *[other] { $count } enregistrements
}

journal.cli.importer.count.segment = { $quantity ->
    [one] { $count } segment
    [many] { $count } de segments
   *[other] { $count } segments
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] { $count } octet source
    [many] { $count } d’octets source
   *[other] { $count } octets source
}

journal.cli.importer.count.tile = { $quantity ->
    [one] { $count } bloc audio
    [many] { $count } de blocs audio
   *[other] { $count } blocs audio
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] { $count } page au total
    [many] { $count } de pages au total
   *[other] { $count } pages au total
}

journal.cli.importer.count.warning = { $quantity ->
    [one] { $count } avertissement
    [many] { $count } d’avertissements
   *[other] { $count } avertissements
}

journal.cli.importer.count.workout = { $quantity ->
    [one] { $count } entraînement
    [many] { $count } d’entraînements
   *[other] { $count } entraînements
}

journal.cli.importer.desktop.exe.no.parent = l’exécutable en cours n’a pas de répertoire parent

journal.cli.importer.desktop.missing.sibling = exécutable voisin manquant : { $path }

journal.cli.importer.embedded.body.refusal = Les exports Apple Health et les données Oura sont importés par un journal sur un ordinateur, donc rien n’a été importé.

journal.cli.importer.error.apple.inspect = impossible d’examiner l’export Apple Health ; réessaie avec un export valide

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" ne fait pas partie de tes facettes actives. rien n’a été importé. facettes actives : { $enabled }

journal.cli.importer.error.facet.scope = --facet s’applique uniquement à un fichier audio, à un fichier texte brut ou à une importation de données du corps. rien n’a été importé ; relance sans cette option

journal.cli.importer.error.facets.unreadable = impossible de lire tes facettes. rien n’a été importé : { $error }

journal.cli.importer.error.no.facet.conflict = argument --no-facet : incompatible avec l’argument --facet

journal.cli.importer.error.no.facet.scope = --no-facet s’applique uniquement à une importation de données du corps. rien n’a été importé ; relance sans cette option

journal.cli.importer.error.preview.failed = impossible de prévisualiser l’importation : { $error }

journal.cli.importer.error.stopped = importation arrêtée

journal.cli.importer.error.timestamp.format = la date et l’heure doivent être au format YYYYMMDD_HHMMSS

journal.cli.importer.error.timestamp.format.offset = la date et l’heure doivent être au format YYYYMMDD_HHMMSS, ou inclure le décalage horaire, par exemple 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = source d’importation inconnue : { $source }

journal.cli.importer.error.zone.changed.preview = le fuseau horaire a changé depuis l’aperçu. affiche un nouvel aperçu avant d’importer

journal.cli.importer.facebook.added = éléments ajoutés : { $value }

journal.cli.importer.facebook.album = photos ajoutées à Facebook

journal.cli.importer.facebook.albumpicturesadded = photos incluses qui sont uniquement dans tes albums, chacune classée à la date de son ajout à Facebook : { $value }

journal.cli.importer.facebook.albumpicturesleft = photos de tes albums ignorées, car ton journal n’a pas pu déterminer lesquelles sont aussi dans tes publications : { $value }

journal.cli.importer.facebook.already = déjà importés auparavant : { $value }

journal.cli.importer.facebook.archived = publication Facebook archivée

journal.cli.importer.facebook.chatpicturesadded = photos incluses avec tes discussions : { $value }

journal.cli.importer.facebook.chatpicturesheld = photos de discussions non ajoutées car elles ou leurs messages ont déjà été importés : { $value }

journal.cli.importer.facebook.chatpicturesleft = photos de discussions laissées de côté car ton journal ne sait pas avec certitude de quelle discussion ou de quel message elles viennent : { $value }

journal.cli.importer.facebook.chatpicturesover = photos laissées de côté car seules 20 peuvent être importées par tranche de cinq minutes d’une discussion : { $value }

journal.cli.importer.facebook.chats = discussions Messenger, non importées : { $value }

journal.cli.importer.facebook.comment = commentaire Facebook

journal.cli.importer.facebook.dated = date que tu as indiquée : { $value }

journal.cli.importer.facebook.description = importer tes publications, commentaires, évènements et discussions Messenger depuis un export Facebook

journal.cli.importer.facebook.edited = modifiés depuis leur première importation, gardés tels qu’ils étaient : { $value }

journal.cli.importer.facebook.event = évènement Facebook

journal.cli.importer.facebook.friend = nouvelle amitié Facebook

journal.cli.importer.facebook.going = tu as indiqué que tu participais

journal.cli.importer.facebook.group = groupe : { $value }

journal.cli.importer.facebook.groupcomment = commentaire dans un groupe Facebook

journal.cli.importer.facebook.groupjoin = groupe Facebook rejoint

journal.cli.importer.facebook.grouppost = publication dans un groupe Facebook

journal.cli.importer.facebook.held = est-ce une discussion déjà importée, ou une autre discussion de cet export ? { $value }

journal.cli.importer.facebook.heldchoose = pas de réponse, la laisser de côté

journal.cli.importer.facebook.heldlater = autres discussions à vérifier avec toi, laissées de côté : { $value }. réimporte cet export pour répondre à leur sujet.

journal.cli.importer.facebook.heldseparate = non, une discussion distincte

journal.cli.importer.facebook.heldthat = oui, la même discussion que { $value }

journal.cli.importer.facebook.heldwaiting = discussions laissées de côté en attendant ta réponse : { $value }

journal.cli.importer.facebook.hosted = tu as organisé cet évènement

journal.cli.importer.facebook.html = cet export est au format HTML. exporte à nouveau tes informations et choisis le format JSON.

journal.cli.importer.facebook.inalbum = album : { $value }

journal.cli.importer.facebook.media = photos, vidéos et fichiers audio, non importés : { $value }

journal.cli.importer.facebook.mediaonly = ce ZIP ne contient que des photos et des vidéos. dans la vue d’importation, commence par le ZIP qui contient tes publications ou tes discussions, puis ajoute le ZIP de photos et de vidéos avant de lancer l’importation.

journal.cli.importer.facebook.messages = messages à ajouter : { $value }

journal.cli.importer.facebook.messagesadded = messages ajoutés : { $value }

journal.cli.importer.facebook.messagesalready = messages déjà importés auparavant : { $value }

journal.cli.importer.facebook.messagesedited = messages modifiés depuis leur première importation, gardés tels qu’ils étaient : { $value }

journal.cli.importer.facebook.messagesundated = messages laissés de côté, faute de date exploitable : { $value }

journal.cli.importer.facebook.newchats = discussions Messenger avec des messages à ajouter : { $value }

journal.cli.importer.facebook.nothing = cet export ne contient aucune publication, aucun commentaire, aucun évènement ni aucune discussion à importer.

journal.cli.importer.facebook.notyours = discussions où tu n’as jamais écrit, laissées de côté : { $value }

journal.cli.importer.facebook.otherpage = publication Facebook sur une autre page ou un autre profil

journal.cli.importer.facebook.otherpeople = publications d’autres personnes sur ton profil, laissées de côté : { $value }

journal.cli.importer.facebook.partial = continuer sans les fichiers qui n’ont pas pu être lus

journal.cli.importer.facebook.picturechoice = photos de tes publications et de tes albums

journal.cli.importer.facebook.picturechoicechats = photos de cet export

journal.cli.importer.facebook.pictures = photos et vidéos non importées : { $value }

journal.cli.importer.facebook.picturesadded = photos incluses avec tes publications : { $value }

journal.cli.importer.facebook.pictureselsewhere = photos non trouvées, mais peut-être dans un autre ZIP de cet export : { $value }

journal.cli.importer.facebook.picturesheld = photos non ajoutées, car leurs publications ont déjà été importées : { $value }

journal.cli.importer.facebook.picturesinchats = importer de petites copies des photos de tes publications, de tes albums et des discussions que tu importes

journal.cli.importer.facebook.picturesmissing = photos ignorées, car elles n’ont pas été trouvées : { $value }

journal.cli.importer.facebook.picturesnone = ne pas les importer

journal.cli.importer.facebook.picturesnoroom = l’ordinateur de ton journal n’a pas assez d’espace libre pour ces photos. libère de l’espace ou n’importe pas les photos.

journal.cli.importer.facebook.picturesonposts = importer de petites copies des photos de tes publications et de tes albums

journal.cli.importer.facebook.picturesover = photos ignorées, car cinq minutes de publications sont limitées à 20 photos : { $value }

journal.cli.importer.facebook.picturesposts = importer de petites copies

journal.cli.importer.facebook.picturesunusable = photos ignorées, car trop grandes, animées ou illisibles : { $value }

journal.cli.importer.facebook.place = lieu : { $value }

journal.cli.importer.facebook.post = publication Facebook

journal.cli.importer.facebook.reach = jusqu’où remonter pour importer les discussions Messenger

journal.cli.importer.facebook.reachall = tout

journal.cli.importer.facebook.reachchoose = choisis jusqu’où remonter

journal.cli.importer.facebook.reachfive = les 5 dernières années

journal.cli.importer.facebook.reachnone = ne pas importer les discussions

journal.cli.importer.facebook.reachone = la dernière année

journal.cli.importer.facebook.reachthree = les 3 dernières années

journal.cli.importer.facebook.reaction = réaction Facebook

journal.cli.importer.facebook.reel = reel Facebook

journal.cli.importer.facebook.several = ce ZIP contient plusieurs exports Facebook. importe chaque export dans son propre ZIP.

journal.cli.importer.facebook.small = inclure les réactions, les nouveaux amis et les groupes rejoints

journal.cli.importer.facebook.smallfound = réactions, nouveaux amis et groupes rejoints, laissés de côté : { $value }

journal.cli.importer.facebook.span = dates dans cet export : { $value }

journal.cli.importer.facebook.story = story Facebook

journal.cli.importer.facebook.trash = publications dans ta corbeille Facebook, laissées de côté : { $value }

journal.cli.importer.facebook.twoyou = discussion laissée de côté, car deux personnes y portent ton nom : { $value }

journal.cli.importer.facebook.undated = éléments laissés de côté, faute de date exploitable : { $value }

journal.cli.importer.facebook.unnamed = discussion sans nom

journal.cli.importer.facebook.unreadable = impossible de lire ces fichiers : { $value }

journal.cli.importer.facebook.unrecognized = éléments laissés de côté, car le journal ne sait pas encore les lire : { $value }

journal.cli.importer.facebook.unsent = messages retirés, laissés de côté : { $value }

journal.cli.importer.facebook.upcoming = évènements à venir, laissés de côté : { $value }. importe un export plus récent pour les ajouter.

journal.cli.importer.facebook.who = quel est ton nom dans ces discussions ?

journal.cli.importer.facebook.whochoose = choisis ton nom

journal.cli.importer.facebook.whosure = { $value } (dans toutes les discussions)

journal.cli.importer.facebook.with = personnes identifiées : { $value }

journal.cli.importer.facebook.wordless = messages sans texte, comme les photos et les autocollants, laissés de côté : { $value }

journal.cli.importer.facebook.yourname = ton nom dans ces discussions : { $value }

journal.cli.importer.force.day.notice = remarque : ce fichier date du { $fresh } et une importation précédente a utilisé le { $stored }. cette importation avec --force utilisera le { $planned }. les segments existants ne sont pas déplacés.

journal.cli.importer.force.pdf.day.notice = remarque : le nom de ce fichier indique le { $fresh } et une importation précédente a utilisé le { $stored }. les dates du PDF lui-même peuvent déterminer un autre jour. utilise --timestamp pour définir sa date. les segments existants ne sont pas déplacés.

journal.cli.importer.generic.text.complete = Importation de texte générique terminée : segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = aucun horaire de tour de parole dans ce fichier. il a été importé dans un seul segment à l’heure de début de l’importation, avec chaque ligne telle qu’écrite.

journal.cli.importer.generic.text.untimed.line2 = si tes transcriptions indiquent l’heure dans un format que le journal ne lit pas encore, demande-nous de l’ajouter : { $url }

journal.cli.importer.help.opt.archive.members = { $indent }Lister les membres d’une importation d’archive audio (avec --offset et --limit)

journal.cli.importer.help.opt.archive.status = { $indent }Afficher un état succinct d’une importation d’archive audio

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Importer un dossier d’enregistrements Ogg Opus ou un manifeste JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }Dossier : noms de fichiers Limitless et --source-zone obligatoires.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }Manifeste : { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }Ou utilise local_civil et source_zone pour l’heure d’un membre.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }Les chemins sont absolus ou relatifs au manifeste.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }Les heures explicites du manifeste priment sur les noms des fichiers.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }Prend en charge les fichiers Ogg Opus mono ou stéréo à flux unique ; les autres conteneurs sont exclus.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }Affiche le volume avant l’enregistrement ; --dry-run n’enregistre rien.

journal.cli.importer.help.opt.auto = { $indent }--auto                utiliser l’horodatage détecté

journal.cli.importer.help.opt.backends = { $indent }--backends            Lister les sources d’importation pouvant être synchronisées

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   Autoriser cette exécution à enregistrer des données sensibles importées sur le corps

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            Activer les logs de débogage

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  Ignorer le fichier si aucune date ne peut y être lue (code de sortie 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }au lieu de signaler un échec

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             Afficher ce qui serait importé sans écrire dans le journal

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         Classer ce fichier audio ou texte ou cet import de données du corps dans FACET,

journal.cli.importer.help.opt.facet.line2 = { $indent }une de tes facettes actives, au lieu de laisser ton journal choisir

journal.cli.importer.help.opt.facet.line3 = { $indent }(pour un import de données du corps : ta facette mémorisée ou aucune)

journal.cli.importer.help.opt.force = { $indent }--force               Réimporter. Les segments précédents restent et l’enregistrement est conservé deux fois. Les sources de données du corps créent une importation distincte

journal.cli.importer.help.opt.help = { $indent }-h, --help            afficher cette aide et quitter

journal.cli.importer.help.opt.json.line1 = { $indent }--json                Afficher les résultats en JSON ; l’enregistrement d’archives produit des objets de progression

journal.cli.importer.help.opt.json.line2 = { $indent }et un résultat final, à raison d’un objet JSON par ligne.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         Nombre maximal de membres à lister (100 par défaut, 1000 au maximum)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      Lister les importateurs de fichiers disponibles

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            Classer cet import de données du corps sans facette, quel que soit

journal.cli.importer.help.opt.no.facet.line2 = { $indent }le choix par défaut mémorisé

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       Position du premier membre à lister

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    Compléter les parties non enregistrées du plan figé d’une archive audio

journal.cli.importer.help.opt.save = { $indent }--save                Avec --sync : télécharger et importer les nouveaux fichiers (simulation par défaut)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       Obligatoire pour les formats classés (ics, export de conversations, image, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    Fuseau horaire des dossiers d’archives audio ou des heures civiles (par exemple America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }Pour un fichier .txt/.md générique, utilise cette option ou --auto pour adopter la date et l’heure détectées (--timestamp YYYYMMDD_HHMMSS, ou une date et une heure avec leur décalage, par exemple 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         Activer la sortie détaillée

journal.cli.importer.help.options.header = options :

journal.cli.importer.help.positional.header = arguments positionnels :

journal.cli.importer.help.positional.media = { $indent }media                 Chemin du fichier audio ou texte

journal.cli.importer.help.summary = Importer un fichier multimédia dans le journal

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = notes et entrées ajoutées : { $value }

journal.cli.importer.keep.additional = autres détails trouvés dans ces notes : { $value }

journal.cli.importer.keep.already = notes déjà dans ton journal : { $value }

journal.cli.importer.keep.archived = inclure les notes archivées

journal.cli.importer.keep.calendar = pour importer des calendriers, choisis l’importation de calendrier.

journal.cli.importer.keep.description = importer des notes Google Keep depuis un ZIP Google Takeout

journal.cli.importer.keep.keep.attachments = garder une copie des pièces jointes

journal.cli.importer.keep.labels = libellés dans cet export : { $value }

journal.cli.importer.keep.match = comment le journal doit-il ajouter { $value } ?

journal.cli.importer.keep.media.failed = impossible de lire { $value }. ton téléversement reste disponible.

journal.cli.importer.keep.missing = impossible d’importer ces fichiers : { $value }

journal.cli.importer.keep.no = non

journal.cli.importer.keep.other = autres dossiers laissés de côté dans cette importation : { $value }

journal.cli.importer.keep.partial = continuer avec les notes et pièces jointes disponibles

journal.cli.importer.keep.pending = une importation précédente n’est pas encore terminée. réessaie une fois terminée.

journal.cli.importer.keep.product = inclure Google Keep

journal.cli.importer.keep.retained = originaux des pièces jointes conservés : { $value }

journal.cli.importer.keep.retention = ce choix s’applique aux pièces jointes des notes incluses dans cette importation. le journal laisse de côté les autres fichiers du ZIP.

journal.cli.importer.keep.revision.of = ajouter comme modification de { $value }

journal.cli.importer.keep.separate = ajouter comme note distincte

journal.cli.importer.keep.stale = ton importation a changé. vérifie-la à nouveau avant de commencer.

journal.cli.importer.keep.trash = inclure les notes de la corbeille

journal.cli.importer.keep.untitled = note sans titre

journal.cli.importer.keep.yes = oui

journal.cli.importer.linkedin.added = éléments ajoutés : { $value }

journal.cli.importer.linkedin.already = déjà importés auparavant : { $value }

journal.cli.importer.linkedin.article = article LinkedIn

journal.cli.importer.linkedin.articleundated = l’export n’indique pas quand ceci a été publié

journal.cli.importer.linkedin.badrows = éléments laissés de côté, car ils n’ont pas pu être lus : { $value }

journal.cli.importer.linkedin.basic = cet export ne contient aucune publication, aucun commentaire ni aucune réaction. si tu as demandé l’archive de données la plus complète, LinkedIn les envoie dans un second e-mail, jusqu’à deux jours plus tard. importe aussi ce ZIP, et seules les nouveautés seront ajoutées.

journal.cli.importer.linkedin.career = ton profil LinkedIn

journal.cli.importer.linkedin.careernote = ce que ton profil indiquait le { $value }, pas quelque chose qui s’est passé ce jour-là

journal.cli.importer.linkedin.chats = discussions LinkedIn, non importées : { $value }

journal.cli.importer.linkedin.comment = commentaire LinkedIn

journal.cli.importer.linkedin.companyfollow = abonnement à une entreprise sur LinkedIn

journal.cli.importer.linkedin.connectedwith = mise en relation sur LinkedIn avec { $value }

journal.cli.importer.linkedin.connections = nouvelles relations LinkedIn : { $value }

journal.cli.importer.linkedin.course = cours LinkedIn Learning terminé

journal.cli.importer.linkedin.description = importer tes publications, commentaires, relations, évènements et messages depuis un export LinkedIn

journal.cli.importer.linkedin.drafts = brouillons d’articles, laissés de côté : { $value }

journal.cli.importer.linkedin.edited = modifiés depuis leur première importation, gardés tels qu’ils étaient : { $value }

journal.cli.importer.linkedin.endorsementgiven = recommandation de compétence LinkedIn que tu as donnée

journal.cli.importer.linkedin.endorsementreceived = recommandation de compétence LinkedIn que tu as reçue

journal.cli.importer.linkedin.event = évènement LinkedIn

journal.cli.importer.linkedin.eventnote = figure dans tes évènements LinkedIn. l’export n’indique pas si tu y as participé.

journal.cli.importer.linkedin.facts = sur les pages des personnes, afficher la date de mise en relation et le poste indiqué par LinkedIn si l’export le contient

journal.cli.importer.linkedin.jobapplication = candidature LinkedIn

journal.cli.importer.linkedin.jobs = inclure les offres d’emploi auxquelles tu as postulé ou que tu as enregistrées

journal.cli.importer.linkedin.jobsfound = offres d’emploi auxquelles tu as postulé ou que tu as enregistrées, laissées de côté : { $value }

journal.cli.importer.linkedin.left = autres fichiers de cet export, non ouverts : { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn indiquait { $value } au { $day }

journal.cli.importer.linkedin.matched = personnes dans ton journal ayant le même nom complet qu’une relation : { $value }. ce nombre change quand les personnes dans ton journal changent.

journal.cli.importer.linkedin.media = la photo ou la vidéo qui accompagnait ceci n’a pas été importée

journal.cli.importer.linkedin.memberfollow = abonnement LinkedIn

journal.cli.importer.linkedin.messagedrafts = brouillons de messages, laissés de côté : { $value }

journal.cli.importer.linkedin.messagesadded = messages ajoutés : { $value }

journal.cli.importer.linkedin.namelessnotes = notes d’invitation laissées de côté, car l’export n’indique pas à quelle discussion elles appartiennent : { $value }

journal.cli.importer.linkedin.newchats = discussions LinkedIn avec des messages à ajouter : { $value }

journal.cli.importer.linkedin.nothing = ça ne ressemble pas à l’archive de données la plus complète de LinkedIn. demande celle-là et importe son ZIP.

journal.cli.importer.linkedin.partial = continuer sans les fichiers qui n’ont pas pu être lus

journal.cli.importer.linkedin.post = publication LinkedIn

journal.cli.importer.linkedin.reach = jusqu’où remonter pour importer les messages LinkedIn

journal.cli.importer.linkedin.reaction = réaction LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = réaction : bravo

journal.cli.importer.linkedin.reactioncurious = réaction : curieux

journal.cli.importer.linkedin.reactionfunny = réaction : drôle

journal.cli.importer.linkedin.reactioninsightful = réaction : instructif

journal.cli.importer.linkedin.reactionlike = réaction : j’aime

journal.cli.importer.linkedin.reactionlove = réaction : j’adore

journal.cli.importer.linkedin.reactionsupport = réaction : soutien

journal.cli.importer.linkedin.receivedfrom = écrit à ton sujet par { $value } :

journal.cli.importer.linkedin.recommendationgiven = recommandation LinkedIn que tu as écrite

journal.cli.importer.linkedin.recommendationreceived = recommandation LinkedIn à ton sujet

journal.cli.importer.linkedin.repost = republication LinkedIn

journal.cli.importer.linkedin.savedjob = offre d’emploi LinkedIn enregistrée

journal.cli.importer.linkedin.sectioncertification = certifications

journal.cli.importer.linkedin.sectioneducation = formation

journal.cli.importer.linkedin.sectionheadline = titre de profil

journal.cli.importer.linkedin.sectionposition = postes

journal.cli.importer.linkedin.sectionproject = projets

journal.cli.importer.linkedin.sectionpublication = publications

journal.cli.importer.linkedin.sectionskill = compétences

journal.cli.importer.linkedin.sectionsummary = résumé

journal.cli.importer.linkedin.several = ce ZIP contient plusieurs exports LinkedIn. importe chaque export dans son propre ZIP.

journal.cli.importer.linkedin.small = inclure les réactions, votes aux sondages, abonnements, recommandations de compétences et cours terminés

journal.cli.importer.linkedin.smallfound = réactions, votes aux sondages, abonnements, recommandations de compétences et cours terminés, laissés de côté : { $value }

journal.cli.importer.linkedin.span = dates dans cet export : { $value }

journal.cli.importer.linkedin.twoyou = discussion laissée de côté, car deux profils qui y figurent pourraient être le tien : { $value }

journal.cli.importer.linkedin.undated = éléments laissés de côté, faute de date exploitable : { $value }

journal.cli.importer.linkedin.unfollowed = abonnement arrêté depuis

journal.cli.importer.linkedin.unnamed = relations laissées de côté, car l’export n’indique pas leur nom : { $value }

journal.cli.importer.linkedin.unplaced = publications, commentaires, réactions, votes et republications laissés de côté, car leurs horaires ne sont pas fiables : { $value }

journal.cli.importer.linkedin.unplacedmessages = messages laissés de côté, car l’export n’indique pas à quelle discussion ils appartiennent : { $value }

journal.cli.importer.linkedin.unreadable = impossible de lire ces fichiers : { $value }

journal.cli.importer.linkedin.upcoming = évènements à venir, laissés de côté : { $value }. importe un export plus récent pour les ajouter.

journal.cli.importer.linkedin.vote = vote à un sondage LinkedIn

journal.cli.importer.mem.description = importer tes notes et images depuis un export Mem

journal.cli.importer.mem.nothing = ça ne ressemble pas au ZIP que Mem crée quand tu exportes vers ton ordinateur. dans Mem, lance un nouvel export, choisis "My Computer" et importe ce ZIP tel quel.

journal.cli.importer.mem.added = notes ajoutées : { $value }

journal.cli.importer.mem.span = dates de ces notes : { $value }

journal.cli.importer.mem.incomplete = Mem n’a pas pu tout mettre dans cet export. si le ZIP contient un fichier export-report.md, il indique ce qui manque.

journal.cli.importer.mem.already = notes déjà dans ton journal : { $value }

journal.cli.importer.mem.undated = notes laissées de côté, faute de date exploitable : { $value }

journal.cli.importer.mem.unread = notes laissées de côté, car impossibles à lire : { $value }

journal.cli.importer.mem.recordings = enregistrements audio et vidéo laissés de côté : { $value }

journal.cli.importer.mem.files = autres fichiers laissés de côté : { $value }

journal.cli.importer.mem.absent = fichiers liés dans tes notes mais absents du ZIP : { $value }

journal.cli.importer.mem.untitled = note sans titre

journal.cli.importer.mem.linked = depuis le fichier lié { $value } :

journal.cli.importer.mem.collections = collections : { $value }

journal.cli.importer.mem.texts = fichiers texte laissés de côté, car aucune note n’y renvoie : { $value }

journal.cli.importer.list.desc.apple.health = Prévisualiser les données du fichier export.xml d’Apple Health sans écrire dans le journal

journal.cli.importer.list.desc.apple.journal = entrées d’un export Apple Journal

journal.cli.importer.list.desc.chatgpt = Importer des conversations depuis un export de ChatGPT

journal.cli.importer.list.desc.claude = Importer des conversations depuis un export de Claude

journal.cli.importer.list.desc.day.one = entrées et pièces jointes d’un export { $slot1 } { $slot2 }

journal.cli.importer.list.desc.daylio = humeurs, activités et notes d’un export { $slot1 } { $slot2 }

journal.cli.importer.list.desc.document = Importer des documents en extrayant texte et images matricielles au moyen de processus de travail

journal.cli.importer.list.desc.evernote = Notes d’un export Evernote

journal.cli.importer.list.desc.gemini = Importer des conversations depuis un export Gemini ou Bard de Google Takeout

journal.cli.importer.list.desc.ics = Importer les évènements de calendriers ICS ou d’une archive ZIP exportée de Google Agenda

journal.cli.importer.list.desc.image = Importer une image et décrire son contenu avec un modèle visuel

journal.cli.importer.list.desc.journal.archive = Fusionner une archive de journal exportée avec le journal actuel

journal.cli.importer.list.desc.oura = Prévisualiser les documents JSON de l’API Oura v2 (données de test synthétiques ; l’enregistrement est prévu pour une étape ultérieure soumise à validation)

journal.cli.importer.list.desc.strava = Entraînements d’un téléchargement Strava (seul le fichier activities.csv est lu)

journal.cli.importer.list.header = Importateurs de fichiers :

journal.cli.importer.notes.folder.retired = l’importation d’un dossier de notes a été retirée ; un coffre Obsidian rejoint ton journal quand tu l’actives dans l’app solstone sur l’ordinateur où se trouve le coffre

journal.cli.importer.oura.app.needed = ce journal n’est pas encore connecté à une app que tu as enregistrée auprès d’Oura. enregistre-en une, lance `solstone journal importer --connect oura` dans un terminal, puis colle son identifiant client et son secret client. marche à suivre : { $how }

journal.cli.importer.oura.app.prompt.client.id = identifiant client :

journal.cli.importer.oura.app.prompt.client.secret = secret client :

journal.cli.importer.oura.app.prompt.intro = ce journal n’est pas encore connecté à une app que tu as enregistrée auprès d’Oura. pour en connecter une :

journal.cli.importer.oura.app.prompt.note = ils sont conservés dans les paramètres de ce journal et servent uniquement à se connecter à Oura. rien n’est enregistré tant qu’Oura n’a pas donné son accord. marche à suivre : { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. connecte-toi sur https://developer.ouraring.com et crée une app

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. ajoute l’URI de redirection http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. colle l’identifiant client et le secret client de l’app ci-dessous

journal.cli.importer.oura.connect.failed.browser = impossible d’ouvrir un navigateur ici. lance la commande sur l’ordinateur du journal, en dehors d’une session à distance.

journal.cli.importer.oura.connect.failed.callback = la connexion à Oura revient sur le port 8765 de cet ordinateur, mais ce port est déjà utilisé. arrête ce qui l’utilise, puis relance la commande.

journal.cli.importer.oura.connect.failed.declined = la connexion à Oura n’a pas abouti. rien n’a été enregistré.

journal.cli.importer.oura.connect.failed.exchange = Oura n’a pas accepté la connexion. rien n’a été enregistré. vérifie le secret client sur la page de ton app chez Oura, puis relance la commande.

journal.cli.importer.oura.connect.failed.timeout = la connexion à Oura n’a pas abouti dans les cinq minutes. rien n’a été enregistré. relance la commande pour réessayer.

journal.cli.importer.plaud.begin.invalid.redirect = URI de redirection du retour Plaud non valide

journal.cli.importer.plaud.begin.loopback.bind = impossible de lier l’écouteur local de retour de connexion

journal.cli.importer.plaud.begin.random.failed = impossible de générer l’identifiant de connexion

journal.cli.importer.plaud.connect.detail.busy = une autre connexion ou synchronisation est déjà en cours

journal.cli.importer.plaud.connect.detail.callback.invalid = l’adresse de connexion n’était pas valide

journal.cli.importer.plaud.connect.detail.cancelled = connexion annulée

journal.cli.importer.plaud.connect.detail.denied = la connexion n’a pas été autorisée

journal.cli.importer.plaud.connect.detail.exchange.failed = impossible de terminer la connexion

journal.cli.importer.plaud.connect.detail.expired = le délai de la tentative de connexion a expiré

journal.cli.importer.plaud.connect.detail.storage = impossible d’enregistrer la connexion dans ce journal

journal.cli.importer.plaud.connect.done = la connexion à { $provider } est active et enregistrée dans ce journal.

journal.cli.importer.plaud.connect.done.account = la connexion à { $provider } avec le compte { $account } est active et enregistrée dans ce journal.

journal.cli.importer.plaud.connect.failed = impossible de connecter { $provider } : { $detail }

journal.cli.importer.plaud.connect.next = lance { $command } pour importer les enregistrements maintenant, ou active la synchronisation horaire dans les paramètres.

journal.cli.importer.plaud.connect.open = ouvre ce lien pour te connecter à { $provider } :

journal.cli.importer.plaud.connect.retry.url = cette adresse n’était pas celle de la connexion à { $provider }. colle l’adresse complète de la barre de ton navigateur ou termine la connexion dans le navigateur.

journal.cli.importer.plaud.connect.waiting = en attente de la fin de la connexion à { $provider }. si ton navigateur est sur un autre appareil, colle l’adresse finale de sa barre d’adresse et appuie sur Entrée :

journal.cli.importer.plaud.failure.audio.not.ready = le lien de téléchargement audio n’est pas encore prêt ; nouvelle tentative à la prochaine synchronisation

journal.cli.importer.plaud.failure.catalogue = échec du catalogue

journal.cli.importer.plaud.failure.download = échec du téléchargement

journal.cli.importer.plaud.failure.manifest = échec de la correspondance d’importation

journal.cli.importer.plaud.failure.pipeline = échec de l’importation

journal.cli.importer.plaud.failure.temporary.url = impossible d’obtenir l’URL de téléchargement

journal.cli.importer.plaud.failure.token.refused = la connexion a expiré ou a été révoquée ; reconnecte-toi dans les paramètres

journal.cli.importer.plaud.preview.complete = Aperçu de la synchronisation Plaud terminé : files={ $files }

journal.cli.importer.plaud.sync.busy = ton journal vérifie déjà { $provider }. réessaie une fois la vérification terminée.

journal.cli.importer.plaud.sync.missing.credential = données d’authentification Plaud non configurées

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = échec de l’enregistrement de l’état de synchronisation Plaud : { $message }

journal.cli.importer.preview.chatgpt = { $messages } venant d’un export de ChatGPT

journal.cli.importer.preview.claude = { $messages } venant d’un export de conversations Claude

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = Aucun document trouvé

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages } ; { $unreadable } en échec de lecture ({ $failures })

journal.cli.importer.preview.gemini = { $messages } venant d’un export de Gemini

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = Aucun évènement trouvé dans les données ICS

journal.cli.importer.preview.ics.none = Aucune donnée ICS trouvée

journal.cli.importer.preview.image.one = 1 image ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = échec de l’importation de { $source } : { $error } ; impossible d’enregistrer la tentative : { $record_error }

journal.cli.importer.registry.archive.missing.facts = échec de l’importation de { $source } : informations manquantes sur la tentative { $attempt }

journal.cli.importer.registry.archive.missing.provenance = échec de l’importation de { $source } : provenance manquante pour la tentative { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = échec de l’importation de { $source } : impossible d’enregistrer la tentative : { $error }

journal.cli.importer.registry.archive.record.completed.failed = échec de l’importation de { $source } : impossible d’enregistrer la tentative terminée : { $error }

journal.cli.importer.registry.archive.record.merge.failed = échec de l’importation de { $source } : impossible d’enregistrer les résultats de la fusion : { $error }

journal.cli.importer.registry.attempt.superseded = échec de l’importation de { $source } : la tentative { $import_id }:{ $generation } a été remplacée

journal.cli.importer.registry.evernote.attachments.failed = Échec de l’importation Evernote. { $error }

journal.cli.importer.registry.found.nothing = échec de l’importation de { $source } : aucun élément à importer

journal.cli.importer.registry.gemini.folder.unreadable = échec de l’importation Gemini. impossible de lire le dossier d’export enregistré.

journal.cli.importer.registry.originals.choice.unreadable = impossible de lire le choix de conserver les fichiers d’origine. rouvre l’importation pour réessayer.

journal.cli.importer.registry.originals.cleanup.failed = l’importation est enregistrée dans ton journal. impossible de supprimer la copie supplémentaire.

journal.cli.importer.registry.originals.keep.failed = impossible de garder une copie du fichier d’origine. réessaie.

journal.cli.importer.registry.preview.failed = échec de l’aperçu de l’importation : { $error }

journal.cli.importer.registry.strava.discard.failed = impossible de supprimer le téléchargement Strava mis en préparation : { $error }

journal.cli.importer.registry.strava.filing.failed = échec de l’importation de { $source } : impossible de classer les entraînements : { $error }

journal.cli.importer.registry.strava.release.failed = impossible de libérer les entraînements placés à la mauvaise heure

journal.cli.importer.registry.summary.image = 1 image importée

journal.cli.importer.registry.summary.pdf = importation de { $documents } terminée

journal.cli.importer.registry.unconfirmed = l’importation de { $source } a été enregistrée dans ton journal, mais impossible de confirmer que les entrées sont prêtes pour la recherche. relance l’importation

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] { $count } entraînement déjà listé dans la vue des activités passerait de { $from } à la facette de cette importation
    [many] { $count } d’entraînements déjà listés dans la vue des activités passeraient de { $from } à la facette de cette importation
   *[other] { $count } entraînements déjà listés dans la vue des activités passeraient de { $from } à la facette de cette importation
}

journal.cli.importer.size.recordings.across = { $recordings } sur { $days }

journal.cli.importer.size.skipped = ignorés : { $count }

journal.cli.importer.skipped.already = Importation ignorée : ce fichier a déjà été importé. Utilise --force pour l’importer à nouveau

journal.cli.importer.skipped.confirm.date = Importation ignorée : confirme la date du fichier en relançant avec --timestamp ou --auto

journal.cli.importer.skipped.no.date = Importation ignorée : aucune date n’a pu être lue dans le fichier. Indique-en une avec --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.source.archive.already.present = l’importation de { $source } n’a rien fusionné : le contenu de l’archive est déjà présent

journal.cli.importer.source.archive.complete = importation de { $source } terminée : segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = importation de { $source } incomplète : { $detail }

journal.cli.importer.source.complete = importation de { $source } terminée : entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = échec de l’importation de { $source } : { $detail }

journal.cli.importer.source.preview = aperçu de { $source } : date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = export du journal : { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = importation de { $messages } issus de { $conversations } sur { $days }

journal.cli.importer.summary.document = importation de { $documents } sur { $days }, dans { $segments }

journal.cli.importer.summary.ics.base = importation de { $events } sur { $days }

journal.cli.importer.summary.ics.over.limit =  ; { $count } sans affichage à leur date, au-delà des { $limit } dates affichées par importation

journal.cli.importer.summary.ics.reason.invalid = illisibles : { $count }

journal.cli.importer.summary.ics.reason.no.change = { $count } sans heure de modification

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } dans un fuseau horaire inconnu

journal.cli.importer.summary.ics.skipped =  ; { $skipped } sans affichage à leur date ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one]  ; { $count } série récurrente affichée uniquement à ses { $limit } dernières dates
    [many]  ; { $count } de séries récurrentes affichées uniquement à leurs { $limit } dernières dates
   *[other]  ; { $count } séries récurrentes affichées uniquement à leurs { $limit } dernières dates
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one]  ; { $count } série récurrente affichée uniquement à sa première date
    [many]  ; { $count } de séries récurrentes affichées uniquement à leur première date
   *[other]  ; { $count } séries récurrentes affichées uniquement à leur première date
}

journal.cli.importer.summary.image.none = Aucune image lisible trouvée

journal.cli.importer.sync.available = Sources disponibles : { $backends }

journal.cli.importer.sync.complete = synchronisation de { $backend } terminée : saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = Source inconnue pour la synchronisation : { $backend }

journal.cli.importer.text.failed = échec de l’importation de texte : { $error }

journal.cli.importer.text.unconfirmed = l’importation de texte a été enregistrée dans ton journal, mais impossible de confirmer que les entrées sont prêtes pour la recherche. relance l’importation

journal.cli.importer.timestamp.confirm = date et heure détectées : { $timestamp } ; relance avec --timestamp { $timestamp } ou --auto

journal.cli.oauth.callback.failure = la connexion n’a pas abouti. reviens à ton journal et réessaie

journal.cli.oauth.callback.success = connexion établie. tu peux fermer cet onglet et revenir à ton journal

journal.cli.oauth.oura.callback.allowed = tu l’as autorisé dans Oura. tu peux fermer cet onglet ; le terminal dit quand c’est connecté.

journal.cli.oauth.oura.callback.declined = Oura n’a pas été connecté. tu peux fermer cet onglet.

journal.cli.oauth.oura.callback.rejected = Autorisation Oura refusée.

journal.cli.setup.clean.changed.during.service = l’installation a changé pendant la suppression de son service

journal.cli.setup.clean.child.exited = désinstallation du service terminée avec le code { $code }

journal.cli.setup.clean.child.exited.detail = désinstallation du service terminée avec le code { $code } : { $detail }

journal.cli.setup.clean.child.timed.out = désinstallation du service terminée avec le code { $code } (délai dépassé)

journal.cli.setup.clean.child.timed.out.detail = désinstallation du service terminée avec le code { $code } (délai dépassé) : { $detail }

journal.cli.setup.clean.config.invalid.toml = la configuration n’est pas au format TOML valide

journal.cli.setup.clean.config.io = impossible de lire la configuration : { $error }

journal.cli.setup.clean.config.missing.journal = aucune clé journal dans la configuration

journal.cli.setup.clean.config.not.absolute = le chemin du journal dans la configuration n’est pas absolu

journal.cli.setup.clean.config.not.string = la valeur journal de la configuration n’est pas une chaîne

journal.cli.setup.clean.confirm.keep.header = éléments qui seront conservés :

journal.cli.setup.clean.confirm.keep.journal = { $indent }- ton journal : { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- autorisations macos pour le microphone ou l’enregistrement de l’écran

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, sauf les éléments à supprimer indiqués ci-dessus

journal.cli.setup.clean.confirm.keep.python = { $indent }- une installation restante du journal via pip, uv ou pipx

journal.cli.setup.clean.confirm.marker.absent = absent

journal.cli.setup.clean.confirm.service.unavailable = { $indent }emplacement du service indisponible : { $error }

journal.cli.setup.clean.journal.line = journal : { $path }

journal.cli.setup.clean.no.binding = désinstallation propre refusée : aucune identité d’installation adoptée

journal.cli.setup.clean.no.owned.path = aucun chemin de l’installation

journal.cli.setup.clean.outcome.already.complete = la désinstallation propre est déjà terminée

journal.cli.setup.clean.outcome.cancelled = annulé

journal.cli.setup.clean.outcome.complete = désinstallation propre terminée : { $removed } supprimés, { $already_absent } déjà absents, { $preserved } conservés, { $skipped } ignorés, { $failed } en échec

journal.cli.setup.clean.outcome.no.eligible = aucun fichier de la configuration initiale admissible à la suppression

journal.cli.setup.clean.outcome.not.tty = aucun terminal tty ; relance avec --yes pour continuer sans interaction (annulé)

journal.cli.setup.clean.outcome.service.unavailable = emplacement du service indisponible : { $error }

journal.cli.setup.clean.outcome.stopped.failed = la désinstallation propre s’est arrêtée après l’échec d’une étape

journal.cli.setup.clean.preflight.census.error = inventaire des identités d’installation illisible : { $error }

journal.cli.setup.clean.preflight.census.unreadable = l’inventaire des identités d’installation est illisible

journal.cli.setup.clean.preflight.config.mismatch = le journal déclaré dans la configuration ne correspond pas à l’identité d’installation

journal.cli.setup.clean.preflight.failed = échec des vérifications avant désinstallation propre : { $error }

journal.cli.setup.clean.preflight.overlap = le stockage des identités chevauche un journal protégé

journal.cli.setup.clean.preflight.prepared = l’identité d’installation est à l’état préparé

journal.cli.setup.clean.readmit.failed = impossible d’admettre à nouveau l’installation après avoir supprimé son service : { $error }

journal.cli.setup.clean.reason.manifest.preserved = le manifeste du journal est conservé

journal.cli.setup.clean.reason.no.owned.path.known = aucun chemin de l’installation n’est connu

journal.cli.setup.clean.reason.no.owned.path.platform = aucun chemin de l’installation sur cette plateforme

journal.cli.setup.clean.reason.preserved.mark = conservé : { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = cible autre qu’un répertoire conservée

journal.cli.setup.clean.reason.preserved.symlink = lien symbolique conservé

journal.cli.setup.clean.reason.service.guard.mismatch = le garde-fou du service ou du lanceur ne correspond pas à cette installation. non retiré

journal.cli.setup.clean.reason.skill.foreign = la cible du lien symbolique n’est pas le skill fourni avec cette installation

journal.cli.setup.clean.reason.skill.preserved = le contenu de tes propres skills est conservé

journal.cli.setup.clean.reason.skipped.after.failure = l’étape n’a pas été exécutée après un échec antérieur

journal.cli.setup.clean.reason.wrapper.cross.repo = l’alias pointe vers { $target }. alias conservé

journal.cli.setup.clean.reason.wrapper.dangling = l’alias ne mène nulle part (cible { $target } manquante). alias conservé

journal.cli.setup.clean.reason.wrapper.foreign = l’alias n’est pas un lien symbolique géré. alias conservé

journal.cli.setup.clean.reason.wrapper.guard.mismatch = le garde-fou du lanceur ne correspond pas à cette installation. lanceur conservé

journal.cli.setup.clean.reason.wrapper.unexpected = état d’alias inattendu : { $state }

journal.cli.setup.clean.reason.wrapper.unknown = inconnu

journal.cli.setup.clean.reason.wrapper.worktree = action refusée depuis un worktree git

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall ne peut pas être combiné avec { $flags }

journal.cli.setup.clean.refusal.jsonl = La sortie JSONL n’est pas prise en charge pour --clean-uninstall dans cette version.

journal.cli.setup.clean.refused = désinstallation propre refusée : { $reason }

journal.cli.setup.clean.step.running = [étape { $step }/{ $total }] désinstallation de { $name } en cours...

journal.cli.setup.error.home.dir = la configuration n’a pas pu déterminer ton répertoire personnel

journal.cli.setup.error.refused.before.mutation = solstone journal setup : refus avant modification : { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup : --initial-start-at-sign-in est disponible uniquement sous Windows

journal.cli.setup.host.journal.binding.changed = la liaison du journal a changé

journal.cli.setup.host.packaged.speech.unavailable = preuve de la parole incluse indisponible

journal.cli.setup.identity.adopted.no.marker = l’entrée adoptée n’a pas de marqueur d’adoption

journal.cli.setup.identity.changed.retry = l’installation a changé pendant la modification du dossier de son journal ; réessaie

journal.cli.setup.identity.executable.unavailable = l’exécutable en cours est indisponible

journal.cli.setup.identity.finish.recovery.first = termine la configuration ou la récupération avant de changer le dossier du journal

journal.cli.setup.identity.finish.setup.first = termine la configuration du journal avant de changer son dossier

journal.cli.setup.identity.foreign.artifacts = les artefacts existants du lanceur ou du service sont liés à une autre installation

journal.cli.setup.identity.generation.decimal = la génération n’est pas au format décimal canonique

journal.cli.setup.identity.generation.nonzero = la génération doit être non nulle

journal.cli.setup.identity.generation.overflow = dépassement de capacité de la génération

journal.cli.setup.identity.generation.range = la génération est hors plage

journal.cli.setup.identity.guard.duplicate = contrôle d’identité { $field } en double

journal.cli.setup.identity.guard.incomplete = le garde-fou de l’artefact n’est pas une identité correspondante complète

journal.cli.setup.identity.guard.invalid = contrôle d’identité { $field } non valide

journal.cli.setup.identity.guard.mismatch = le garde-fou de l’artefact ne correspond pas à l’identité

journal.cli.setup.identity.guard.missing = champs du contrôle d’identité incomplets

journal.cli.setup.identity.guard.root.mismatch = le garde-fou de l’artefact ne correspond pas à la racine admise

journal.cli.setup.identity.guarded.no.record = les artefacts existants du lanceur ou du service ont un garde-fou, mais le stockage des identités ne contient aucune entrée d’installation correspondante

journal.cli.setup.identity.home.unset = HOME n’est pas défini

journal.cli.setup.identity.io.create.home = création du répertoire personnel de configuration : { $error }

journal.cli.setup.identity.legacy.manifest.invalid = le justificatif de l’ancien manifeste est mal formé ou illisible

journal.cli.setup.identity.legacy.needs.manifest = les anciens artefacts exigent un manifeste valide de schéma v1 sans fournisseur

journal.cli.setup.identity.namespace.mismatch = l’entrée d’espace de noms ne correspond pas à l’espace de noms de sa racine

journal.cli.setup.identity.no.bootstrap.evidence = les artefacts existants n’ont aucun justificatif d’amorçage valide

journal.cli.setup.identity.not.found = l’identité d’installation n’existe pas

journal.cli.setup.identity.owner.root.changed = la racine d’admission du propriétaire a changé pendant le verrouillage

journal.cli.setup.identity.path.outside = PATH se résout hors de l’installation V2

journal.cli.setup.identity.prepared.uninstall = impossible de désinstaller une identité à l’état préparé

journal.cli.setup.identity.provider.app.dir = la base du fournisseur d’installation n’a pas de répertoire d’application

journal.cli.setup.identity.provider.parent = la base du fournisseur d’installation n’a pas de répertoire parent

journal.cli.setup.identity.record.stage.malformed = entrée en préparation mal formée

journal.cli.setup.identity.record.stage.stale = l’entrée en préparation périmée ne correspond pas à son nom

journal.cli.setup.identity.root.unavailable = la racine de l’installation est indisponible

journal.cli.setup.identity.tombstoned.no.marker = l’entrée marquée comme supprimée n’a pas de marqueur d’adoption

journal.cli.setup.identity.uncertain.artifacts = la liaison de l’artefact est mal formée ou ambiguë

journal.cli.setup.identity.windows.path.odd = le chemin Windows a un nombre impair d’octets

journal.cli.setup.identity.windows.platform.mismatch = la plateforme du propriétaire ne correspond pas à ce build Windows

journal.cli.setup.identity.wrapper.journal.unsafe = impossible de représenter le chemin effectif du journal de façon sûre dans les lanceurs gérés

journal.cli.setup.narrate.artifacts.header = artefacts :

journal.cli.setup.narrate.artifacts.none = { $indent }aucun

journal.cli.setup.narrate.close.finish.unix = termine la configuration : solstone journal open /init

journal.cli.setup.narrate.close.finish.url = termine la configuration : { $url }/init

journal.cli.setup.narrate.close.open.unix = ouvre ton journal : solstone journal open

journal.cli.setup.narrate.close.open.url = ouvre ton journal : { $url }

journal.cli.setup.narrate.close.skip.service.unix = une fois ton journal démarré, ouvre-le avec : solstone journal open

journal.cli.setup.narrate.close.skip.service.url = une fois ton journal démarré, ouvre-le à l’adresse { $url }

journal.cli.setup.narrate.complete.counts = étapes déjà terminées : { $skipped } sur { $total } ; étapes exécutées : { $ran }

journal.cli.setup.narrate.complete.installed = solstone est installé.

journal.cli.setup.narrate.complete.set.up = solstone est configuré.

journal.cli.setup.narrate.model.recovery.direct = l’installation du modèle n’a pas abouti. lance { $journal } install-models --variant { $variant }, puis { $journal } setup.

journal.cli.setup.narrate.model.recovery.installer = l’installation du modèle n’a pas abouti. lance { $journal } install-models --variant { $variant }.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup s’est terminé correctement la dernière fois, le { $completed_at } ; toutes les étapes sont relancées (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup s’est terminé correctement la dernière fois, le { $completed_at } ; vérification de l’état actuel.

journal.cli.setup.narrate.prior.force.hint = Utilise --force pour relancer toutes les étapes sans condition.

journal.cli.setup.narrate.prior.incomplete.header = la dernière exécution de solstone journal setup, le { $started_at }, a laissé ces étapes incomplètes :

journal.cli.setup.narrate.prior.incomplete.hint = Relancer la commande vérifiera l’état et reprendra les étapes incomplètes.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (échec)

journal.cli.setup.narrate.sol.keeps.journal = solstone sur ce Mac gère déjà ce journal. la configuration n’a donc installé aucun lanceur en arrière-plan.{ $line_break }Lance solstone journal doctor si quelque chose semble anormal.

journal.cli.setup.narrate.step.failed = solstone journal setup : échec de { $name } : { $message }

journal.cli.setup.narrate.step.running = [étape { $index }/{ $total }] { $name } en cours...

journal.cli.setup.narrate.step.running.command = [étape { $index }/{ $total }] { $name } en cours : { $command }

journal.cli.setup.narrate.step.skipped = [étape { $index }/{ $total }] { $name } ignorée : { $reason }

journal.cli.setup.parser.cwd = impossible de déterminer le répertoire courant : { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } ne peut pas être vide

journal.cli.setup.parser.path.encoding = impossible de résoudre { $journal_flag } : le chemin n’est pas en { $encoding }

journal.cli.setup.parser.path.resolve = impossible de résoudre { $journal_flag } : { $error }

journal.cli.setup.parser.port = { $port_flag } doit être dans la plage { $range } (valeur reçue : { $value })

journal.cli.setup.parser.sign.in.encoding = argument { $sign_in_flag } : { $on_value } ou { $off_value } attendu

journal.cli.setup.parser.sign.in.invalid = argument { $sign_in_flag } : choix non valide : { $value } (choisis parmi { $choices })

journal.cli.setup.parser.sign.in.repeated = argument { $sign_in_flag } : une seule occurrence autorisée

journal.cli.setup.parser.timeout = argument { $timeout_flag } : entier non valide

journal.cli.setup.parser.unknown = arguments non reconnus

journal.cli.setup.parser.variant = argument { $variant_flag } : choix non valide : { $value } (choisis parmi { $choices })

journal.cli.setup.path.added = PATH : ~/.local/bin a été ajouté au PATH du shell

journal.cli.setup.path.added.restart = PATH : ~/.local/bin a été ajouté au PATH du shell — redémarre ton shell ou lance "exec $SHELL -l" pour prendre en compte le changement

journal.cli.setup.path.already = PATH : ~/.local/bin est déjà dans PATH

journal.cli.setup.path.manual = PATH : impossible d’ajouter automatiquement ~/.local/bin à PATH — ajoute cette ligne à ton fichier de configuration du shell : export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Les paquets Windows fournissent directement solstone ; aucun script d’encapsulation POSIX pour PATH n’a été installé.

journal.cli.setup.plan.brain = si cet ordinateur peut exécuter le modèle local, le mode de traitement local serait configuré, puis initialisé si rien ne le bloque

journal.cli.setup.plan.doctor = commande qui serait exécutée : { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = simulation de la configuration :

journal.cli.setup.plan.heading.explain = plan de configuration :

journal.cli.setup.plan.identity.admission = admission de l’identité : aurait lieu avant toute étape modifiant la configuration

journal.cli.setup.plan.install.models = commande qui serait exécutée : { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }journal : { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }mode : { $mode }

journal.cli.setup.plan.model.download.default = { $indent }téléchargement du modèle : sans limite de temps de configuration (par défaut)

journal.cli.setup.plan.port = { $indent }port : { $value } ({ $source })

journal.cli.setup.plan.service = le service du journal serait installé et démarré

journal.cli.setup.plan.skills.journal = commande qui serait exécutée : { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = commande qui serait exécutée : { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }copie de travail Git : False

journal.cli.setup.plan.source.checkout.true = { $indent }copie de travail Git : True

journal.cli.setup.plan.step.header = [étape { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }variante : { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = les lanceurs gérés solstone et journal seraient mis en place dans le processus même

journal.cli.setup.plan.wrapper.windows = les scripts d’encapsulation POSIX ne seraient pas installés ; le paquet Windows fournit les commandes directement

journal.cli.setup.plan.write.config = écriture prévue : { $path }

journal.cli.setup.prompt.existing.journal = { $path } contient déjà des données de journal ; continuer ? [y/N] :

journal.cli.setup.prompt.proceed = continuer ? [y/N] :

journal.cli.setup.retarget.config.unreadable = impossible de lire les paramètres de journal enregistrés : { $error }

journal.cli.setup.retarget.rollback.failed = la configuration a échoué et n’a pas pu restaurer la liaison de journal enregistrée précédente : { $error }

journal.cli.setup.service.restart.exited = redémarrage du service terminé avec le code { $code }

journal.cli.setup.warning.launcher.ownership = avertissement : impossible de vérifier le propriétaire du lanceur solstone : { $error }

journal.cli.setup.warning.manifest = avertissement : impossible d’écrire le manifeste de configuration : { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup : avertissement : reçu du paquet non écrit : { $error }

journal.cli.setup.wrapper.retired.note = les outils en ligne de commande de l’ancienne version ont été retirés ; leurs sauvegardes sont dans ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = les fichiers de connexion du shell sont restés inchangés, car --skip-path a été choisi

journal.cli.think.activity.blocked = activité bloquée

journal.cli.think.activity.body.data = cette activité provient d’un entraînement { $provider }, une donnée du corps ; elle ne sera pas traitée davantage.

journal.cli.think.activity.day.missing = fichier du jour de l’activité manquant : { $path }

journal.cli.think.activity.fingerprint.failed = impossible de calculer l’empreinte des entrées de l’activité

journal.cli.think.activity.malformed = la déclaration de la facette est mal formée. corrige-la, puis réessaie avec { $reactivate_flag }.

journal.cli.think.activity.missing = la facette de destination est absente. rétablis sa déclaration avant de réessayer avec { $reactivate_flag } ; sinon, reclasse le segment d’origine.

journal.cli.think.activity.muted.blocked = la facette de destination est en pause. réactive-la, puis relance l’activité bloquée avec { $reactivate_flag }.

journal.cli.think.activity.muted.retry = la facette de destination est en pause. réactive-la pour reprendre le traitement inachevé de l’activité.

journal.cli.think.activity.owner.field.held = résultat de l’activité retenu par le propriétaire

journal.cli.think.activity.pending = nouvelle tentative d’activité en attente

journal.cli.think.activity.read.blocked = impossible de lire la déclaration de la facette. rétablis l’accès, puis relance l’activité bloquée avec { $reactivate_flag }.

journal.cli.think.activity.read.retry = impossible de lire la déclaration de la facette. une nouvelle tentative sera lancée automatiquement pour l’activité inachevée.

journal.cli.think.activity.record.missing = aucun élément d’activité pour ce classement. corrige la déclaration, puis retraite le segment d’origine.

journal.cli.think.activity.repair.required = réparation nécessaire

journal.cli.think.activity.replaced = la facette de destination a été remplacée. reclasse le segment d’origine ; un ancien résultat ne peut pas être appliqué à la nouvelle facette.

journal.cli.think.activity.retry.identity = l’identifiant du traitement de l’activité ne correspond pas

journal.cli.think.activity.retry.kind = ce traitement ne concerne pas une activité

journal.cli.think.activity.retry.muted = la facette de l’activité est en pause

journal.cli.think.activity.routing = corrige la déclaration, puis retraite ce segment d’origine.

journal.cli.think.activity.row.missing = ligne de l’activité manquante : { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } terminée : cette activité provient d’un entraînement { $provider }, une donnée du corps ; elle ne sera pas traitée davantage.

journal.cli.think.activity.state = état de l’activité non enregistré : { $error }

journal.cli.think.activity.state.segment = { $segment } : état de l’activité non enregistré : { $error }

journal.cli.think.activity.work.malformed = tâche de traitement de l’activité mal formée : { $path }

journal.cli.think.activity.work.pending = traitement de l’activité en attente : { $failures }

journal.cli.think.activity.work.running = le traitement de l’entrée précédente de l’activité est toujours en cours

journal.cli.think.activity.work.unreadable = impossible de lire la tâche de traitement de l’activité { $path } : { $error }

journal.cli.think.activity.work.version = version du travail d’activité non prise en charge

journal.cli.think.argument.integer = argument { $option } : entier non valide

journal.cli.think.argument.unknown = arguments non reconnus : { $argument }

journal.cli.think.argument.value = l’option { $option } attend un argument

journal.cli.think.cancelled = réflexion annulée

journal.cli.think.daily.blockers.more = { $names }, et { $count } de plus

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
        [one] { $phase } ({ $units } unité quotidienne non terminée ; { $blockers } blocage de segment subsiste{ $details })
        [many] { $phase } ({ $units } unité quotidienne non terminée ; il reste { $blockers } de blocages de segments{ $details })
       *[other] { $phase } ({ $units } unité quotidienne non terminée ; { $blockers } blocages de segments subsistent{ $details })
    }
    [many] { $blockers ->
        [one] { $phase } ({ $units } d’unités quotidiennes non terminées ; { $blockers } blocage de segment subsiste{ $details })
        [many] { $phase } ({ $units } d’unités quotidiennes non terminées ; il reste { $blockers } de blocages de segments{ $details })
       *[other] { $phase } ({ $units } d’unités quotidiennes non terminées ; { $blockers } blocages de segments subsistent{ $details })
    }
   *[other] { $blockers ->
        [one] { $phase } ({ $units } unités quotidiennes non terminées ; { $blockers } blocage de segment subsiste{ $details })
        [many] { $phase } ({ $units } unités quotidiennes non terminées ; il reste { $blockers } de blocages de segments{ $details })
       *[other] { $phase } ({ $units } unités quotidiennes non terminées ; { $blockers } blocages de segments subsistent{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } (unités quotidiennes non terminées : { $units } ; blocages de segments restants : { $blockers }{ $details })

journal.cli.think.daily.inputs.changed = l’entrée brute a changé pendant le traitement de la journée entière

journal.cli.think.daily.location.packet = aucun paquet enregistré pour réutiliser la localisation du jour

journal.cli.think.daily.location.read = impossible de lire la localisation du jour

journal.cli.think.daily.snapshot.changed = les éléments de preuve du jour ont changé avant la préparation

journal.cli.think.daily.snapshot.changed.after = les éléments de preuve ou le contrat du jour ont changé pendant la préparation

journal.cli.think.daily.snapshot.freeze = préparation de l’entrée du jour : { $error }

journal.cli.think.daily.snapshot.parent = le répertoire racine du talent n’a pas de parent

journal.cli.think.daily.snapshot.removed = talent quotidien retiré pendant la préparation

journal.cli.think.error = { $command } : { $message }

journal.cli.think.error.with.log = { $primary } ; { $log }

journal.cli.think.health.day.invalid = jour { $day } non valide ; format { $date_format } attendu

journal.cli.think.health.directory = impossible de lire le répertoire { $path } : { $detail }

journal.cli.think.health.marker = erreur du marqueur de santé : { $detail }

journal.cli.think.health.marker.atomic = échec de la publication du marqueur de santé : { $error }

journal.cli.think.health.marker.fingerprint = impossible de lire l’empreinte du marqueur de santé : { $detail }

journal.cli.think.health.marker.io = échec d’E/S du marqueur de santé à { $path } : { $error }

journal.cli.think.health.marker.lock = échec du verrouillage du marqueur de santé : { $error }

journal.cli.think.health.marker.malformed = marqueur de santé mal formé : { $path }

journal.cli.think.health.marker.stream = marqueur de santé du flux mal formé

journal.cli.think.health.metadata = impossible de lire les métadonnées du fichier { $path } : { $detail }

journal.cli.think.health.progress.unreadable = le suivi du segment contient des éléments illisibles

journal.cli.think.health.read = erreur d’E/S du journal : { $detail }

journal.cli.think.health.source = erreur de la source du log de santé : { $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = l’exécuteur Sense hébergé est indisponible

journal.cli.think.intent.gone = la demande destructive n’est plus en attente

journal.cli.think.log.activity.join = { $command } : le segment tardif { $day }/{ $segment } a rejoint son activité ouverte

journal.cli.think.log.activity.no.advance = { $command } : { $day }/{ $segment } ne fait pas avancer l’état de l’activité en cours

journal.cli.think.log.activity.replay = { $command } : le segment tardif { $day }/{ $segment } est rejoué avec la journée de son flux

journal.cli.think.log.activity.turn = progression de l’état de l’activité pour { $stream } hors de son tour : { $error }

journal.cli.think.log.budget = le résultat de la réflexion dépasse le budget d’un élément du log d’exploitation

journal.cli.think.log.cadence.read = Impossible de charger l’état de la cadence : { $error }

journal.cli.think.log.cadence.set.aside = Impossible de charger l’état de la cadence : élément corrompu mis de côté

journal.cli.think.log.daily.search = impossible d’examiner les tâches de recherche avant la réflexion quotidienne : { $error }

journal.cli.think.log.day.format = le jour doit être au format { $date_format }

journal.cli.think.log.day.local = jour local non valide

journal.cli.think.log.display.metadata = impossible d’enregistrer les métadonnées d’affichage pour { $path } : { $error }

journal.cli.think.log.failed = échec du log d’exécution de la réflexion { $path } : { $detail }

journal.cli.think.log.failure.lock = verrou d’échec du log d’exécution de la réflexion invalidé

journal.cli.think.log.held.release = impossible de libérer { $name } retenu pour { $segment } : { $error }

journal.cli.think.log.lock = verrou du log d’exécution de la réflexion invalidé

journal.cli.think.log.name.answers = réponses sur les noms : { $answers } modifiées, { $judged } activités réévaluées, { $changed } modifiées, { $waiting } en attente

journal.cli.think.log.provider = { $left ->
    [one] le fournisseur de réflexion est indisponible ; { $left } segment attend la prochaine exécution
    [many] le fournisseur de réflexion est indisponible ; { $left } de segments attendent la prochaine exécution
   *[other] le fournisseur de réflexion est indisponible ; { $left } segments attendent la prochaine exécution
}

journal.cli.think.log.provider.record = le fournisseur de réflexion est indisponible ; segments en attente de la prochaine exécution : { $left }

journal.cli.think.log.reconciliation = échec du rapprochement des nouvelles tentatives : { $error }

journal.cli.think.log.segment.turn = réflexion sur { $day }/{ $segment } hors de son tour : { $error }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.think.markdown.entities = Entités Sense

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
        [one] { $class } : dans { $frames } image et { $photos } photo
        [many] { $class } : dans { $frames } image et { $photos } de photos
       *[other] { $class } : dans { $frames } image et { $photos } photos
    }
    [many] { $photos ->
        [one] { $class } : dans { $frames } d’images et { $photos } photo
        [many] { $class } : dans { $frames } d’images et { $photos } de photos
       *[other] { $class } : dans { $frames } d’images et { $photos } photos
    }
   *[other] { $photos ->
        [one] { $class } : dans { $frames } images et { $photos } photo
        [many] { $class } : dans { $frames } images et { $photos } de photos
       *[other] { $class } : dans { $frames } images et { $photos } photos
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
        [one] { $class } : dans { $frames } image et { $photos } photo, jusqu’à { $most } à la fois
        [many] { $class } : dans { $frames } image et { $photos } de photos, jusqu’à { $most } à la fois
       *[other] { $class } : dans { $frames } image et { $photos } photos, jusqu’à { $most } à la fois
    }
    [many] { $photos ->
        [one] { $class } : dans { $frames } d’images et { $photos } photo, jusqu’à { $most } à la fois
        [many] { $class } : dans { $frames } d’images et { $photos } de photos, jusqu’à { $most } à la fois
       *[other] { $class } : dans { $frames } d’images et { $photos } photos, jusqu’à { $most } à la fois
    }
   *[other] { $photos ->
        [one] { $class } : dans { $frames } images et { $photos } photo, jusqu’à { $most } à la fois
        [many] { $class } : dans { $frames } images et { $photos } de photos, jusqu’à { $most } à la fois
       *[other] { $class } : dans { $frames } images et { $photos } photos, jusqu’à { $most } à la fois
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class } : dans { $frames } image
    [many] { $class } : dans { $frames } d’images
   *[other] { $class } : dans { $frames } images
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class } : dans { $frames } image, jusqu’à { $most } à la fois
    [many] { $class } : dans { $frames } d’images, jusqu’à { $most } à la fois
   *[other] { $class } : dans { $frames } images, jusqu’à { $most } à la fois
}

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class } : dans { $photos } photo
    [many] { $class } : dans { $photos } de photos
   *[other] { $class } : dans { $photos } photos
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class } : dans { $photos } photo, jusqu’à { $most } à la fois
    [many] { $class } : dans { $photos } de photos, jusqu’à { $most } à la fois
   *[other] { $class } : dans { $photos } photos, jusqu’à { $most } à la fois
}

journal.cli.think.markdown.objects = Objets

journal.cli.think.markdown.partial.counts = Éléments exclus : { $details }

journal.cli.think.markdown.partial.input = Éléments exclus : une partie des données d’entrée ne tenait pas. Ce résultat a été rédigé à partir d’une partie de ces données.

journal.cli.think.markdown.partial.story = Ce récit et tout ce qui a été enregistré avec lui ont été rédigés à partir d’une partie de l’activité seulement.

journal.cli.think.markdown.quotes = Citations

journal.cli.think.markdown.sense.entities = ### Entités

journal.cli.think.markdown.sense.facets = ### Facettes

journal.cli.think.markdown.sense.record = ## Sense : { $kind }

journal.cli.think.markdown.sense.speakers = **Personnes qui parlent :** { $names }

journal.cli.think.markdown.speaker = Intervenant { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · terminal

journal.cli.think.markdown.terminal.notice = texte affiché dans ton terminal. il indique ce qui était visible, sans dire ce que tu as lu, saisi ou fait. le masquage des mots de passe et autres secrets se fait au mieux ; ce que tu exclus des descriptions d’écran n’est pas retiré de ce texte.

journal.cli.think.markdown.topics = Sujets

journal.cli.think.outcome.completed = { $command } : terminés : { $count }

journal.cli.think.outcome.failed = { $command } : échecs : { $count }

journal.cli.think.phase.daily.prerequisites = le traitement quotidien attend les prérequis des segments

journal.cli.think.phase.exit = code de sortie { $code }

journal.cli.think.phase.segment.prerequisites = les prérequis du segment ont changé

journal.cli.think.plan.activity.count = segments : { $segments }

journal.cli.think.plan.activity.empty = Aucun agent ne correspond au type d’activité "{ $kind }"

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] Jour { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (actualisation)
   *[ordinary] Jour { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = Activité introuvable : { $activity } dans la facette "{ $facet }" le { $day }

journal.cli.think.plan.activity.type = type :     { $kind }

journal.cli.think.plan.cadence = Jour { $day } — agents de cadence

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
        [one] lancer  { $name } — fenêtre : { $segments } segment, { $activities } activité
        [many] lancer  { $name } — fenêtre : { $segments } segment, { $activities } d’activités
       *[other] lancer  { $name } — fenêtre : { $segments } segment, { $activities } activités
    }
    [many] { $activities ->
        [one] lancer  { $name } — fenêtre : { $segments } de segments, { $activities } activité
        [many] lancer  { $name } — fenêtre : { $segments } de segments, { $activities } d’activités
       *[other] lancer  { $name } — fenêtre : { $segments } de segments, { $activities } activités
    }
   *[other] { $activities ->
        [one] lancer  { $name } — fenêtre : { $segments } segments, { $activities } activité
        [many] lancer  { $name } — fenêtre : { $segments } segments, { $activities } d’activités
       *[other] lancer  { $name } — fenêtre : { $segments } segments, { $activities } activités
    }
}

journal.cli.think.plan.cadence.fire.record = lancer  { $name } — fenêtre : segments : { $segments }, activités : { $activities }

journal.cli.think.plan.cadence.idle = rien à faire pour { $name } — pas de nouveau travail depuis la dernière cadence

journal.cli.think.plan.cadence.skip = ignorer  { $name } — intervalle non écoulé ({ $seconds }s < { $minutes }min)

journal.cli.think.plan.day = Jour { $day }

journal.cli.think.plan.day.refresh = Jour { $day } (actualisation)

journal.cli.think.plan.day.segment = Jour { $day } segment { $segment }

journal.cli.think.plan.day.segment.refresh = Jour { $day } segment { $segment } (actualisation)

journal.cli.think.plan.empty.cadence = Aucun prompt pour la planification : { $cadence }

journal.cli.think.plan.empty.weekly = Aucun prompt pour la planification : { $weekly }

journal.cli.think.plan.flush = Jour { $day } { $flush_flag } segment { $segment }

journal.cli.think.plan.flush.empty = Aucun agent éligible à la clôture de segment

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gén.  { $name }
   *[agent] agent  { $name }
}

journal.cli.think.plan.idle = segments inactifs : écrire uniquement les ébauches (sauf avec { $refresh_flag })

journal.cli.think.plan.orchestrator = Orchestrateur Sense (linéaire) :

journal.cli.think.plan.post.indexer = Après la phase : { $command }

journal.cli.think.plan.post.stats = Après la phase : { $command }

journal.cli.think.plan.pre = Avant la phase :  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = Priorité { $priority } :

journal.cli.think.plan.reprocess = { $count ->
    [one] Jour { $day } — retraiter { $count } segment
    [many] Jour { $day } — retraiter { $count } de segments
   *[other] Jour { $day } — retraiter { $count } segments
}

journal.cli.think.plan.reprocess.record = Jour { $day } — segments à retraiter : { $count }

journal.cli.think.plan.schedule.empty = Aucun prompt pour la planification : { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = ignorer { $name } — aucune activité : { $facets }

journal.cli.think.plan.state = automate d’état de l’activité : mises à jour par segment

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existant) — toujours si le segment est actif
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nouveau) — toujours si le segment est actif
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — toujours si le segment est actif
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existant) — s’il y a une transcription de parole (ne bloque jamais le segment)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nouveau) — s’il y a une transcription de parole (ne bloque jamais le segment)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — s’il y a une transcription de parole (ne bloque jamais le segment)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existant) — si { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nouveau) — si { $recommend_screen_record }
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — si { $recommend_screen_record }
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existant) — obligatoire
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nouveau) — obligatoire
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — obligatoire
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existant), s’il y a des plongements vectoriels audio
    [new] { $step }. { $name } ({ $kind }/{ $format }) (nouveau), s’il y a des plongements vectoriels audio
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), s’il y a des plongements vectoriels audio
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gén.  { $name }/{ $facet } (existant)
    [generator_new] gén.  { $name }/{ $facet } (nouveau)
    [generator_plain] gén.  { $name }/{ $facet }
    [agent_existing] agent  { $name }/{ $facet } (existant)
    [agent_new] agent  { $name }/{ $facet } (nouveau)
   *[agent_plain] agent  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gén.  { $name } (existant)
    [generator_new] gén.  { $name } (nouveau)
    [generator_plain] gén.  { $name }
    [agent_existing] agent  { $name } (existant)
    [agent_new] agent  { $name } (nouveau)
   *[agent_plain] agent  { $name }
}

journal.cli.think.plan.total = { $total ->
    [one] Total : { $total } agent
    [many] Total : { $total } d’agents
   *[other] Total : { $total } agents
}

journal.cli.think.plan.total.record = Total des agents : { $total }

journal.cli.think.plan.weekly = Jour { $day } — agents hebdomadaires

journal.cli.think.preflight.disk = Le disque de ton journal n’a plus d’espace libre ({ $detail }). Libère de l’espace sur ce disque, puis redémarre ton journal.

journal.cli.think.preflight.held = { $reason } : { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age } ; passe par le superviseur ou arrête proprement ce processus

journal.cli.think.preflight.held.unavailable = { $reason } : { $owner } ; passe par le superviseur ou arrête proprement le processus en cours

journal.cli.think.priority.environment = priorité de traitement non valide : { $error }

journal.cli.think.priority.syntax = priorité de traitement non valide ; niveau de 1 à 6 et horodatage source attendus

journal.cli.think.repair.segment.missing = segment à réparer manquant

journal.cli.think.reprocess.record = impossible d’enregistrer le résultat du retraitement : { $error }

journal.cli.think.retry.activity.changed = l’autorisation de relancer l’activité a changé

journal.cli.think.retry.activity.released = l’activité n’est plus mise de côté

journal.cli.think.retry.daily.changed = l’autorisation de relancer le traitement quotidien a changé

journal.cli.think.retry.daily.missing = autorisation de traitement quotidien manquante

journal.cli.think.retry.daily.released = l’unité quotidienne n’est plus mise en attente

journal.cli.think.retry.daily.terminal.missing = élément de fin du traitement quotidien manquant

journal.cli.think.retry.daily.unresolved = la nouvelle tentative de traitement quotidien est toujours non résolue

journal.cli.think.retry.daily.unused = le composant d’écriture du jour n’a pas consommé l’autorisation de réessayer

journal.cli.think.retry.day.mismatch = le jour de la nouvelle tentative ne correspond pas

journal.cli.think.retry.evidence.missing = preuve de nouvelle tentative manquante

journal.cli.think.retry.permission.changed = l’autorisation de réessayer a changé

journal.cli.think.retry.raw.coordinate.invalid = coordonnée de nouvelle tentative native non valide

journal.cli.think.retry.raw.coordinate.utf8 = coordonnée de nouvelle tentative hors UTF-8

journal.cli.think.retry.raw.fingerprint.invalid = empreinte de l’entrée en échec natif mal formée

journal.cli.think.retry.raw.handler.missing = l’échec natif n’a pas de gestionnaire

journal.cli.think.retry.raw.header.incomplete = en-tête du traitement natif incomplet

journal.cli.think.retry.raw.header.kind = l’en-tête du traitement natif n’est pas un objet

journal.cli.think.retry.raw.kind = ce traitement ne relève pas de l’analyse native

journal.cli.think.retry.raw.parent.missing = la sortie native n’a pas de parent

journal.cli.think.retry.raw.permission.unused = le composant d’écriture natif n’a pas consommé l’autorisation de réessayer

journal.cli.think.retry.raw.receipt.changed = le reçu de fin du traitement natif a changé

journal.cli.think.retry.raw.receipt.missing = reçu de fin du traitement natif manquant

journal.cli.think.retry.raw.receipt.unpublished = le composant d’écriture natif n’a pas publié le reçu de fin de cette tentative

journal.cli.think.retry.raw.receipt.unreadable = reçu de fin du traitement natif illisible

journal.cli.think.retry.raw.record.malformed = élément de traitement natif mal formé

journal.cli.think.retry.raw.released = la sortie native n’est plus mise en attente

journal.cli.think.retry.raw.schema.unknown = schéma de traitement natif non reconnu

journal.cli.think.retry.raw.source.invalid = l’échec natif ne fournit aucun nom de fichier source sûr

journal.cli.think.retry.raw.source.mismatch = la source de l’échec natif ne correspond pas à sa sortie

journal.cli.think.retry.segment.changed = l’autorisation de relancer le segment a changé

journal.cli.think.retry.talent.disabled = le talent mis en attente n’est plus activé

journal.cli.think.retry.talent.dispatch = impossible de lancer le talent mis en attente

journal.cli.think.retry.talent.segment.missing = le segment n’existe plus

journal.cli.think.retry.talent.skipped = impossible de relancer le talent mis en attente

journal.cli.think.routing.log.malformed = impossible de lire la récupération du routage dans des logs de santé mal formés

journal.cli.think.routing.source.invalid = la source de routage conservée n’est pas valide

journal.cli.think.segment.ambiguous = { $count ->
    [one] segment ambigu { $day }/{ $segment } : { $count } flux porte ce nom
    [many] segment ambigu { $day }/{ $segment } : { $count } de flux portent ce nom
   *[other] segment ambigu { $day }/{ $segment } : { $count } flux portent ce nom
}

journal.cli.think.sense.complete = Traitement par lot terminé

journal.cli.think.sense.config.concurrency = sense : { $handler }.{ $setting } non valide ; valeur par défaut : 1

journal.cli.think.sense.config.read = sense : configuration du journal indisponible : { $error }

journal.cli.think.sense.config.runtime = sense : { $handler }.{ $setting } non valide ; valeur par défaut : { $seconds }s

journal.cli.think.sense.conflict = { $sense_batch_flag } est incompatible avec { $options }

journal.cli.think.sense.day = { $sense_batch_flag } exige { $day_flag }

journal.cli.think.sense.day.missing = Répertoire du jour introuvable : { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] Traitement par lot différé : { $deferred } gestionnaire sur { $ran } en attente. Les fichiers non terminés seront retraités
    [many] Traitement par lot différé : { $deferred } de gestionnaires sur { $ran } en attente. Les fichiers non terminés seront retraités
   *[other] Traitement par lot différé : { $deferred } gestionnaires sur { $ran } en attente. Les fichiers non terminés seront retraités
}

journal.cli.think.sense.dry.empty = Aucun fichier non traité trouvé

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] { $count } fichier serait traité ({ $breakdown }) :
    [many] { $count } de fichiers seraient traités ({ $breakdown }) :
   *[other] { $count } fichiers seraient traités ({ $breakdown }) :
}

journal.cli.think.sense.error.delete = impossible de supprimer { $path } : { $error }

journal.cli.think.sense.error.deleted.dirty = le retraitement a supprimé { $path }, mais n’a pas pu marquer durablement le jour { $day } à recalculer : { $detail }

journal.cli.think.sense.error.failed = échecs : { $failed } sur { $ran } exécutions

journal.cli.think.sense.error.held = un autre processus détient le verrou du lot Sense pour le jour { $day }

journal.cli.think.sense.error.join = le processus de travail Sense ne s’est pas arrêté correctement

journal.cli.think.sense.error.lease = erreur de verrou du lot Sense : { $error }

journal.cli.think.sense.error.runtime = environnement d’exécution callosum du lot indisponible

journal.cli.think.sense.error.scan = impossible de parcourir { $path } : { $error }

journal.cli.think.sense.error.timeout = délai du lot Sense dépassé après { $duration }

journal.cli.think.sense.files = { $quantity ->
    [one] { $count } fichier non traité à traiter ({ $extensions })
    [many] { $count } de fichiers non traités à traiter ({ $extensions })
   *[other] { $count } fichiers non traités à traiter ({ $extensions })
}

journal.cli.think.sense.interrupted.write = impossible d’enregistrer l’évènement { $event } dans { $path } : { $error }

journal.cli.think.sense.lease.skip = le verrou du lot Sense pour le jour { $day } est détenu ; parcours du lot ignoré

journal.cli.think.sense.nothing = Aucun fichier non traité trouvé dans { $path }

journal.cli.think.sense.priority.encoding = { $variable } contient du UTF-8 non valide

journal.cli.think.sense.processing.day = { $quantity ->
    [one] Traitement des fichiers du jour { $day } avec { $jobs } tâche simultanée
    [many] Traitement des fichiers du jour { $day } avec { $jobs } de tâches simultanées
   *[other] Traitement des fichiers du jour { $day } avec { $jobs } tâches simultanées
}

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] Traitement des fichiers du jour { $day } (segment : { $segment }) avec { $jobs } tâche simultanée
    [many] Traitement des fichiers du jour { $day } (segment : { $segment }) avec { $jobs } de tâches simultanées
   *[other] Traitement des fichiers du jour { $day } (segment : { $segment }) avec { $jobs } tâches simultanées
}

journal.cli.think.sense.refused = traitement par lot Sense refusé : { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] { $count } fichier de sortie supprimé
    [many] { $count } de fichiers de sortie supprimés
   *[other] { $count } fichiers de sortie supprimés
}

journal.cli.think.sense.reprocess.deleted.file = supprimé : { $path }

journal.cli.think.sense.reprocess.dry.empty = aucun fichier à supprimer

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] { $count } fichier de sortie serait supprimé :
    [many] { $count } de fichiers de sortie seraient supprimés :
   *[other] { $count } fichiers de sortie seraient supprimés :
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] { $count } transcription créée avant l’activation de "exclure les autres voix" a été conservée ; désactive cette option pour la retraiter
    [many] { $count } de transcriptions créées avant l’activation de "exclure les autres voix" ont été conservées ; désactive cette option pour les retraiter
   *[other] { $count } transcriptions créées avant l’activation de "exclure les autres voix" ont été conservées ; désactive cette option pour les retraiter
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] { $count } fichier de sortie créé avec "exclure les autres voix" a été conservé sans être retraité
    [many] { $count } de fichiers de sortie créés avec "exclure les autres voix" ont été conservés sans être retraités
   *[other] { $count } fichiers de sortie créés avec "exclure les autres voix" ont été conservés sans être retraités
}

journal.cli.think.sense.retry.changed = les entrées de la nouvelle tentative native ont changé

journal.cli.think.sense.retry.handler = gestionnaire de nouvelle tentative native inconnu

journal.cli.think.sense.retry.kind = la nouvelle tentative ne relève pas de l’analyse native

journal.cli.think.sense.retry.mismatch = le gestionnaire de l’échec natif ne correspond pas à sa source

journal.cli.think.sense.worker.authority = l’autorité de lancement de { $handler } n’était pas gérée

journal.cli.think.sense.worker.deferred = différé (code de sortie { $code })

journal.cli.think.sense.worker.detail = sense : day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } : code de sortie { $code }

journal.cli.think.sense.worker.failed = échec (code de sortie { $code })

journal.cli.think.sense.worker.launch = échec du lancement de { $handler }

journal.cli.think.sense.worker.launch.failed = sense : échec du lancement de { $handler } : { $error }

journal.cli.think.sense.worker.log.tail = sense : diagnostic du gestionnaire log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense : log de diagnostic du gestionnaire log={ $log } illisible : { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } s’est terminé avec le code 0 et une sortie inachevée (sortie d’analyse incomplète) : { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } s’est terminé avec le code 0 sans produire de fichier ordinaire : { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } s’est terminé avec le code 0 et une sortie inachevée ({ $reason }) : { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } s’est terminé avec le code 0 sans sortie lisible à { $path } : { $error }

journal.cli.think.sense.worker.pool = pool { $handler } indisponible

journal.cli.think.sense.worker.program.executable = échec de current_exe pour le répartiteur de { $handler } : { $error }

journal.cli.think.sense.worker.program.missing = répartiteur de { $handler } introuvable : { $path }

journal.cli.think.sense.worker.program.nonexecutable = répartiteur de { $handler } non exécutable : { $path }

journal.cli.think.sense.worker.program.nonregular = le répartiteur de { $handler } n’est pas un fichier : { $path }

journal.cli.think.sense.worker.status = sense : handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense : process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense : échec de l’arrêt géré handler={ $handler } : { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout après { $seconds }s

journal.cli.think.sense.worker.watchdog = échec du processus de surveillance ou de l’attente du processus

journal.cli.think.settle.save = état de règlement de l’activité non enregistré : { $error }

journal.cli.think.updated.capability = traitement des tâches en retard indisponible sur cette plateforme

journal.cli.think.updated.conflict = { $updated_flag } est incompatible avec { $options }

journal.cli.think.updated.io = erreur d’E/S du traitement des tâches en retard à { $path } : { $error }

journal.cli.think.updated.marker = erreur du marqueur de traitement des tâches en retard : { $error }

journal.cli.think.updated.path = erreur de chemin du journal pour le traitement des tâches en retard : { $error }

journal.cli.think.updated.state = état du traitement des tâches en retard mal formé : { $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command } : erreur : { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } est incompatible avec { $segment_flag }, { $segments_flag } et { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } exige { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } exige { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } est incompatible avec { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } et { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } exige { $day_flag } et ne peut pas être combiné avec un autre mode de réflexion

journal.cli.think.validation.facet.requires.activity = { $facet_flag } exige { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } est incompatible avec { $segments_flag } et { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } exige { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 est incompatible avec { $segments_flag } sur plusieurs processus de travail ; fixe une limite positive pour { $jobs_flag } ou utilise { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } ne peut pas être combiné avec { $activity_flag }

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } est incompatible avec { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } exige { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } exige { $day_flag } et { $segment_flag } et ne peut pas être combiné avec un autre mode de réflexion

journal.cli.think.validation.retry.unit = { $retry_unit_flag } exige { $day_flag } et { $retry_cause_flag }, sans autre mode de réflexion

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } doit être compris entre 1 et 32

journal.cli.think.validation.segments.incompatible = { $segments_flag } est incompatible avec { $segment_flag } et { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } est incompatible avec { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } et { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } est incompatible avec { $segment_flag }, { $segments_flag }, { $activity_flag } et { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } exige une demande de retraitement complet d’une journée

journal.cli.think.wait.cortex = échec de l’attente de Cortex : { $error }

journal.cli.think.wait.failed = échec de l’attente : { $error }

journal.cli.transcribe.audio.directory = Le fichier audio doit être dans un répertoire de segment ({ $pattern }). Répertoire parent : { $parent }

journal.cli.transcribe.audio.format = Format audio non pris en charge : { $extension }. Formats acceptés : { $formats }

journal.cli.transcribe.audio.missing = Fichier audio introuvable.{ $line_break }  Chemin absolu testé :             { $absolute }{ $line_break }  Chemin relatif au journal testé : { $relative }

journal.cli.transcribe.backend.choice = argument { $backend_flag } : choix non valide : "{ $backend }" (choisis parmi { $choices })

journal.cli.transcribe.backend.duplicate = argument { $backend_flag } : une seule occurrence autorisée

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb } : impossible de lire { $count } jour
    [many] { $verb } : impossible de lire { $count } de jours
   *[other] { $verb } : impossible de lire { $count } jours
}

journal.cli.transcribe.batch.day.record = { $verb } : jours illisibles : { $count }

journal.cli.transcribe.batch.failed = transcription : échecs : { $failed }

journal.cli.transcribe.claim.input.cancelled = vérification de l’entrée de traitement annulée

journal.cli.transcribe.claim.input.changed.commit = l’entrée de traitement a changé avant l’enregistrement

journal.cli.transcribe.claim.input.changed.open = l’entrée de traitement a changé pendant son ouverture

journal.cli.transcribe.claim.input.changed.read = l’entrée de traitement a changé pendant sa lecture

journal.cli.transcribe.claim.input.no.attempt = aucune tentative de sortie pour cette entrée

journal.cli.transcribe.claim.input.not.file = l’entrée de traitement n’est pas un fichier ordinaire

journal.cli.transcribe.claim.lock.invalid = entrée de verrou persistant { $name } non valide

journal.cli.transcribe.claim.lock.missing = parent du verrou persistant manquant : { $path }

journal.cli.transcribe.claim.lock.mode = mode { $mode } pour l’entrée de verrou persistant, 600 attendu : { $path }

journal.cli.transcribe.claim.lock.namespace = l’entrée de verrou persistant a changé pendant l’acquisition : { $path }

journal.cli.transcribe.claim.lock.parent.changed = le parent du verrou persistant a changé pendant l’acquisition : { $path }

journal.cli.transcribe.claim.parent.missing = répertoire parent manquant

journal.cli.transcribe.claim.root.absent = la racine du journal n’existe pas

journal.cli.transcribe.claim.root.absolute = la racine du journal doit être un chemin absolu

journal.cli.transcribe.claim.root.ancestor = la racine canonique du journal a un ancêtre non UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = la racine canonique du journal n’est pas un chemin absolu

journal.cli.transcribe.claim.root.changed = la source du journal a changé pendant l’acquisition

journal.cli.transcribe.claim.root.component = la racine canonique du journal n’a pas de composant final

journal.cli.transcribe.claim.root.directory = la racine du journal n’est pas un répertoire

journal.cli.transcribe.claim.root.invalid = racine du journal { $path } non valide : { $detail }

journal.cli.transcribe.claim.root.io = { $operation } : { $reason }

journal.cli.transcribe.claim.root.unsupported = racine du journal { $path } non prise en charge : { $detail }

journal.cli.transcribe.claim.segment.not.covered = le segment n’est pas couvert par ces tentatives de sortie

journal.cli.transcribe.claim.target.name = nom de cible du verrou manquant

journal.cli.transcribe.config.backend = { $key } non valide dans la configuration du journal ; choix possibles : { $backends }

journal.cli.transcribe.error.asset.absent = fichier non vide du modèle { $asset } introuvable ; chemins parcourus : { $paths }

journal.cli.transcribe.error.asset.digest = le fichier du modèle { $asset } à { $path } a pour { $code_sha256 } { $actual }, valeur attendue : { $expected }

journal.cli.transcribe.error.asset.executable = impossible de déterminer l’exécutable en cours : { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } ne fournit pas de fichier non vide pour le modèle { $asset }

journal.cli.transcribe.error.audio.budget = limite de { $limit } échantillons décodés dépassée pour { $path }

journal.cli.transcribe.error.audio.corrupt = entrée audio { $path } corrompue : { $detail }

journal.cli.transcribe.error.audio.empty = entrée audio vide : { $path }

journal.cli.transcribe.error.audio.ffmpeg = erreur { $code_ffmpeg } pour { $path } : { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } itération ({ $flushed } échantillon vidé ; { $remaining } encore en retard)
        [many] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } itération ({ $flushed } d’échantillons vidés ; { $remaining } encore en retard)
       *[other] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } itération ({ $flushed } échantillons vidés ; { $remaining } encore en retard)
    }
    [many] { $flushed ->
        [one] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } d’itérations ({ $flushed } échantillon vidé ; { $remaining } encore en retard)
        [many] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } d’itérations ({ $flushed } d’échantillons vidés ; { $remaining } encore en retard)
       *[other] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } d’itérations ({ $flushed } échantillons vidés ; { $remaining } encore en retard)
    }
   *[other] { $flushed ->
        [one] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } itérations ({ $flushed } échantillon vidé ; { $remaining } encore en retard)
        [many] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } itérations ({ $flushed } d’échantillons vidés ; { $remaining } encore en retard)
       *[other] le vidage du rééchantillonneur n’a pas convergé pour { $path } après { $iterations } itérations ({ $flushed } échantillons vidés ; { $remaining } encore en retard)
    }
}

journal.cli.transcribe.error.audio.io = erreur { $code_i_o } pour { $path } : { $error }

journal.cli.transcribe.error.audio.sample.rate = fréquence d’échantillonnage { $code_wav } non valide : { $rate }

journal.cli.transcribe.error.audio.samples = aucun échantillon audio décodé depuis { $path }

journal.cli.transcribe.error.audio.sidecar.create = impossible de créer le fichier annexe { $code_f32le } { $path } : { $error }

journal.cli.transcribe.error.audio.sidecar.sync = impossible de synchroniser le fichier annexe { $code_f32le } { $path } : { $error }

journal.cli.transcribe.error.audio.sidecar.write = impossible d’écrire le fichier annexe { $code_f32le } { $path } : { $error }

journal.cli.transcribe.error.audio.stream = aucun flux audio dans { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] Données WAV trop volumineuses pour un champ { $riff_u32 } : { $samples } échantillon
    [many] Données WAV trop volumineuses pour un champ { $riff_u32 } : { $samples } d’échantillons
   *[other] Données WAV trop volumineuses pour un champ { $riff_u32 } : { $samples } échantillons
}

journal.cli.transcribe.error.backend.memory = aucun moteur { $code_stt } utilisable (mémoire disponible : { $available }, minimum en local : { $floor })

journal.cli.transcribe.error.backend.platform = moteur { $code_stt } indisponible sur cette plateforme hôte : { $backend }

journal.cli.transcribe.error.cancelled = transcription intégrée annulée avant son enregistrement

journal.cli.transcribe.error.claim = impossible d’obtenir l’accès exclusif pour transcrire { $path } : { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = le traitement confidentiel de l’audio est désactivé

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = le traitement confidentiel bloque le moteur { $code_stt } { $backend } ; l’audio brut doit rester en local

journal.cli.transcribe.error.confidential.failure = transcription confidentielle ({ $reason }) : { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = le moteur { $code_stt } hébergé a renvoyé { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = le moteur { $code_stt } hébergé a renvoyé { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = échec de la vérification d’admission au traitement confidentiel

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = le canal d’attestation du traitement confidentiel n’est pas prêt

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = le point de terminaison du traitement confidentiel n’a pas d’identifiant

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = le traitement confidentiel n’a pas de point de terminaison confidentiel { $code_byo }

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = le traitement confidentiel n’est plus actif

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = une entrée de mot était vide

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = il manquait une clé obligatoire dans une entrée de mot

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = il manquait `end` dans une entrée de mot

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = il manquait `start` dans une entrée de mot

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = il manquait `word` dans une entrée de mot

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = une entrée de mot n’était pas un objet

journal.cli.transcribe.error.confidential.word.contract = la réponse du moteur { $code_stt } hébergé ne respectait pas le contrat du format { $code_json } détaillé : { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = la réponse ne contenait aucun tableau de mots

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = la réponse contenait du texte, mais aucun repère temporel des mots

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = la réponse n’était pas un objet

journal.cli.transcribe.error.confidential.word.response.was.not.json = la réponse n’était pas au format { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = le champ `{ $key }` du mot n’était pas un nombre fini (valeur trouvée : { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason } : { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = la sortie { $code_json } du programme auxiliaire n’était pas un objet

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = champ { $key } non valide dans la réponse du programme auxiliaire

journal.cli.transcribe.error.coreml.helper.response.missing.key = champ { $key } manquant dans la réponse du programme auxiliaire

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = champ { $code_token_timings } manquant dans la réponse du programme auxiliaire

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = le programme auxiliaire a renvoyé le texte sans repères temporels des unités de texte

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = regroupement des repères temporels du programme auxiliaire : aucun mot

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = la version { $code_json } du programme auxiliaire n’était pas un objet

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = champ { $field } manquant dans la réponse de version du programme auxiliaire

journal.cli.transcribe.error.coreml.missing.stderr.pipe = tube { $code_stderr } manquant

journal.cli.transcribe.error.coreml.missing.stdout.pipe = tube { $code_stdout } manquant

journal.cli.transcribe.error.coreml.name.reader.panicked = panique du lecteur { $name }

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = le modèle { $code_parakeet } { $code_coreml } n’est pas encore installé : { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = le programme auxiliaire { $code_parakeet } s’est terminé avec { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = programme auxiliaire { $code_parakeet } manquant : { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = le programme auxiliaire { $code_parakeet } n’est pas un fichier : { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = le programme auxiliaire { $code_parakeet } n’est pas exécutable : { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = délai dépassé pour le programme auxiliaire { $code_parakeet }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = délai dépassé pour le programme auxiliaire { $code_parakeet } après { $seconds } s

journal.cli.transcribe.error.coreml.publication.busy = verrou de publication { $code_parakeet } { $code_coreml } occupé

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = le repère temporel de l’unité de texte doit être un objet

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = le périphérique doit être l’un de : { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason } : { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } est pris en charge uniquement sous linux et windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = le programme auxiliaire { $code_parakeet } n’est pas encore prêt.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = la réponse contient du texte, mais aucun repère temporel des mots

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = le repère temporel du mot contient une valeur numérique non valide

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = le texte du repère temporel du mot était vide

journal.cli.transcribe.error.input.inspect = impossible d’examiner l’entrée { $path } : { $detail }

journal.cli.transcribe.error.orphan = impossible de supprimer le fichier { $code_npz } orphelin { $path } : { $detail }

journal.cli.transcribe.error.payload.parent = la destination de la transcription n’a pas de répertoire parent

journal.cli.transcribe.error.process.admission = échec de l’admission au lancement hébergé : { $reason }

journal.cli.transcribe.error.process.capability = capacité de l’hôte indisponible : { $needed }

journal.cli.transcribe.error.process.command = impossible de lancer une commande vide

journal.cli.transcribe.error.process.confirm = échec de la confirmation après lancement pour le pid { $pid } : { $error }

journal.cli.transcribe.error.process.explicit = cette autorité n’est pas explicitement sans propriétaire

journal.cli.transcribe.error.process.identity = impossible de relever l’identité liée à la naissance du pid { $pid }

journal.cli.transcribe.error.process.log = impossible de préparer le log d’exploitation : { $error }

journal.cli.transcribe.error.process.output = sortie du processus enfant indisponible

journal.cli.transcribe.error.process.spawn = impossible de lancer le processus enfant : { $error }

journal.cli.transcribe.error.process.terminate = impossible d’arrêter le processus enfant : { $error }

journal.cli.transcribe.error.process.unowned.reason = la raison de { $code_explicitlyunowned } ne peut pas être vide

journal.cli.transcribe.error.speaker.analysis = échec de l’analyse des personnes qui parlent : { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = l’énoncé de la transcription complète n’a pas de champ { $field } valide

journal.cli.transcribe.error.terminal.payload = impossible de préparer les données de fin de traitement : { $detail }

journal.cli.transcribe.error.terminal.payload.path = impossible de préparer ou de supprimer les données de fin de traitement { $path } : { $detail }

journal.cli.transcribe.error.terminal.request = impossible de sérialiser la requête d’écriture de fin de traitement : { $detail }

journal.cli.transcribe.error.transcript.payload = impossible de préparer les données de transcription : { $detail }

journal.cli.transcribe.error.transcript.payload.path = impossible de préparer ou de supprimer les données de transcription { $path } : { $detail }

journal.cli.transcribe.error.transcript.request = impossible de sérialiser la requête d’écriture de la transcription : { $detail }

journal.cli.transcribe.error.vad.contract.exit = erreur de contrat du programme auxiliaire { $code_vad } (code de sortie { $code }) : { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = erreur de contrat du programme auxiliaire { $code_vad } (code de sortie { $code }) : { $detail } : { $stderr }

journal.cli.transcribe.error.vad.contract.signal = erreur de contrat du programme auxiliaire { $code_vad } (sans code de sortie) : { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = erreur de contrat du programme auxiliaire { $code_vad } (sans code de sortie) : { $detail } : { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = impossible de créer le répertoire d’entrée de { $code_vad } : { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = impossible de supprimer le répertoire d’entrée de { $code_vad } : { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = impossible de supprimer le répertoire d’entrée de { $code_vad } : l’entrée est encore utilisée

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = impossible d’envoyer la requête { $code_vad } : { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = impossible de sérialiser la requête { $code_vad } : { $error }

journal.cli.transcribe.error.vad.error.empty = la réponse d’erreur de { $code_vad } était vide

journal.cli.transcribe.error.vad.error.many = la réponse d’erreur de { $code_vad } contenait plusieurs lignes

journal.cli.transcribe.error.vad.error.utf8 = la réponse d’erreur de { $code_vad } n’était pas en { $code_utf_8 } : { $error }

journal.cli.transcribe.error.vad.helper = programme auxiliaire { $code_vad } { $reason } (code de sortie { $code }) : { $detail }

journal.cli.transcribe.error.vad.launch.failed = impossible de lancer le programme auxiliaire { $code_vad } { $path } : { $detail }

journal.cli.transcribe.error.vad.response.empty = la réponse de { $code_vad } était vide

journal.cli.transcribe.error.vad.response.many = la réponse de { $code_vad } contenait plusieurs lignes

journal.cli.transcribe.error.vad.response.utf8 = la réponse de { $code_vad } n’était pas en { $code_utf_8 } : { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = schéma, raison ou détail manquant dans la réponse d’erreur de { $code_vad }

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = la réponse d’erreur de { $code_vad } doit être un objet

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = la réponse d’erreur de { $code_vad } ne respecte pas son schéma

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = la réponse d’erreur de { $code_vad } n’était pas au format { $code_json } : { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_stdin } du programme auxiliaire { $code_vad } était indisponible

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = le programme auxiliaire { $code_vad } s’est terminé sans code de sortie

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = la réponse de { $code_vad } utilise un schéma inconnu

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = aucun booléen { $code_has_speech } dans la réponse de { $code_vad }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = aucun champ { $field } non vide dans la réponse de { $code_vad }

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = aucun champ { $field } fini et positif ou nul dans la réponse de { $code_vad }

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = la réponse de { $code_vad } ne contient aucun tableau de parole

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = la réponse de { $code_vad } doit être un objet

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = la réponse de { $code_vad } n’était pas au format { $code_json } : { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = une entrée de parole { $code_vad } se termine avant son début

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = aucun indice d’échantillon { $field } valide dans l’entrée de parole { $code_vad }

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = l’entrée de parole { $code_vad } doit être un objet

journal.cli.transcribe.error.vad.wait.failed = impossible d’attendre le programme auxiliaire { $code_vad } : { $detail }

journal.cli.transcribe.error.vad.write = impossible d’écrire l’entrée { $code_vad } : { $detail }

journal.cli.transcribe.error.voice.wait = la transcription limitée à la voix du propriétaire est en attente : { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = l’admission du programme auxiliaire à limites imposées n’a pas abouti avant son échéance

journal.cli.transcribe.error.windows.blocked = { $detail } ; le nettoyage d’un programme auxiliaire précédent bloque l’admission : { $blockers }

journal.cli.transcribe.error.windows.cancelled = le programme auxiliaire à limites imposées a été annulé

journal.cli.transcribe.error.windows.cleanup = { $detail } ; nettoyage incomplet au retour : { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail } ; nettoyage incomplet au retour : { $cleanup } ; le nettoyage d’un programme auxiliaire précédent bloque l’admission : { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = conflit d’admission pour le nettoyage du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.cleanup.pending = le nettoyage d’un précédent programme auxiliaire à limites imposées bloque l’admission

journal.cli.transcribe.error.windows.current.directory.not.directory = le chemin courant du programme auxiliaire à limites imposées n’est pas un répertoire

journal.cli.transcribe.error.windows.current.directory.outside.package = le répertoire courant du programme auxiliaire à limites imposées se trouve hors de la racine de son paquet

journal.cli.transcribe.error.windows.current.directory.unavailable = impossible de déterminer le chemin canonique du répertoire courant du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.deadline.exceeded = le programme auxiliaire à limites imposées n’a pas terminé avant son échéance

journal.cli.transcribe.error.windows.executable.not.file = l’exécutable du programme auxiliaire à limites imposées n’est pas un fichier ordinaire

journal.cli.transcribe.error.windows.executable.outside.package = l’exécutable du programme auxiliaire à limites imposées se trouve hors de la racine de son paquet

journal.cli.transcribe.error.windows.executable.unavailable = impossible de déterminer le chemin canonique de l’exécutable du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.input.limit.exceeded = l’entrée du programme auxiliaire à limites imposées dépasse sa limite déclarée en octets

journal.cli.transcribe.error.windows.input.write.failed = échec de l’écriture de l’entrée du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.io.worker.start.failed = impossible de démarrer le fil d’exécution { $code_i_o } pour { $stream } du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.job.not.quiescent = le programme auxiliaire à limites imposées s’est terminé sans confirmer que le Job n’avait plus de processus

journal.cli.transcribe.error.windows.launch.failed = le programme auxiliaire à limites imposées a échoué avant que l’identité du processus enfant sous contrôle soit disponible

journal.cli.transcribe.error.windows.launch.finalization.failed = échec de la finalisation du lancement natif : { $detail }

journal.cli.transcribe.error.windows.missing.system.root = l’environnement du programme auxiliaire à limites imposées doit contenir { $code_systemroot } avec une valeur non vide

journal.cli.transcribe.error.windows.output.limit.exceeded = la sortie { $stream } du programme auxiliaire à limites imposées a dépassé sa limite déclarée en octets

journal.cli.transcribe.error.windows.output.read.failed = échec de la lecture de la sortie { $stream } du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.package.root.unavailable = impossible de déterminer le chemin canonique de la racine du paquet du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.path.environment.refused = l’environnement du programme auxiliaire à limites imposées ne peut pas contenir { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = le chemin du programme auxiliaire à limites imposées ne peut pas être représenté dans la commande gérée de Windows

journal.cli.transcribe.error.windows.process.observation.failed = échec de l’observation du processus du programme auxiliaire à limites imposées

journal.cli.transcribe.error.windows.zero.limit = la limite en octets de { $stream } du programme auxiliaire à limites imposées doit être non nulle

journal.cli.transcribe.error.windows.zero.timeout = le délai du programme auxiliaire à limites imposées doit être non nul

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } sort des limites d’une journée

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } ne correspond pas aux dimensions

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } est trop élevé

journal.cli.transcribe.error.writer.cancelled = l’enregistrement de la transcription a été annulé avant l’admission

journal.cli.transcribe.error.writer.destination = la destination existe déjà : { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } doit être { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration et noisy doivent être fournis ensemble

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = le nombre de valeurs { $code_durations_s } ne correspond pas aux dimensions

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } doit contenir des valeurs { $code_f32 } finies

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder ne peut pas être vide

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } doit être un booléen

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } doit être un nombre fini

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } doit être une chaîne de caractères

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } doit être un tableau

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } doit être un entier

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } doit être un entier non signé

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = les nombres de l’en-tête doivent être finis

journal.cli.transcribe.error.writer.id.range = id doit être compris dans { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = bloc de données { $code_f32 } non valide

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } et { $code_npz_path } doivent être deux fichiers du même répertoire avec le même nom de base

journal.cli.transcribe.error.writer.missing.required.field.key = champ obligatoire { $key } manquant

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } est obligatoire si { $code_noisy_rms } est présent

journal.cli.transcribe.error.writer.npz.cancelled = annulé

journal.cli.transcribe.error.writer.npz.count = { $code_npz } contient un nombre de membres inattendu

journal.cli.transcribe.error.writer.npz.members = les membres de { $code_npz } ne respectent pas le contrat du fichier annexe de transcription

journal.cli.transcribe.error.writer.npz.missing = le membre { $name } manque dans { $code_npz }

journal.cli.transcribe.error.writer.npz.parent = la destination npz n’a pas de répertoire parent

journal.cli.transcribe.error.writer.npz.readback = le membre { $name } de { $code_npz } a changé après écriture et relecture

journal.cli.transcribe.error.writer.output.path.has.no.parent = le chemin de sortie n’a pas de répertoire parent

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = les chemins de sortie ne peuvent pas être vides

journal.cli.transcribe.error.writer.payload.finite = valeur non finie dans les données de plongement vectoriel à la ligne { $row }, colonne { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } doit être { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = la taille des données ne correspond pas à { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = instantané jsonl précédent manquant

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = instantané npz précédent manquant

journal.cli.transcribe.error.writer.prior.restore.refused = restauration de l’état précédent refusée

journal.cli.transcribe.error.writer.private.stage.is.missing = zone de préparation privée manquante

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = la copie privée de la transcription ne correspondait pas au fichier préparé

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = fichier jsonl privé de la transcription manquant

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = le nombre arrondi de l’en-tête n’est pas représentable en { $code_json }

journal.cli.transcribe.error.writer.schema = schéma inconnu : { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } doit être un objet

journal.cli.transcribe.error.writer.shape.byte.count.overflows = dépassement du nombre d’octets des dimensions

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = les dimensions doivent être { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = les dimensions indiquent trop de lignes

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } est obligatoire avec { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } est obligatoire avec { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker doit être une chaîne, un entier, null ou absent

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } est obligatoire si { $code_loud_windows } est positif

journal.cli.transcribe.error.writer.stage.path.already.exists = le chemin de préparation existe déjà

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = le chemin de préparation est un lien symbolique

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = le chemin de préparation n’est pas un répertoire privé

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = suppression du fichier npz périmé refusée

journal.cli.transcribe.error.writer.statement = énoncé { $index } : { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = l’énoncé { $index } répète l’identifiant { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = l’identifiant de l’énoncé n’est pas un identifiant d’énoncé de transcription

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = l’identifiant de l’énoncé est en dehors de { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = l’identifiant manque dans l’énoncé { $index }

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = le nombre de valeurs { $code_statement_ids } ne correspond pas aux dimensions

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = les identifiants des énoncés doivent être uniques

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = le texte de l’énoncé s’est terminé avant sa longueur sans espaces périphériques

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = le texte de l’énoncé n’est pas en { $code_utf_8 } valide

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = text doit être une chaîne non vide

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } doit être positif ou nul

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } doit être true s’il est présent

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = version { $expected } attendue, version { $version } reçue

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } est manquant

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } doit être fini

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } non valide : { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = intervalle { $index } : { $code_end_s } { $end_s } dépasse { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = l’intervalle { $index } contient des clés inattendues

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = l’intervalle { $index } est un doublon exact

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = l’intervalle { $index } est inversé : { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = l’intervalle { $index } doit être un objet

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = { $code_start_s } de l’intervalle { $index } doit être positif ou nul

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges doit être un tableau

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = les intervalles doivent être triés : l’intervalle { $index } est mal placé

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = la preuve des tours de parole contient des clés inattendues

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = la preuve des tours de parole doit être un objet

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version doit être une chaîne

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = champ supplémentaire central à { $extra_at } : { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = en-tête central à { $central_header_start } : { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = nom central à { $name_at } : { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = l’élément du répertoire central dépasse la fin de l’archive

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = signature centrale à { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = scalaire { $code_cp437 }

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = le nom signalé n’est pas en { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = en-tête local à { $header_start } : { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = signature locale à { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = les ensembles brut et exposé du répertoire central ne correspondent pas

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = un membre brut du répertoire central est absent de l’index ZIP

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = coordonnée exposée du répertoire central en double

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = CRC du champ de chemin Unicode différent de la valeur attendue

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = le champ supplémentaire de chemin Unicode n’est pas en { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = champ supplémentaire de chemin Unicode trop court

journal.cli.transcribe.error.writer.zip.unproved = nom du membre ZIP { $index } non prouvé : { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = archive ZIP illisible : { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = noms de membres ZIP en conflit : { $name }

journal.cli.transcribe.feed.failure = impossible d’alimenter l’ensemble de voix candidates pour { $path } : { $detail }

journal.cli.transcribe.feed.parse = impossible d’analyser la transcription : { $detail }

journal.cli.transcribe.feed.pool.lock = échec du verrouillage de l’ensemble de voix candidates : { $detail }

journal.cli.transcribe.feed.pool.read = impossible de lire l’ensemble de voix candidates : { $detail }

journal.cli.transcribe.feed.pool.width = la largeur du centroïde de l’ensemble de voix candidates ne correspond pas

journal.cli.transcribe.feed.pool.write = impossible d’écrire l’ensemble de voix candidates : { $detail }

journal.cli.transcribe.feed.read = impossible de lire la transcription : { $detail }

journal.cli.transcribe.feed.unreadable = impossible de lire la transcription terminée ou les plongements vectoriels

journal.cli.transcribe.file.failed = { $file } : échec de la transcription ({ $reason }) ; détails : { $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }Transcrire des fichiers audio avec un moteur { $stt } interchangeable et une analyse native des personnes qui parlent{ $line_break }{ $line_break }arguments positionnels :{ $line_break }  { $input }            Chemin du fichier audio dans un répertoire de segment du journal, par exemple{ $line_break }                        { $sample }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }Transcrire par lot tous les segments audio{ $line_break }                        non traités du journal{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }Retraiter le fichier en écrasant les sorties existantes{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        Moteur { $stt } à utiliser (prime sur la configuration{ $line_break }                        et le choix automatique selon les ressources){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Activer la sortie détaillée{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Activer les logs de débogage

journal.cli.transcribe.installation.capability.mismatch = la capacité de la génération ne correspond pas à l’installation actuelle

journal.cli.transcribe.installation.coded = { $code } : { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd } : plateforme non prise en charge

journal.cli.transcribe.installation.grant.kind = type d’autorisation de génération inattendu

journal.cli.transcribe.installation.grant.required = autorisation authentifiée de génération absente ou en double

journal.cli.transcribe.installation.helper.parent = { $helper } : l’exécutable en cours n’a pas de répertoire parent

journal.cli.transcribe.installation.id.encoding = identifiant de génération hors { $unicode }

journal.cli.transcribe.installation.lock.kind = le verrou de génération n’est pas un fichier ordinaire

journal.cli.transcribe.installation.metadata.malformed = métadonnées de génération mal formées

journal.cli.transcribe.installation.metadata.partial = métadonnées de génération partielles

journal.cli.transcribe.installation.metadata.required = métadonnées de génération manquantes

journal.cli.transcribe.installation.metadata.unverified = les métadonnées de génération n’ont pas de capacité de lancement authentifiée

journal.cli.transcribe.installation.obsolete = marqueur de descripteur de génération { $windows } obsolète

journal.cli.transcribe.installation.platform = { $code } : { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = la provenance du lancement de la génération ne correspond pas à cette racine

journal.cli.transcribe.installation.stamp = { $code } : { $path } : { $error }

journal.cli.transcribe.installation.token.encoding = jeton de génération hors { $unicode }

journal.cli.transcribe.owner.running = ton journal est en cours d’exécution et transcrit lui-même les enregistrements. importe plutôt l’enregistrement avec "{ $import }".

journal.cli.transcribe.owner.stopped = ton journal est à l’arrêt. démarre-le avec "{ $up }", puis importe l’enregistrement avec "{ $import }" ; ton journal le transcrira.

journal.cli.transcribe.selection.conflict = { $all_flag } et { $input } s’excluent mutuellement

journal.cli.transcribe.selection.missing = indique { $input } ou { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = échec de l’étiquetage audio pour toutes les fenêtres : { $detail }

journal.cli.transcribe.sound.engine.absent = le moteur ced n’est pas installé

journal.cli.transcribe.sound.failed = échec de l’étiquetage audio : { $error }

journal.cli.transcribe.sound.helper.executable = le binaire auxiliaire ced n’est pas exécutable : { $path }

journal.cli.transcribe.sound.helper.io = erreur d’E/S du programme auxiliaire ced : { $detail }

journal.cli.transcribe.sound.helper.large = la réponse de ced a dépassé 64 MiB

journal.cli.transcribe.sound.helper.missing = binaire auxiliaire ced manquant : { $path }

journal.cli.transcribe.sound.helper.parent = l’exécutable actuel n’a pas de répertoire parent

journal.cli.transcribe.sound.helper.response = la réponse du programme auxiliaire ced n’était pas du JSON valide : { $detail }

journal.cli.transcribe.sound.helper.spawn = impossible de démarrer le programme auxiliaire ced : { $detail }

journal.cli.transcribe.sound.helper.unresolved = programme auxiliaire ced non résolu : { $detail }

journal.cli.transcribe.sound.helper.windows = CED exige l’appelant hôte Windows

journal.cli.transcribe.sound.package.platform = plateforme CED non prise en charge : { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = la vérification du paquet CED Windows exige un environnement d’exécution Windows

journal.cli.transcribe.sound.prepare = impossible de préparer l’audio pour l’étiquetage : { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = le programme de vérification ced a renvoyé une réponse inattendue : { $response }

journal.cli.transcribe.sound.probe.unexpected = la vérification ced a renvoyé une réponse inattendue : { $response }

journal.cli.transcribe.sound.schema = l’étiquetage audio a renvoyé un schéma de réponse inattendu

journal.cli.transcribe.sound.unsupported = étiquetage audio désactivé : ressources ced non prises en charge sur { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = l’étiquetage audio a renvoyé un nombre inattendu de fenêtres

journal.cli.transcribe.sound.window.ok = l’étiquetage audio a renvoyé une fenêtre sans champ { $field }

journal.cli.transcribe.sound.windows.launch = échec du lancement du programme auxiliaire CED : { $error }

journal.cli.transcribe.sound.windows.library = la bibliothèque demandée pour CED ne correspond pas au paquet signé

journal.cli.transcribe.sound.windows.package.bin = l’exécutable en cours ne se trouve pas dans le répertoire bin du paquet

journal.cli.transcribe.sound.windows.package.member = le contenu signé de l’app CED refuse { $member } : { $error }

journal.cli.transcribe.sound.windows.package.parent = l’exécutable en cours n’a pas de répertoire parent

journal.cli.transcribe.sound.windows.package.root = le répertoire bin n’a pas de racine de paquet

journal.cli.transcribe.sound.windows.probe = le programme auxiliaire CED a renvoyé une réponse de vérification non valide

journal.cli.transcribe.sound.windows.root = { $variable } n’est pas défini

journal.cli.transcribe.sound.windows.signed = CED sous Windows exige le programme auxiliaire du paquet signé et sa commande déclarée

journal.cli.transcribe.stage.confidential.cap = l’audio dure { $seconds } s et son envoi représenterait { $bytes } octets ; le STT confidentiel accepte au plus { $limit } octets

journal.cli.transcribe.stage.confidential.verification.clear = impossible d’effacer la vérification de la transcription confidentielle pour { $path } : { $error }

journal.cli.transcribe.stage.confidential.verification.record = impossible d’enregistrer la vérification de la transcription confidentielle pour { $path } : { $error }

journal.cli.transcribe.stage.embedded.missing.draft = le parcours de reconnaissance n’a pas de file d’attente de brouillon

journal.cli.transcribe.stage.embedded.range.missing = intervalle de tour de parole fusionné manquant

journal.cli.transcribe.stage.embedded.scratch = impossible de créer l’espace temporaire du mode intégré : { $error }

journal.cli.transcribe.stage.output.parent = le chemin de transcription n’a pas de parent

journal.cli.transcribe.stage.owner.deleted.unrecorded = l’original a été supprimé après le filtrage des voix, mais l’évènement de suppression n’a pas été enregistré

journal.cli.transcribe.stage.owner.helper.outdated = l’utilitaire d’analyse des locuteurs est trop ancien pour les intervalles de chevauchement ou les tours de parole

journal.cli.transcribe.stage.owner.not.deleted = l’original de l’enregistrement filtré n’a pas été supprimé cette fois : { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = enregistre une voix dans "intervenants" ou désactive { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = enregistre une voix dans "intervenants" pour terminer cet enregistrement filtré

journal.cli.transcribe.summary = { $processed } traités, { $skipped } ignorés (déjà transcrits)

journal.cli.transcribe.summary.deferred = { $processed } traités, { $skipped } ignorés (déjà transcrits), { $deferred } différés (fournisseur pas encore prêt, nouvelle tentative à venir)

journal.cli.transcribe.summary.deferred.failed = { $processed } traités, { $skipped } ignorés (déjà transcrits), { $deferred } différés (fournisseur pas encore prêt, nouvelle tentative à venir), { $failed } en échec

journal.cli.transcribe.summary.failed = { $processed } traités, { $skipped } ignorés (déjà transcrits), { $failed } en échec

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command } : erreur : { $message }

journal.cli.client.error.port.closed = l’accès local par ce port est fermé. utilise le compte qui fait tourner ton journal, vérifie que le bon journal est sélectionné et réessaie sans { $variable }.

journal.cli.backup.restore.begun.backup.not.found = échec de la restauration : une restauration précédente s’est arrêtée en cours de route, et la sauvegarde qu’elle copiait ne se trouve pas dans le stockage que tu as saisi. si tu as saisi des détails de stockage la première fois, saisis les mêmes. sinon, exécute `solstone journal recovery retry`. ou crée un nouveau journal et choisis la restauration pendant la configuration.

journal.cli.backup.skipped.turning.off = ta sauvegarde est en cours de désactivation et de suppression, cette opération n’a donc pas été exécutée.

journal.cli.backup.destination.refused.setup.cut.short = une configuration précédente y a été interrompue et ne peut pas être terminée. utilise un dossier vide dans ton compartiment. rien n’a été enregistré.

journal.cli.backup.enable.refused.auth.failed = la destination a refusé les identifiants. rien n’a été activé.

journal.cli.backup.enable.refused.bucket.not.found = ces identifiants ne permettent pas d’ouvrir un compartiment de ce nom. vérifie son nom dans le dépôt. rien n’a été activé.

journal.cli.backup.enable.refused.locked = la sauvegarde à cette destination est occupée. réessaie dans un instant. rien n’a été activé.

journal.cli.backup.enable.refused.other = impossible d’ouvrir la destination. vérifie le dépôt et les identifiants, puis réessaie. rien n’a été activé.

journal.cli.backup.enable.refused.repository.key.refused = il y a déjà une sauvegarde à cet endroit que ta clé de récupération ne peut pas ouvrir. choisis une autre destination. rien n’a été activé.

journal.cli.backup.enable.refused.setup.cut.short = une configuration précédente y a été interrompue et ne peut pas être terminée. utilise un dossier vide dans ton compartiment. rien n’a été activé.

journal.cli.backup.enable.refused.timeout = la destination n’a pas répondu à temps. vérifie le dépôt et les identifiants, puis réessaie. rien n’a été activé.

journal.cli.backup.existing.enable = la sauvegarde est toujours désactivée. pour utiliser cette sauvegarde, exécute { $command_enable } { $use_existing_backup_flag }.

journal.cli.backup.existing.lead = ton journal a déjà une sauvegarde à cet endroit. si tu l’utilises, les nouvelles copies s’ajoutent à celles qui s’y trouvent. si un autre ordinateur y sauvegarde aussi ton journal, les deux partagent une seule sauvegarde : la désactiver et la supprimer sur l’un la supprime pour les deux.

journal.cli.backup.existing.switch = rien n’a été enregistré. pour utiliser cette sauvegarde, relance la commande avec { $confirm_new_repository_flag } { $use_existing_backup_flag }.

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] { $count } fichier n’a pas pu être lu depuis ta sauvegarde
    [many] { $count } de fichiers n’ont pas pu être lus depuis ta sauvegarde
   *[other] { $count } fichiers n’ont pas pu être lus depuis ta sauvegarde
}

journal.cli.backup.offload.restore.step.unreadable = relance la même restauration. si tout ne revient pas, demande de l’aide. tant que tout n’est pas revenu, laisse ta sauvegarde telle quelle : ne la désactive pas et ne change pas sa destination. elle contient peut-être la seule copie de ce qui n’est pas revenu.

journal.cli.backup.paused = la sauvegarde est en pause, rien n’a donc été exécuté. exécute `{ $resume }` pour la relancer.

journal.cli.backup.prune.busy = une vérification ou un autre nettoyage de la sauvegarde est en cours, cette opération n’a donc pas été exécutée. réessaie plus tard.

journal.cli.backup.prune.damaged = une vérification a détecté un dommage dans ta sauvegarde, le nettoyage est donc suspendu. demande de l’aide pour celle-ci et laisse la sauvegarde telle quelle d’ici là : ne la désactive pas et ne change pas sa destination.

journal.cli.backup.run.failure.not.turned.on.in.portal = Échec de la sauvegarde : la sauvegarde chiffrée n’est pas activée dans le portail des services.

journal.cli.backup.run.taken.over = Échec de la sauvegarde : une autre copie de ton journal a pris en charge la sauvegarde chiffrée, elle est donc désactivée ici.

journal.cli.backup.step.check.storage = si ton stockage ou ses identifiants ont changé, choisis "changer de destination" dans ton journal. pour tout autre cas, demande de l’aide.

journal.cli.backup.step.find.storage = vérifie que ton compartiment et ton dossier existent toujours. s’ils ont été déplacés, choisis "changer de destination" dans ton journal. s’ils ont disparu, demande de l’aide avant de configurer une nouvelle sauvegarde.

journal.cli.backup.step.if.this.stays = si cela persiste, demande de l’aide.

journal.cli.backup.step.link.again = si c’est une ancienne copie de ton journal, arrête-la sans la lier. sinon, ouvre la sauvegarde dans ton journal et choisis "configurer la sauvegarde" pour la lier à nouveau. si sol pbc ne détient plus ton ancienne sauvegarde, cela en démarre une nouvelle. si la liaison est de nouveau refusée, demande de l’aide.

journal.cli.backup.step.support = obtenir de l’aide : { $support_link }

journal.cli.backup.step.try.by.hand = exécute `{ $command_run }` pour réessayer. si cela se reproduit, demande de l’aide.

journal.cli.backup.step.turn.on.in.portal.then.try = active-la là-bas, puis choisis "sauvegarder maintenant" dans ton journal. 30 jours après l’arrêt de la sauvegarde chiffrée, sol pbc supprime la sauvegarde qu’il détient.

journal.cli.backup.teardown.question.command = pour désactiver ta sauvegarde et supprimer tout ceci également, exécute : { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] nouvelle exécution d’archive audio : { $run_id }
    [resume] exécution d’archive audio reprise : { $run_id }
   *[unchanged] exécution d’archive audio, rien de plus à enregistrer : { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason } : { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] fichier inutilisable
    [unreadable] fichier illisible
    [unsupported] endommagé ou format non pris en charge par cette importation
    [changed] fichier modifié après sa première lecture
    [bad_duration] enregistrement vide
    [unsettled_time] heure de début inconnue
    [nonexistent_local_time] heure de début sautée par un changement d’heure
    [conflicting_evidence] heures de début contradictoires
    [interval_conflict] chevauche un autre enregistrement
    [held_by_existing_run] déjà dans une autre exécution
    [duplicate_member] même enregistrement déjà dans cette exécution
    [published_tile] un élément est déjà enregistré pour ce moment
   *[other] autre raison
}

journal.cli.importer.audio.archive.members.included = inclus

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } octets, { $duration } ms) : { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] l’entrée de verrou persistant doit être un fichier ordinaire, mais c’est un répertoire : { $path }
    [symlink] l’entrée de verrou persistant doit être un fichier ordinaire, mais c’est un lien symbolique : { $path }
    [fifo] l’entrée de verrou persistant doit être un fichier ordinaire, mais c’est un tube nommé : { $path }
    [socket] l’entrée de verrou persistant doit être un fichier ordinaire, mais c’est un socket : { $path }
    [reparse_point] l’entrée de verrou persistant doit être un fichier ordinaire, mais c’est un point d’analyse : { $path }
   *[other] l’entrée de verrou persistant n’est pas un fichier ordinaire : { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] le parent du verrou persistant doit être un répertoire, mais c’est un fichier ordinaire : { $path }
    [symlink] le parent du verrou persistant doit être un répertoire, mais c’est un lien symbolique : { $path }
    [fifo] le parent du verrou persistant doit être un répertoire, mais c’est un tube nommé : { $path }
    [socket] le parent du verrou persistant doit être un répertoire, mais c’est un socket : { $path }
    [reparse_point] le parent du verrou persistant doit être un répertoire, mais c’est un point d’analyse : { $path }
   *[other] le parent du verrou persistant n’est pas un répertoire : { $path }
}

journal.cli.transcribe.sound.helper.exit.code = le programme auxiliaire ced s’est arrêté avec le code { $code } : { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = le programme auxiliaire ced a été arrêté avant de terminer : { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = le programme auxiliaire ced ne s’est pas arrêté dans le délai de { $seconds } secondes

journal.cli.transcribe.sound.probe.helper.exit.code = le programme auxiliaire de sonde ced s’est arrêté avec le code { $code } : { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = le programme auxiliaire de sonde ced a été arrêté avant de terminer : { $stderr }

journal.cli.backup.destination.refused.access = ton stockage a refusé l’accès. vérifie le nom du compartiment, et vérifie que ces identifiants permettent d’y lire, d’y écrire et d’y supprimer. rien n’a été enregistré.

journal.cli.backup.destination.refused.backup.key.refused = ton stockage a accepté ces identifiants, mais la clé propre à ton journal n’a pas pu ouvrir la sauvegarde à cet endroit ; rien n’a donc été enregistré. demande de l’aide pour ce problème.

journal.cli.backup.enable.refused.access = ton stockage a refusé l’accès. vérifie le nom du compartiment, et vérifie que ces identifiants permettent d’y lire, d’y écrire et d’y supprimer. rien n’a été activé.

journal.cli.backup.offload.restore.reason.auth.failed = la clé utilisée par ton journal n’a pas pu ouvrir ta sauvegarde

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = la sauvegarde chiffrée n’est pas activée dans le portail des services ; la restauration s’est donc arrêtée

journal.cli.backup.prune.failure.not.turned.on.in.portal = Échec de la purge : la sauvegarde chiffrée n’est pas activée dans le portail des services.

journal.cli.backup.restore.failure.access = échec de la restauration : la destination a refusé l’accès avec ces identifiants ; { $counters }.

journal.cli.backup.restore.failure.auth.failed = échec de la restauration : la clé de récupération saisie n’ouvre pas cette sauvegarde ; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = échec de la restauration : ces identifiants ne permettent pas d’ouvrir le compartiment nommé dans le dépôt ; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = échec de la restauration : la destination a refusé les identifiants ; { $counters }.

journal.cli.backup.restore.failure.locked = échec de la restauration : la sauvegarde à la destination est occupée ; { $counters }.

journal.cli.backup.restore.failure.repo.missing = échec de la restauration : aucune sauvegarde à la destination ; { $counters }.

journal.cli.backup.restore.failure.timeout = échec de la restauration : délai dépassé, opération arrêtée ; { $counters }.

journal.cli.backup.rotation.failure.backup.setup.changed = la configuration de ta sauvegarde a changé avant la fin du remplacement de la clé de récupération ; remplacer la clé à nouveau ne pourra donc pas le terminer. exécute `{ $command_show }` et enregistre la nouvelle clé, tout en gardant aussi l’ancienne. puis demande de l’aide.

journal.cli.backup.rotation.failure.credentials.refused = Échec du remplacement de la clé : la destination a refusé les identifiants.

journal.cli.backup.rotation.failure.journal.busy = une autre modification de ton journal est encore en cours. réessaie dans un instant.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = Échec du remplacement de la clé : la sauvegarde chiffrée n’est pas activée dans le portail des services.

journal.cli.backup.rotation.failure.pds.recovery.bound = impossible de remplacer ta clé de récupération, car le serveur de données personnelles de ton journal en dépend.

journal.cli.backup.rotation.failure.recovery.key.refused = la clé de récupération de ton journal n’ouvre pas cette sauvegarde ; impossible de remplacer la clé ici. demande de l’aide pour ce problème.

journal.cli.backup.rotation.keys.changing = le remplacement par une nouvelle clé de récupération ne s’est pas terminé. exécute `{ $command_show }` et enregistre la nouvelle clé, tout en gardant aussi l’ancienne. remplace à nouveau la clé pour terminer avec la même nouvelle clé. si cela ne fonctionne pas, demande de l’aide.

journal.cli.backup.rotation.keys.replaced = exécute `{ $command_show }` et enregistre la clé affichée. c’est elle qui ouvre désormais ta sauvegarde.

journal.cli.backup.rotation.keys.unchanged = ta clé de récupération n’a pas été remplacée. garde celle que tu as enregistrée.

journal.cli.backup.teardown.already.off = la sauvegarde est déjà désactivée ; il n’y a donc rien à désactiver.

journal.cli.client.erase.backups.unavailable.here = erreur : ton journal ne peut pas retirer d’éléments de tes sauvegardes. passe { $skip_backups } pour effacer uniquement de ton journal.

journal.cli.importer.instagram.archived = publication Instagram archivée
journal.cli.importer.instagram.chats = discussions Instagram laissées de côté : { $value }
journal.cli.importer.instagram.comment = commentaire Instagram
journal.cli.importer.instagram.left = autres fichiers de cet export non ouverts : { $value }
journal.cli.importer.instagram.mediaonly = choisis le ZIP contenant ton activité Instagram au format JSON.
journal.cli.importer.instagram.newchats = discussions Instagram avec des messages à ajouter : { $value }
journal.cli.importer.instagram.nothing = aucun élément trouvé : publication, story, reel, commentaire ou discussion Instagram. choisis un ZIP d’activité Instagram en JSON.
journal.cli.importer.instagram.omitted = éléments de messages laissés de côté, comme les réactions ou les stickers : { $value }
journal.cli.importer.instagram.picturechoice = photos de tes publications et de tes stories
journal.cli.importer.instagram.picturesinchats = importer de petites copies des photos de tes publications, de tes stories et des discussions que tu importes
journal.cli.importer.instagram.picturesonposts = importer de petites copies des photos de tes publications et de tes stories
journal.cli.importer.instagram.post = publication Instagram
journal.cli.importer.instagram.reach = jusqu’où remonter pour importer les discussions Instagram
journal.cli.importer.instagram.reaction = mention j’aime Instagram
journal.cli.importer.instagram.reel = reel Instagram
journal.cli.importer.instagram.several = ce ZIP contient plusieurs exports Instagram. choisis un seul export à la fois.
journal.cli.importer.instagram.small = inclure les mentions j’aime
journal.cli.importer.instagram.smallfound = mentions j’aime laissées de côté : { $value }
journal.cli.importer.instagram.story = story Instagram
journal.cli.importer.instagram.videos = vidéos et audio laissés de côté dans les publications, stories et reels : { $value }
journal.cli.importer.telegram.actions = avis de Telegram laissés de côté, par exemple l’arrivée d’une personne dans un groupe : { $value }
journal.cli.importer.telegram.edits = quand un même message a une formulation différente, ton journal conserve les deux versions.
journal.cli.importer.telegram.extra = autres détails non reconnus par ton journal : { $value }
journal.cli.importer.telegram.format = dans Telegram Desktop, exporte tes discussions au format JSON. choisis result.json, ou compresse le dossier d’export en ZIP et choisis le ZIP pour inclure les photos.
journal.cli.importer.telegram.limits = Telegram exclut les échanges secrets. certains groupes et canaux peuvent n’afficher que tes messages.
journal.cli.importer.telegram.local = messages sans fuseau horaire, datés selon le fuseau horaire de ton journal : { $value }
journal.cli.importer.telegram.loose = pour inclure les photos, compresse le dossier qui contient result.json en ZIP et choisis le ZIP.
journal.cli.importer.telegram.media = vidéos, messages vocaux, stickers et autres fichiers laissés de côté : { $value }
journal.cli.importer.telegram.missingowner = ce fichier n’a aucun expéditeur que tu puisses choisir comme étant toi. essaie d’exporter tes discussions avec les informations de ton compte.
journal.cli.importer.telegram.omitted = photos laissées de côté par choix : { $value }
journal.cli.importer.telegram.oneside = groupes et canaux où le fichier n’affiche que tes messages : { $value }
journal.cli.importer.telegram.other = autres sections et fichiers laissés de côté : { $value }
journal.cli.importer.telegram.outside = messages en dehors des dates que tu importes : { $value }
journal.cli.importer.telegram.pictures = importer de petites copies des photos de ces discussions
journal.cli.importer.telegram.reach = jusqu’où remonter pour importer les discussions Telegram
journal.cli.importer.telegram.reactions = messages dont les réactions n’apparaîtront pas dans le texte : { $value }
journal.cli.importer.telegram.unread = discussions ou messages que ton journal n’a pas pu lire : { $value }
journal.cli.importer.telegram.unwritten = discussions laissées de côté car ce fichier et tes importations précédentes ne contiennent aucun message de toi : { $value }
journal.cli.importer.tiktok.activity = commentaires et liens à ajouter : { $value }
journal.cli.importer.tiktok.chats = discussions TikTok laissées de côté : { $value }
journal.cli.importer.tiktok.comment = ton commentaire
journal.cli.importer.tiktok.favorites = importer les liens vers tes favoris : { $value }
journal.cli.importer.tiktok.fields = champs laissés de côté par ton journal : { $value }
journal.cli.importer.tiktok.files = autres fichiers laissés de côté, y compris les photos et vidéos : { $value }
journal.cli.importer.tiktok.json = choisis le fichier JSON de TikTok ou le ZIP qui le contient. si tu as des fichiers texte, redemande tes données à TikTok et choisis JSON.
journal.cli.importer.tiktok.liked = vidéo que tu as aimée
journal.cli.importer.tiktok.likes = importer les liens vers les vidéos que tu as aimées : { $value }
journal.cli.importer.tiktok.newchats = discussions TikTok avec des messages à ajouter : { $value }
journal.cli.importer.tiktok.outside = entrées postérieures à aujourd’hui, laissées de côté : { $value }
journal.cli.importer.tiktok.post = vidéo que tu as publiée
journal.cli.importer.tiktok.reach = jusqu’où remonter pour importer les discussions TikTok
journal.cli.importer.tiktok.saved = favori
journal.cli.importer.tiktok.sections = sections laissées de côté par ton journal : { $value }
journal.cli.importer.tiktok.several = ce ZIP contient plusieurs exports TikTok. choisis un seul fichier JSON à la fois.
journal.cli.importer.tiktok.unreadable = entrées que ton journal n’a pas pu lire : { $value }
journal.cli.importer.tiktok.watch = importer ton historique de visionnage : { $value }
journal.cli.importer.tiktok.watched = vidéo que tu as regardée
journal.cli.importer.tiktok.zone = certaines heures n’ont pas de fuseau horaire. ton journal les traite en UTC ; certaines entrées peuvent donc tomber un autre jour.
journal.cli.importer.whatsapp.dates = comment les dates sont-elles écrites dans cette discussion ?
journal.cli.importer.whatsapp.held = as-tu déjà importé cette discussion dans ton journal ? { $value }
journal.cli.importer.whatsapp.invalid = choisis une discussion exportée de WhatsApp en fichier texte ou un ZIP contenant une seule discussion.
journal.cli.importer.whatsapp.legacy = est-ce la même discussion que tu as importée en texte ? si oui, les messages identiques resteront là où ils sont, sans leur heure d’envoi d’origine.
journal.cli.importer.whatsapp.mixed = certaines dates commencent par le jour, d’autres par le mois. choisis un seul ordre pour toutes. les messages dont la date n’y correspond pas seront laissés de côté.
journal.cli.importer.whatsapp.notices = avis de discussion laissés de côté : { $value }
journal.cli.importer.whatsapp.omitted = messages dont les médias manquent dans l’export : { $value }
journal.cli.importer.whatsapp.partial = seuls les messages de ce fichier peuvent être importés. des messages plus anciens peuvent manquer.
journal.cli.importer.whatsapp.photos = photos incluses dans cette discussion : { $value }
journal.cli.importer.whatsapp.skipped = messages hors des dates choisies ou après aujourd’hui : { $value }
journal.cli.importer.whatsapp.untimed = messages déjà dans ton journal sans leur heure d’envoi d’origine : { $value }
journal.cli.importer.whatsapp.who = quel est ton nom dans cette discussion ?
journal.cli.importer.whatsapp.zone = ce fichier n’a pas de fuseau horaire. ton journal utilisera { $value }.

journal.cli.setup.after.logout.keeps.running = ton journal continue de fonctionner après la fermeture de ta session et démarre avec cet ordinateur. pour cela, la configuration a activé le lingering pour ton compte, donc tes autres services en arrière-plan continuent aussi de fonctionner, y compris l’app solstone. pour désactiver le lingering : { $command }

journal.cli.setup.after.logout.stops = ton journal s’arrête quand tu fermes ta session sur cet ordinateur, et après un redémarrage il reste arrêté jusqu’à ce que tu ouvres une session. pour qu’il continue de fonctionner : { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] { $count } fichier de sortie conservé, car cette exécution ne le recréerait pas
        [many] { $count } de fichiers de sortie conservés, car cette exécution ne les recréerait pas
        *[other] { $count } fichiers de sortie conservés, car cette exécution ne les recréerait pas
    }

journal.cli.backup.step.guide = quand la sauvegarde ne fonctionne pas : { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = suppression si présente

journal.cli.setup.clean.confirm.detail.service.check = recherche puis arrêt d’un service en cours

journal.cli.setup.clean.confirm.detail.service.linux = arrêt et désactivation du service

journal.cli.setup.clean.confirm.detail.service.macos = déchargement du service s’il est chargé et suppression de son fichier plist

journal.cli.setup.clean.confirm.detail.updates.off = désactivation des mises à jour automatiques

journal.cli.setup.clean.confirm.detail.windows.task = arrêt et suppression de la tâche

journal.cli.setup.clean.confirm.header.none = { $command } n’a trouvé aucun élément à supprimer pour cette installation ; tout ce qui suit est déjà absent ou marqué [{ $keep_marker }].

journal.cli.setup.clean.confirm.header.remove = { $command } prévoit de supprimer les éléments marqués [{ $remove_marker }] ci-dessous et de conserver ceux marqués [{ $keep_marker }].

journal.cli.setup.clean.confirm.label.agent.skill = skill d’agent

journal.cli.setup.clean.confirm.label.config = configuration

journal.cli.setup.clean.confirm.label.launcher = lanceur de commande

journal.cli.setup.clean.confirm.label.launcher.older = ancien lanceur de commande

journal.cli.setup.clean.confirm.label.package.receipt = reçu d’installation du paquet

journal.cli.setup.clean.confirm.label.rclone.cache = cache { $tool }

journal.cli.setup.clean.confirm.label.service = service en arrière-plan

journal.cli.setup.clean.confirm.label.setup.backups = sauvegardes des lanceurs de configuration

journal.cli.setup.clean.confirm.label.setup.state = état de configuration du journal

journal.cli.setup.clean.confirm.label.skills.lock = verrou des skills

journal.cli.setup.clean.confirm.label.skills.state = état des skills

journal.cli.setup.clean.confirm.label.update.service = service de mises à jour automatiques

journal.cli.setup.clean.confirm.label.update.timer = minuteur de mises à jour automatiques

journal.cli.setup.clean.confirm.label.windows.app.icon = icône de l’app journal

journal.cli.setup.clean.confirm.label.windows.app.settings = paramètres de l’app journal

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = paramètres temporaires de l’app journal

journal.cli.setup.clean.confirm.label.windows.app.window = données de fenêtre de l’app journal

journal.cli.setup.clean.confirm.label.windows.resume.entry = entrée de reprise à l’ouverture de session

journal.cli.setup.clean.confirm.label.windows.resume.script = script de reprise à l’ouverture de session

journal.cli.setup.clean.confirm.label.windows.task = tâche planifiée

journal.cli.setup.clean.confirm.label.windows.task.xml = définition de la tâche en arrière-plan

journal.cli.setup.clean.confirm.label.windows.update.receipt = reçu de mise à jour

journal.cli.setup.clean.confirm.marker.keep = conserver

journal.cli.setup.clean.confirm.marker.remove = supprimer

journal.cli.setup.clean.confirm.note.none = ton journal lui-même reste intact. si une étape échoue, le nettoyage s’arrête et les étapes suivantes sont ignorées ; si toutes les étapes réussissent, cette installation est marquée comme désinstallée.

journal.cli.setup.clean.confirm.note.remove = ton journal lui-même reste intact. si une étape échoue, le nettoyage s’arrête et les étapes suivantes sont ignorées.

journal.cli.setup.clean.confirm.reason.journal = fait partie de ton journal

journal.cli.setup.clean.confirm.reason.launcher.other = n’est pas le lanceur de cette installation

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = ignoré avec le lanceur de commande

journal.cli.setup.clean.confirm.reason.mismatch = la vérification de l’installation ne correspond pas

journal.cli.setup.clean.confirm.reason.not.file = un fichier était attendu ici

journal.cli.setup.clean.confirm.reason.not.folder = n’est pas un dossier ordinaire

journal.cli.setup.clean.confirm.reason.other.install = une autre installation l’utilise encore

journal.cli.setup.clean.confirm.reason.other.install.unknown = impossible de vérifier les autres installations

journal.cli.setup.clean.confirm.reason.service.step.skipped = étape ignorée avec le service en arrière-plan

journal.cli.setup.clean.confirm.reason.skill.modified = diffère du skill de cette installation

journal.cli.setup.clean.confirm.reason.skill.other = n’est pas le skill de cette installation

journal.cli.setup.clean.confirm.reason.unverified = impossible de vérifier cet élément ; l’étape pourrait échouer

journal.cli.setup.clean.confirm.reason.worktree = ignoré dans un worktree git

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label } : { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label } : { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = tâche d’arrière-plan windows

journal.cli.backup.offload.restore.storage.elsewhere = ton journal a sauvegardé certains enregistrements ({ $dates }) sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.

journal.cli.backup.offload.restore.storage.skipped = certains enregistrements que ton journal avait sauvegardés sur un stockage précédent n’ont pas été restaurés.

journal.cli.backup.offload.restore.storage.unknown = ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements ({ $dates }). conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] ton journal a sauvegardé certains enregistrements datant de { $days } jour sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.
    [many] ton journal a sauvegardé certains enregistrements datant de { $days } de jours différents sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.
   *[other] ton journal a sauvegardé certains enregistrements datant de { $days } jours différents sur un stockage précédent. conserve ce stockage. si tu peux y revenir, tu peux essayer d’y restaurer ces enregistrements.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements datant de { $days } jour. conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.
    [many] ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements datant de { $days } de jours différents. conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.
   *[other] ton journal ne peut pas déterminer quelle sauvegarde contient certains enregistrements datant de { $days } jours différents. conserve tout stockage de sauvegarde précédent jusqu’à ce que tu le saches.
}

journal.cli.setup.narrate.step.warning = solstone journal setup : avertissement pour { $name } : { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] { $count } transcription conservée, car elle ne peut pas encore être transcrite de nouveau. les paramètres de transcription indiquent ce qu’elle attend. relance cette commande quand ce sera prêt
    [many] { $count } de transcriptions conservées, car elles ne peuvent pas encore être transcrites de nouveau. les paramètres de transcription indiquent ce qu’elles attendent. relance cette commande quand ce sera prêt
   *[other] { $count } transcriptions conservées, car elles ne peuvent pas encore être transcrites de nouveau. les paramètres de transcription indiquent ce qu’elles attendent. relance cette commande quand ce sera prêt
}

journal.cli.backup.destination.concurrent = la sauvegarde a été activée pendant la vérification ; cette destination n’a donc pas été enregistrée. { $error }

journal.cli.backup.destination.saved.unchecked = ta destination de sauvegarde a été enregistrée, mais ton journal n’a pas pu la vérifier. { $error }

journal.cli.importer.body.apple.space.estimate = cette importation peut avoir besoin d’environ { $need } d’espace disponible. le disque en a { $free }. l’importation va tout de même se lancer.

journal.cli.signin.store.locked = le trousseau de clés de l’ordinateur qui fait tourner ton journal est verrouillé. déverrouille-le et réessaie.

journal.cli.signin.store.unavailable = pour l’instant, ton journal ne peut pas ouvrir le magasin de clés sur l’ordinateur qui le fait tourner. réessaie dans un instant.

journal.cli.think.plan.muted = ignorer { $name } pour les facettes en pause : { $facets }

journal.cli.think.plan.no.active = ignorer { $name }, car aucune facette n’est active

journal.cli.transcribe.parakeet.not.installed = les fichiers vocaux de Parakeet ne sont pas sur cet ordinateur. télécharge-les avec { $command }, puis relance cette commande.

journal.cli.setup.clean.confirm.label.recognition.files = fichiers de reconnaissance vocale et de reconnaissance de texte

journal.cli.setup.clean.reason.journal.running = ton journal est encore en cours d’exécution. quitte l’app journal, ou arrête ton journal si tu l’as lancé dans un terminal, puis exécute de nouveau cette commande
