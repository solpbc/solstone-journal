journal.setup.cancel.admission = admission de l’installateur indisponible

journal.setup.cancel.attempt = tentative d’installation indisponible

journal.setup.cancel.busy = l’installateur détient encore le verrou

journal.setup.cancel.changed = la tentative d’installation a changé

journal.setup.cancel.failed = échec de l’annulation

journal.setup.cancel.identity = l’identité de l’installateur est indisponible

journal.setup.cancel.owner = propriétaire de l’installateur indisponible

journal.setup.cleanup.legacy.log = échec du nettoyage des anciens alias de logs : { $error }

journal.setup.cleanup.retired.support = échec du nettoyage de l’ancien état du portail d’assistance : { $error }

journal.setup.doctor.blocked = échec du contrôle bloquant de doctor

journal.setup.doctor.failed.status = doctor s’est terminé avec l’état { $status }

journal.setup.doctor.incomplete = le flux JSONL de doctor s’est terminé sans { $event }

journal.setup.doctor.silent = doctor n’a signalé aucune progression depuis { $seconds } s

journal.setup.doctor.timeout = délai de doctor dépassé après { $seconds } s

journal.setup.doctor.unreadable = échec de la lecture du JSON de doctor

journal.setup.downloads.cancel = annuler

journal.setup.downloads.cancelled = annulation effectuée

journal.setup.downloads.complete = prêt

journal.setup.downloads.error = échec du téléchargement. réessaie.

journal.setup.downloads.idle = pas démarré

journal.setup.downloads.progress = téléchargement en cours…

journal.setup.downloads.retry = réessayer

journal.setup.downloads.speech = reconnaissance vocale

journal.setup.downloads.thinking = réflexion locale

journal.setup.drive.unsupported = ton journal ne peut pas fonctionner sur ce disque, car il ne permet pas d’enregistrer les fichiers comme ton journal en a besoin. utilise un disque formaté pour mac.

journal.setup.fits.app = fonctionne sur chaque appareil que tu choisis et reçoit ce que tu partages avec elle. tout va dans ton journal.

journal.setup.fits.app.term = l’app { $platform_name }

journal.setup.fits.journal.computer = reste sur l’ordinateur de ton journal et garde tout ce qui y entre.

journal.setup.fits.journal.phone = reste sur ce téléphone et garde tout ce qui y entre.

journal.setup.fits.thinking = aide ton journal à comprendre ce qu’il garde. choisis où elle a lieu ci-dessous, ou plus tard.

journal.setup.fits.thinking.term = réflexion

journal.setup.fits.title = comment tout s’assemble

journal.setup.folder.change = changer de dossier

journal.setup.folder.continue = continuer

journal.setup.folder.help = là où ton journal est conservé sur son ordinateur.

journal.setup.folder.title = dossier du journal

journal.setup.footer.computer = ton journal est conservé sur son ordinateur. la réflexion suit l’option que tu choisis.

journal.setup.footer.phone = ton journal est conservé sur ce téléphone. la réflexion suit l’option que tu choisis.

journal.setup.heading = ton journal

journal.setup.help.text = ça bloque ou tu as une question ?

journal.setup.identity.ca.invalid = autorité de certification locale non valide : { $detail }

journal.setup.identity.ca.randomness.unavailable = CSPRNG système indisponible

journal.setup.identity.foreign = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }une autre installation de { $platform } a configuré les outils de ligne de commande ou les composants d’arrière-plan de cet ordinateur. rien n’a changé.

journal.setup.identity.invalid = état de connexion locale non valide : { $detail }

journal.setup.identity.io.error = { $path } : { $error }

journal.setup.identity.locations = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }les emplacements de récupération de l’installation sont indisponibles : { $location_error }

journal.setup.identity.lock.timeout = impossible d’obtenir le verrou pour { $path } en { $seconds } s

journal.setup.identity.mark.asset.invalid = ressource de la marque du journal non valide : { $detail }

journal.setup.identity.mark.jid.invalid = identifiant du journal non valide : { $detail }

journal.setup.identity.no.candidate = aucune identité de connexion candidate en attente

journal.setup.identity.program.folder = La réinstallation ou la désinstallation supprime ce dossier du programme. Choisis un emplacement pour ton journal en dehors de ce dossier. Si ton journal s’y trouve déjà, quitte l’app journal. Si la configuration est terminée, exécute `solstone journal service stop`, puis `solstone journal service uninstall` et attends la fin de l’opération. Déplace le dossier du journal en entier hors du dossier du programme avant de réinstaller ou de désinstaller, puis sélectionne son nouvel emplacement avec `solstone journal setup --accept-existing-journal --journal "D:\journal"`, en remplaçant D:\journal par son nouvel emplacement.

journal.setup.identity.recover = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }arrête le service, retire les fichiers de configuration de cette installation et relance `{ $setup }` :{ $stop_service }{ $steps }{ $paragraph }ton journal reste intact. aucun de ces fichiers ne contient tes souvenirs.

journal.setup.identity.spki.invalid = SPKI du journal non valide : { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = état de connexion locale non valide : le lot de certificats CA n’est pas un répertoire

journal.setup.identity.state.candidate.ca.is.not.a.directory = état de connexion locale non valide : l’autorité de certification candidate n’est pas un répertoire

journal.setup.identity.state.candidate.cert.pem = état de connexion locale non valide : { $candidate_cert } : { $error }

journal.setup.identity.state.candidate.directory = état de connexion locale non valide : répertoire candidat : { $error }

journal.setup.identity.state.candidate.private.pem = état de connexion locale non valide : { $candidate_key } : { $error }

journal.setup.identity.state.cert.pem = état de connexion locale non valide : { $cert_file } : { $error }

journal.setup.identity.state.identity.directory = état de connexion locale non valide : répertoire d’identité : { $error }

journal.setup.identity.state.private.pem = état de connexion locale non valide : { $key_file } : { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = état de connexion locale non valide : le champ { $identity_key } ne correspond pas à la clé publique de l’autorité de certification

journal.setup.identity.state.state.json = état de connexion locale non valide : { $state_file } : { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = état de connexion locale non valide : { $identity_key } manque dans { $state_file }

journal.setup.identity.state.state.json.locked.at.is.missing = état de connexion locale non valide : { $locked_key } manque dans { $state_file }

journal.setup.identity.state.state.json.must.be.an.object = état de connexion locale non valide : { $state_file } doit être un objet

journal.setup.identity.uncertain = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }la configuration n’a pas pu identifier l’installation à laquelle appartiennent les outils de ligne de commande ou les composants d’arrière-plan. laisse-les en place et indique ces détails dans une demande d’assistance.

journal.setup.identity.windows = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }pour rétablir la configuration, exécute d’abord `{ $uninstall }`. en cas d’échec, arrête-toi ici et indique ces détails dans une demande d’assistance. si la commande réussit, exécute ces commandes dans { $shell }, puis relance `{ $setup }` :{ $commands }{ $paragraph }ton journal reste intact. aucun de ces éléments ne contient tes souvenirs.

journal.setup.installer.cleanup.failed = échec du nettoyage de l’admission de l’installateur : { $error }

journal.setup.installer.control.timed.out = délai de commande de l’installateur dépassé

journal.setup.installer.control.unavailable = commande de l’installateur indisponible

journal.setup.installer.directory.unavailable = répertoire de l’installateur indisponible

journal.setup.installer.exited = l’installateur s’est arrêté avant l’admission ({ $code })

journal.setup.installer.identity.unavailable = l’identité de l’installateur est indisponible

journal.setup.installer.job.authority = autorité Job de l’installateur indisponible

journal.setup.installer.job.cleanup = échec du nettoyage du Job de l’installateur : { $error }

journal.setup.installer.lease.busy = verrou de l’installateur occupé

journal.setup.installer.process.identity.invalid = identité du processus d’installation non valide

journal.setup.installer.process.identity.unavailable = identité du processus d’installation indisponible

journal.setup.installer.process.observation.unavailable = observation du processus d’installation indisponible

journal.setup.installer.registry.unavailable = registre de l’installateur indisponible

journal.setup.installer.still.running = l’installateur est toujours en cours d’exécution

journal.setup.installer.stopped = l’installateur a été arrêté

journal.setup.installer.timed.out = délai d’admission de l’installateur dépassé

journal.setup.installer.tree.not.reaped = arborescence de processus encore active : { $reason } ; survivors={ $survivors }

journal.setup.journal.aborted = configuration interrompue à ta demande

journal.setup.journal.existing = { $setup } : impossible de continuer en mode non interactif. { $path } contient déjà les données d’un journal.{ $line }La configuration ne prend pas automatiquement en charge un journal existant.{ $paragraph }Réessaie avec l’une de ces commandes :{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Pour revenir au mode interactif :{ $indent }{ $verb }{ $paragraph }Exécute { $explain } pour voir toutes les étapes.

journal.setup.journal.existing.installer = { $setup } : impossible de continuer en mode non interactif. { $path } contient déjà les données d’un journal.{ $line }La configuration ne prend pas automatiquement en charge un journal existant.{ $paragraph }Réessaie avec l’une de ces commandes :{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Pour revenir au mode interactif :{ $indent }{ $verb }{ $paragraph }Ensuite, relance la même commande { $installer } pour terminer l’installation.{ $paragraph }Exécute { $explain } pour voir toutes les étapes.

journal.setup.journal.path.file = un répertoire était attendu à l’emplacement { $path } ; il s’agit d’un fichier ordinaire. Relance avec { $option }.

journal.setup.login.help = démarrer automatiquement à l’ouverture de ta session sur l’ordinateur de ton journal.

journal.setup.login.label = démarrer ton journal à l’ouverture de ta session

journal.setup.mark.error = impossible de charger la marque de ton journal. réessaie.

journal.setup.mark.help = la marque unique de ton journal. les appareils que tu associes l’affichent aussi pour que tu puisses la vérifier.

journal.setup.mark.permanence = continuer fixe définitivement la marque de ton journal.

journal.setup.mark.title = la marque de ton journal

journal.setup.mark.try.another = en essayer une autre

journal.setup.refusal.action.is.required = une action est requise

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } est requis

journal.setup.refusal.bad.request = Requête incorrecte

journal.setup.refusal.choice.is.required = un choix est requis

journal.setup.refusal.choose.local.thinking.before.starting.its.download = choisis la réflexion locale avant de lancer son téléchargement

journal.setup.refusal.choose.thinking.before.finishing.setup = choisis un mode de réflexion avant de terminer

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = retire d’abord ton propre point de terminaison pour utiliser le modèle local fourni.

journal.setup.refusal.conflict = Conflit

journal.setup.refusal.forbidden = Accès interdit

journal.setup.refusal.identity.proposal.conflict = conflit de proposition d’identité

journal.setup.refusal.internal.server.error = Erreur interne du serveur

journal.setup.refusal.invalid.timezone = fuseau horaire non valide

journal.setup.refusal.journal.id.already.locked = identifiant du journal déjà verrouillé

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = l’identifiant du journal doit être verrouillé avant de terminer la configuration

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = valeurs possibles pour le mode : { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = la réflexion locale est indisponible sur l’ordinateur de ton journal

journal.setup.refusal.malformed.json.request = requête JSON mal formée

journal.setup.refusal.malformed.lock.request = requête de verrouillage mal formée

journal.setup.refusal.not.found = introuvable

journal.setup.refusal.owner.identity.failed = impossible d’enregistrer ton profil de propriétaire du journal

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } est requis

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days doit être un entier positif

journal.setup.refusal.retry.continues.the.same.backup.restore = réessayer reprend la restauration de la même sauvegarde.

journal.setup.refusal.service.unavailable = Service indisponible

journal.setup.refusal.settings.lock.unavailable = verrou des paramètres indisponible

journal.setup.refusal.settings.read.failed = échec de la lecture des paramètres

journal.setup.refusal.settings.write.failed = échec de l’écriture des paramètres

journal.setup.refusal.setup.routes.require.a.localhost.connection = les routes de configuration exigent une connexion à localhost

journal.setup.refusal.setup.target.use.was.refused = utilisation de la cible de configuration refusée

journal.setup.refusal.speech.recognition.needs.repair = la reconnaissance vocale doit être réparée

journal.setup.refusal.the.restore.didn.t.complete = la restauration ne s’est pas terminée

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = choisis un mode de réflexion pour terminer la configuration

journal.setup.refusal.thinking.download.could.not.start = impossible de lancer le téléchargement du modèle

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = ce journal est encore en cours de restauration. tu ne peux pas encore terminer sa configuration.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = ce journal est encore en cours de restauration. il n’est pas prêt à l’emploi.

journal.setup.refusal.this.journal.isn.t.ready.to.use = ce journal n’est pas prêt à l’emploi.

journal.setup.refusal.unknown.action = action inconnue

journal.setup.refusal.unknown.thinking.choice = mode de réflexion inconnu

journal.setup.refusal.whole.journal.restore.is.pending = la restauration de tout le journal est en attente

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = impossible de configurer l’identité de ton journal.

journal.setup.refusal.your.journal.settings.could.not.be.read = impossible de lire les paramètres de ton journal

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = ton choix de réflexion a changé ; vérifie-le avant de réessayer

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = tes paramètres de réflexion ont changé ; ouvre la page de réflexion pour choisir un mode

journal.setup.service.failed = échec du démarrage du service (code { $status })

journal.setup.speech.cannot.start = impossible de lancer l’installation de la reconnaissance vocale

journal.setup.speech.check.progress = vérifie dans un instant où en est la reconnaissance vocale.

journal.setup.speech.retry.unavailable = impossible de relancer l’installation de la reconnaissance vocale.

journal.setup.speech.starting = démarrage de l’installation de la reconnaissance vocale

journal.setup.speech.unavailable = impossible de réessayer

journal.setup.step.exit = l’étape { $step } s’est terminée avec le code { $status }

journal.setup.step.failed = échec de l’étape

journal.setup.step.timeout = délai de l’étape { $step } dépassé après { $seconds } s

journal.setup.step.warning = avertissement à cette étape

journal.setup.thinking.change = modifier

journal.setup.thinking.check.unknown = impossible de vérifier la configuration locale.

journal.setup.thinking.choose.later = choisis un mode de réflexion quand tu le souhaites. ton journal garde tout d’ici là.

journal.setup.thinking.default.line = sur l’ordinateur de ton journal · { $size }

journal.setup.thinking.later = décider plus tard

journal.setup.thinking.size.unknown = taille du téléchargement indisponible

journal.setup.welcome.body = l’app { $platform_name } reçoit ce que tu partages avec elle, et tout va dans ton journal.

journal.setup.welcome.title = bienvenue dans { $platform_name }.

journal.setup.wrapper.legacy = le service démarre toujours via { $path }

journal.setup.wrapper.legacy.retry = la configuration retire ce script d’encapsulation après le démarrage du service via { $path }.

journal.setup.wrapper.provision = impossible de mettre en place le script d’encapsulation { $command } à l’emplacement { $path } ({ $kind } : { $error })

journal.setup.wrapper.provision.remedy = corrige les autorisations de ~/.local/bin et relance `solstone journal setup`, ou lance solstone directement depuis l’environnement d’exécution

journal.setup.wrapper.retire.failed = impossible de retirer les outils de ligne de commande de l’ancienne version : { $error }

journal.setup.wrapper.retry = la configuration réessaiera à sa prochaine exécution.

journal.window.body.accessible.name.body.views = vues du corps

journal.window.body.accessible.name.close = fermer

journal.window.body.accessible.name.days.your.journal.holds.body.data = jours où ton journal contient des données du corps

journal.window.body.accessible.name.empty.day = journée sans données

journal.window.body.button.label.delete = supprimer

journal.window.body.count.day = { $quantity ->
    [one] { $count } jour
    [many] { $count } de jours
    *[other] { $count } jours
    }

journal.window.body.count.entry = { $quantity ->
    [one] { $count } entrée
    [many] { $count } d’entrées
    *[other] { $count } entrées
    }

journal.window.body.count.interval = { $quantity ->
    [one] { $count } intervalle
    [many] { $count } d’intervalles
   *[other] { $count } intervalles
}

journal.window.body.count.reading = { $quantity ->
    [one] { $count } mesure
    [many] { $count } de mesures
   *[other] { $count } mesures
}

journal.window.body.date.clock.afternoon = { $hour }:{ $minute } de l’après-midi

journal.window.body.date.clock.morning = { $hour }:{ $minute } du matin

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = {$day}{ $slot1 }{$month}{ $slot2 }{$year}

journal.window.body.date.month.year = {$month}{ $slot1 }{$year}

journal.window.body.date.short = {$day}{ $slot1 }{$month}

journal.window.body.date.time.before = {$date}{ $slot1 }à {$time}

journal.window.body.date.with.clock = {$day}{ $slot1 }{$month}{ $slot2 }{$year}{ $slot3 }à {$time}

journal.window.body.day.invalid = impossible d’utiliser ce jour.

journal.window.body.day.invalid.detail = Jour non valide

journal.window.body.day.nearby.with.data = jours proches avec des données : { $nearby_days }

journal.window.body.document.dated = à cette date : { $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
    [one] document du jour de la source { $source } à cette date : { $leading } et { $last }
    [many] documents du jour de la source { $source } à cette date : { $leading } et { $last }
   *[other] documents du jour de la source { $source } à cette date : { $leading } et { $last }
}

journal.window.body.document.dated.one = { $quantity ->
    [one] document du jour de la source { $source } à cette date : { $last }
    [many] documents du jour de la source { $source } à cette date : { $last }
   *[other] documents du jour de la source { $source } à cette date : { $last }
}

journal.window.body.document.experience.continuing.generic = suite de l’expérience : { $name }, de { $start } à { $end }

journal.window.body.document.experience.continuing.generic.recorder = suite de l’expérience : { $name }, de { $start } à { $end } ({ $recorder })

journal.window.body.document.experience.continuing.named = suite ({ $kind }) : { $name }, de { $start } à { $end }

journal.window.body.document.experience.continuing.named.recorder = suite ({ $kind }) : { $name }, de { $start } à { $end } ({ $recorder })

journal.window.body.document.experience.generic = expérience : { $name }, de { $start } à { $end }

journal.window.body.document.experience.generic.recorder = expérience : { $name }, de { $start } à { $end } ({ $recorder })

journal.window.body.document.experience.generic.recorder.words = expérience : { $name }, de { $start } à { $end } ({ $recorder }) : { $words }

journal.window.body.document.experience.generic.words = expérience : { $name }, de { $start } à { $end } : { $words }

journal.window.body.document.experience.named = { $kind } : { $name }, de { $start } à { $end }

journal.window.body.document.experience.named.recorder = { $kind } : { $name }, de { $start } à { $end } ({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind } : { $name }, de { $start } à { $end } ({ $recorder }) : { $words }

journal.window.body.document.experience.named.words = { $kind } : { $name }, de { $start } à { $end } : { $words }

journal.window.body.document.heading = corps le { $weekday } { $day } { $month } { $year }

journal.window.body.document.heading.raw = corps le { $day }

journal.window.body.document.tally.count.plain.at = { $quantity ->
    [one] { $name } : { $count } intervalle à { $start }
    [many] { $name } : { $count } d’intervalles à { $start }
   *[other] { $name } : { $count } intervalles à { $start }
}

journal.window.body.document.tally.count.plain.count = { $quantity ->
    [one] { $name } : { $count } intervalle
    [many] { $name } : { $count } d’intervalles
   *[other] { $name } : { $count } intervalles
}

journal.window.body.document.tally.count.plain.range = { $quantity ->
    [one] { $name } : { $count } intervalle de { $start } à { $end }
    [many] { $name } : { $count } d’intervalles de { $start } à { $end }
   *[other] { $name } : { $count } intervalles de { $start } à { $end }
}

journal.window.body.document.tally.count.recorder.at = { $quantity ->
    [one] { $name } : { $count } intervalle à { $start } ({ $recorder })
    [many] { $name } : { $count } d’intervalles à { $start } ({ $recorder })
   *[other] { $name } : { $count } intervalles à { $start } ({ $recorder })
}

journal.window.body.document.tally.count.recorder.count = { $quantity ->
    [one] { $name } : { $count } intervalle ({ $recorder })
    [many] { $name } : { $count } d’intervalles ({ $recorder })
   *[other] { $name } : { $count } intervalles ({ $recorder })
}

journal.window.body.document.tally.count.recorder.range = { $quantity ->
    [one] { $name } : { $count } intervalle de { $start } à { $end } ({ $recorder })
    [many] { $name } : { $count } d’intervalles de { $start } à { $end } ({ $recorder })
   *[other] { $name } : { $count } intervalles de { $start } à { $end } ({ $recorder })
}

journal.window.body.document.tally.count.value.plain.at = { $quantity ->
    [one] { $name } : { $value }, { $count } intervalle à { $start }
    [many] { $name } : { $value }, { $count } d’intervalles à { $start }
   *[other] { $name } : { $value }, { $count } intervalles à { $start }
}

journal.window.body.document.tally.count.value.plain.count = { $quantity ->
    [one] { $name } : { $value }, { $count } intervalle
    [many] { $name } : { $value }, { $count } d’intervalles
   *[other] { $name } : { $value }, { $count } intervalles
}

journal.window.body.document.tally.count.value.plain.range = { $quantity ->
    [one] { $name } : { $value }, { $count } intervalle de { $start } à { $end }
    [many] { $name } : { $value }, { $count } d’intervalles de { $start } à { $end }
   *[other] { $name } : { $value }, { $count } intervalles de { $start } à { $end }
}

journal.window.body.document.tally.count.value.recorder.at = { $quantity ->
    [one] { $name } : { $value }, { $count } intervalle à { $start } ({ $recorder })
    [many] { $name } : { $value }, { $count } d’intervalles à { $start } ({ $recorder })
   *[other] { $name } : { $value }, { $count } intervalles à { $start } ({ $recorder })
}

journal.window.body.document.tally.count.value.recorder.count = { $quantity ->
    [one] { $name } : { $value }, { $count } intervalle ({ $recorder })
    [many] { $name } : { $value }, { $count } d’intervalles ({ $recorder })
   *[other] { $name } : { $value }, { $count } intervalles ({ $recorder })
}

journal.window.body.document.tally.count.value.recorder.range = { $quantity ->
    [one] { $name } : { $value }, { $count } intervalle de { $start } à { $end } ({ $recorder })
    [many] { $name } : { $value }, { $count } d’intervalles de { $start } à { $end } ({ $recorder })
   *[other] { $name } : { $value }, { $count } intervalles de { $start } à { $end } ({ $recorder })
}

journal.window.body.document.tally.logged.owner.at = { $quantity ->
    [one] { $name } : { $count } entrée à { $start } (saisie par le propriétaire)
    [many] { $name } : { $count } d’entrées à { $start } (saisies par le propriétaire)
   *[other] { $name } : { $count } entrées à { $start } (saisies par le propriétaire)
}

journal.window.body.document.tally.logged.owner.count = { $quantity ->
    [one] { $name } : { $count } entrée (saisie par le propriétaire)
    [many] { $name } : { $count } d’entrées (saisies par le propriétaire)
   *[other] { $name } : { $count } entrées (saisies par le propriétaire)
}

journal.window.body.document.tally.logged.owner.range = { $quantity ->
    [one] { $name } : { $count } entrée de { $start } à { $end } (saisie par le propriétaire)
    [many] { $name } : { $count } d’entrées de { $start } à { $end } (saisies par le propriétaire)
   *[other] { $name } : { $count } entrées de { $start } à { $end } (saisies par le propriétaire)
}

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
    [one] { $name } : { $count } entrée à { $start } (saisie par le propriétaire dans { $recorder })
    [many] { $name } : { $count } d’entrées à { $start } (saisies par le propriétaire dans { $recorder })
   *[other] { $name } : { $count } entrées à { $start } (saisies par le propriétaire dans { $recorder })
}

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
    [one] { $name } : { $count } entrée (saisie par le propriétaire dans { $recorder })
    [many] { $name } : { $count } d’entrées (saisies par le propriétaire dans { $recorder })
   *[other] { $name } : { $count } entrées (saisies par le propriétaire dans { $recorder })
}

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
    [one] { $name } : { $count } entrée de { $start } à { $end } (saisie par le propriétaire dans { $recorder })
    [many] { $name } : { $count } d’entrées de { $start } à { $end } (saisies par le propriétaire dans { $recorder })
   *[other] { $name } : { $count } entrées de { $start } à { $end } (saisies par le propriétaire dans { $recorder })
}

journal.window.body.document.tally.logged.plain.at = { $quantity ->
    [one] { $name } : { $count } entrée à { $start }
    [many] { $name } : { $count } d’entrées à { $start }
   *[other] { $name } : { $count } entrées à { $start }
}

journal.window.body.document.tally.logged.plain.count = { $quantity ->
    [one] { $name } : { $count } entrée
    [many] { $name } : { $count } d’entrées
   *[other] { $name } : { $count } entrées
}

journal.window.body.document.tally.logged.plain.range = { $quantity ->
    [one] { $name } : { $count } entrée de { $start } à { $end }
    [many] { $name } : { $count } d’entrées de { $start } à { $end }
   *[other] { $name } : { $count } entrées de { $start } à { $end }
}

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
    [one] { $name } : { $count } entrée à { $start } (source : { $recorder })
    [many] { $name } : { $count } d’entrées à { $start } (source : { $recorder })
   *[other] { $name } : { $count } entrées à { $start } (source : { $recorder })
}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
    [one] { $name } : { $count } entrée (source : { $recorder })
    [many] { $name } : { $count } d’entrées (source : { $recorder })
   *[other] { $name } : { $count } entrées (source : { $recorder })
}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
    [one] { $name } : { $count } entrée de { $start } à { $end } (source : { $recorder })
    [many] { $name } : { $count } d’entrées de { $start } à { $end } (source : { $recorder })
   *[other] { $name } : { $count } entrées de { $start } à { $end } (source : { $recorder })
}

journal.window.body.document.tally.reading.plain.at = { $quantity ->
    [one] { $name } : { $count } mesure à { $start }
    [many] { $name } : { $count } de mesures à { $start }
   *[other] { $name } : { $count } mesures à { $start }
}

journal.window.body.document.tally.reading.plain.count = { $quantity ->
    [one] { $name } : { $count } mesure
    [many] { $name } : { $count } de mesures
   *[other] { $name } : { $count } mesures
}

journal.window.body.document.tally.reading.plain.range = { $quantity ->
    [one] { $name } : { $count } mesure de { $start } à { $end }
    [many] { $name } : { $count } de mesures de { $start } à { $end }
   *[other] { $name } : { $count } mesures de { $start } à { $end }
}

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
    [one] { $name } : { $count } mesure à { $start } ({ $recorder })
    [many] { $name } : { $count } de mesures à { $start } ({ $recorder })
   *[other] { $name } : { $count } mesures à { $start } ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
    [one] { $name } : { $count } mesure ({ $recorder })
    [many] { $name } : { $count } de mesures ({ $recorder })
   *[other] { $name } : { $count } mesures ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
    [one] { $name } : { $count } mesure de { $start } à { $end } ({ $recorder })
    [many] { $name } : { $count } de mesures de { $start } à { $end } ({ $recorder })
   *[other] { $name } : { $count } mesures de { $start } à { $end } ({ $recorder })
}

journal.window.body.document.tally.reading.value.plain.at = { $quantity ->
    [one] { $name } : { $value }, { $count } mesure à { $start }
    [many] { $name } : { $value }, { $count } de mesures à { $start }
   *[other] { $name } : { $value }, { $count } mesures à { $start }
}

journal.window.body.document.tally.reading.value.plain.count = { $quantity ->
    [one] { $name } : { $value }, { $count } mesure
    [many] { $name } : { $value }, { $count } de mesures
   *[other] { $name } : { $value }, { $count } mesures
}

journal.window.body.document.tally.reading.value.plain.range = { $quantity ->
    [one] { $name } : { $value }, { $count } mesure de { $start } à { $end }
    [many] { $name } : { $value }, { $count } de mesures de { $start } à { $end }
   *[other] { $name } : { $value }, { $count } mesures de { $start } à { $end }
}

journal.window.body.document.tally.reading.value.recorder.at = { $quantity ->
    [one] { $name } : { $value }, { $count } mesure à { $start } ({ $recorder })
    [many] { $name } : { $value }, { $count } de mesures à { $start } ({ $recorder })
   *[other] { $name } : { $value }, { $count } mesures à { $start } ({ $recorder })
}

journal.window.body.document.tally.reading.value.recorder.count = { $quantity ->
    [one] { $name } : { $value }, { $count } mesure ({ $recorder })
    [many] { $name } : { $value }, { $count } de mesures ({ $recorder })
   *[other] { $name } : { $value }, { $count } mesures ({ $recorder })
}

journal.window.body.document.tally.reading.value.recorder.range = { $quantity ->
    [one] { $name } : { $value }, { $count } mesure de { $start } à { $end } ({ $recorder })
    [many] { $name } : { $value }, { $count } de mesures de { $start } à { $end } ({ $recorder })
   *[other] { $name } : { $value }, { $count } mesures de { $start } à { $end } ({ $recorder })
}

journal.window.body.document.tally.stage.plain.at = { $quantity ->
    [one] phase de sommeil { $name } : { $count } intervalle à { $start }
    [many] phase de sommeil { $name } : { $count } d’intervalles à { $start }
   *[other] phase de sommeil { $name } : { $count } intervalles à { $start }
}

journal.window.body.document.tally.stage.plain.count = { $quantity ->
    [one] phase de sommeil { $name } : { $count } intervalle
    [many] phase de sommeil { $name } : { $count } d’intervalles
   *[other] phase de sommeil { $name } : { $count } intervalles
}

journal.window.body.document.tally.stage.plain.range = { $quantity ->
    [one] phase de sommeil { $name } : { $count } intervalle de { $start } à { $end }
    [many] phase de sommeil { $name } : { $count } d’intervalles de { $start } à { $end }
   *[other] phase de sommeil { $name } : { $count } intervalles de { $start } à { $end }
}

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
    [one] phase de sommeil { $name } : { $count } intervalle à { $start } ({ $recorder })
    [many] phase de sommeil { $name } : { $count } d’intervalles à { $start } ({ $recorder })
   *[other] phase de sommeil { $name } : { $count } intervalles à { $start } ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
    [one] phase de sommeil { $name } : { $count } intervalle ({ $recorder })
    [many] phase de sommeil { $name } : { $count } d’intervalles ({ $recorder })
   *[other] phase de sommeil { $name } : { $count } intervalles ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
    [one] phase de sommeil { $name } : { $count } intervalle de { $start } à { $end } ({ $recorder })
    [many] phase de sommeil { $name } : { $count } d’intervalles de { $start } à { $end } ({ $recorder })
   *[other] phase de sommeil { $name } : { $count } intervalles de { $start } à { $end } ({ $recorder })
}

journal.window.body.document.tally.stage.value.plain.at = { $quantity ->
    [one] phase de sommeil { $name } : { $value }, { $count } intervalle à { $start }
    [many] phase de sommeil { $name } : { $value }, { $count } d’intervalles à { $start }
   *[other] phase de sommeil { $name } : { $value }, { $count } intervalles à { $start }
}

journal.window.body.document.tally.stage.value.plain.count = { $quantity ->
    [one] phase de sommeil { $name } : { $value }, { $count } intervalle
    [many] phase de sommeil { $name } : { $value }, { $count } d’intervalles
   *[other] phase de sommeil { $name } : { $value }, { $count } intervalles
}

journal.window.body.document.tally.stage.value.plain.range = { $quantity ->
    [one] phase de sommeil { $name } : { $value }, { $count } intervalle de { $start } à { $end }
    [many] phase de sommeil { $name } : { $value }, { $count } d’intervalles de { $start } à { $end }
   *[other] phase de sommeil { $name } : { $value }, { $count } intervalles de { $start } à { $end }
}

journal.window.body.document.tally.stage.value.recorder.at = { $quantity ->
    [one] phase de sommeil { $name } : { $value }, { $count } intervalle à { $start } ({ $recorder })
    [many] phase de sommeil { $name } : { $value }, { $count } d’intervalles à { $start } ({ $recorder })
   *[other] phase de sommeil { $name } : { $value }, { $count } intervalles à { $start } ({ $recorder })
}

journal.window.body.document.tally.stage.value.recorder.count = { $quantity ->
    [one] phase de sommeil { $name } : { $value }, { $count } intervalle ({ $recorder })
    [many] phase de sommeil { $name } : { $value }, { $count } d’intervalles ({ $recorder })
   *[other] phase de sommeil { $name } : { $value }, { $count } intervalles ({ $recorder })
}

journal.window.body.document.tally.stage.value.recorder.range = { $quantity ->
    [one] phase de sommeil { $name } : { $value }, { $count } intervalle de { $start } à { $end } ({ $recorder })
    [many] phase de sommeil { $name } : { $value }, { $count } d’intervalles de { $start } à { $end } ({ $recorder })
   *[other] phase de sommeil { $name } : { $value }, { $count } intervalles de { $start } à { $end } ({ $recorder })
}

journal.window.body.document.words.owner = selon les mots du propriétaire : { $words }

journal.window.body.document.words.source = selon les mots de la source : { $words }

journal.window.body.empty.workouts.import = rien pour l’instant. importe tes séances d’entraînement depuis un téléchargement Strava sur la { $import_link_start }page d’importation{ $import_link_end }.

journal.window.body.empty.workouts.import.resources = si ton journal fonctionne sur un ordinateur, tu peux aussi importer un export d’Apple Health sur la page d’importation, ou des données Oura depuis la ligne de commande de cet ordinateur. { $docs_link_start }en savoir plus sur l’importation de données du corps{ $docs_link_end }.

journal.window.body.error.day.detail = Jour non valide

journal.window.body.error.day.invalid = impossible d’utiliser ce jour.

journal.window.body.error.hidden.body = Le corps de la requête doit être un objet JSON

journal.window.body.error.hidden.days.empty = days doit indiquer au moins un jour

journal.window.body.error.hidden.days.list = days doit être une liste de jours

journal.window.body.error.hidden.hidden = hidden doit valoir true ou false

journal.window.body.error.hidden.unreadable = ton journal ne peut pas lire la liste des jours que tu as masqués.

journal.window.body.error.hidden.unreadable.detail = impossible de lire la liste des jours masqués dans Corps

journal.window.body.error.hidden.unsaved = impossible d’enregistrer cette modification.

journal.window.body.error.invalid.request = impossible d’utiliser l’une de ces valeurs.

journal.window.body.error.limit.integer = limit doit être un entier

journal.window.body.error.limit.minimum = limit doit être supérieur ou égal à 1

journal.window.body.error.month.invalid = Mois non valide

journal.window.body.error.unreadable = l’app corps n’a pas pu lire ton journal.

journal.window.body.error.window.bounds = La période exige des horodatages ISO from et to valides.

journal.window.body.error.window.order = La fin de la période doit être postérieure à son début.

journal.window.body.error.window.span = { $quantity ->
    [one] La période ne peut pas dépasser { $maximum_days } jour.
    [many] La période ne peut pas dépasser { $maximum_days } de jours.
   *[other] La période ne peut pas dépasser { $maximum_days } jours.
}

journal.window.body.experience.continuing.generic = suite de l’expérience

journal.window.body.experience.continuing.named = suite ({ $experience_kind })

journal.window.body.experience.fallback = expérience

journal.window.body.grid.empty = {$date}{ $slot1 }· rien ici

journal.window.body.grid.held = {$date}{ $slot1 }· conservé dans une importation antérieure

journal.window.body.grid.held.month = {$date}{ $slot1 }· mois conservé dans une importation antérieure

journal.window.body.grid.hidden = {$date}{ $slot1 }· tu as masqué ce jour

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 } et { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } et { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } et { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } et { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = les jours hachurés sont ceux que tu as masqués.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = impossible de masquer ce jour. rien n’a changé.

journal.window.body.hide.copy.hide.hide.this.day = masquer ce jour

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = tu as masqué les données du corps de ce jour

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = elles restent dans ton journal et restent masquées si tu les importes ou les synchronises de nouveau.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = la recherche et la page des activités les omettent, et les agents connectés n’y ont pas accès. une nuit qui commence ce jour-là est aussi masquée, même après minuit.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = afficher de nouveau ce jour

journal.window.body.hide.copy.no.answer.hide.it.may.already.be.hidden.reload = ce jour est peut-être déjà masqué. recharge pour vérifier.

journal.window.body.hide.copy.no.answer.unhide.it.may.already.be.unhidden.reload = ce jour est peut-être déjà de nouveau visible. recharge pour vérifier.

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = ton journal n’a pas répondu

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = les données restent masquées si tu les importes ou les synchronises de nouveau.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = la recherche et les agents connectés peuvent encore les retrouver.

journal.window.body.hide.copy.try.again.try.again = réessayer

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = impossible d’afficher de nouveau ce jour. rien n’a changé.

journal.window.body.hide.copy.unhide.unhide = afficher à nouveau

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = ton journal ne peut pas lire la liste des jours que tu as masqués. tous les jours s’affichent ici, et tu ne peux ni les masquer ni les réafficher. d’ici là, la recherche et les agents connectés omettent toutes tes données du corps.

journal.window.body.hide.data.from.day = masquer les données du corps du { $day }

journal.window.body.hide.data.receipt = les données du corps du { $day } sont masquées.

journal.window.body.hide.previous.day.carryover = le reste d’une nuit ou d’une séance d’entraînement du { $hidden_day_link }, un jour que tu as masqué, est aussi masqué ici.

journal.window.body.import.again.apple.health = importe de nouveau les données à partir d’un nouvel export d’Apple Health.

journal.window.body.import.again.dexcom = aucun outil n’importe Dexcom Clarity pour l’instant. les données restent telles quelles.

journal.window.body.import.again.oura = importe de nouveau les données depuis ton compte Oura.

journal.window.body.import.old.day = une importation antérieure de{ $slot1 }{$source}{ $slot2 }contient les données du corps de ce jour. elles sont conservées et ne sont pas lues ici.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }pour la période{ $slot2 }{$span}, données conservées et non lues ici.{ $slot3 }{$action}

journal.window.body.import.old.month = une importation antérieure de{ $slot1 }{$source}{ $slot2 }contient des données du corps pour{ $slot3 }{$month}. elles sont conservées sans être lues ici et ne s’affichent donc pas sur cette page.{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
   [one] { $done_quantity ->
       [one] toujours en cours : { $done_days } sur { $total_days } jour traité.
       [many] toujours en cours : { $done_days } sur { $total_days } jour traités.
       *[other] toujours en cours : { $done_days } sur { $total_days } jour traités.
    }
   [many] { $done_quantity ->
       [one] toujours en cours : { $done_days } sur { $total_days } de jours traité.
       [many] toujours en cours : { $done_days } sur { $total_days } de jours traités.
       *[other] toujours en cours : { $done_days } sur { $total_days } de jours traités.
    }
   *[other] { $done_quantity ->
       [one] toujours en cours : { $done_days } sur { $total_days } jours traité.
       [many] toujours en cours : { $done_days } sur { $total_days } jours traités.
       *[other] toujours en cours : { $done_days } sur { $total_days } jours traités.
    }
}

journal.window.body.import.progress.running.empty = toujours en cours, rien n’a encore été enregistré.

journal.window.body.import.progress.running.entries = { $quantity ->
    [one] toujours en cours : { $entry_count } entrée lue jusqu’ici.
    [many] toujours en cours : { $entry_count } d’entrées lues jusqu’ici.
   *[other] toujours en cours : { $entry_count } entrées lues jusqu’ici.
}

journal.window.body.import.progress.stopped.days = { $total_quantity ->
   [one] { $done_quantity ->
       [one] arrêt en cours de route : { $done_days } sur { $total_days } jour traité.
       [many] arrêt en cours de route : { $done_days } sur { $total_days } jour traités.
       *[other] arrêt en cours de route : { $done_days } sur { $total_days } jour traités.
    }
   [many] { $done_quantity ->
       [one] arrêt en cours de route : { $done_days } sur { $total_days } de jours traité.
       [many] arrêt en cours de route : { $done_days } sur { $total_days } de jours traités.
       *[other] arrêt en cours de route : { $done_days } sur { $total_days } de jours traités.
    }
   *[other] { $done_quantity ->
       [one] arrêt en cours de route : { $done_days } sur { $total_days } jours traité.
       [many] arrêt en cours de route : { $done_days } sur { $total_days } jours traités.
       *[other] arrêt en cours de route : { $done_days } sur { $total_days } jours traités.
    }
}

journal.window.body.import.progress.stopped.empty = arrêt en cours de route, rien n’a encore été enregistré.

journal.window.body.import.progress.stopped.entries = { $quantity ->
    [one] arrêt en cours de route : { $entry_count } entrée lue jusqu’ici.
    [many] arrêt en cours de route : { $entry_count } d’entrées lues jusqu’ici.
   *[other] arrêt en cours de route : { $entry_count } entrées lues jusqu’ici.
}

journal.window.body.import.span.counted.days = { $quantity ->
    [one] du { $first } au { $last }, { $count } jour
    [many] du { $first } au { $last }, { $count } de jours
   *[other] du { $first } au { $last }, { $count } jours
}

journal.window.body.import.span.counted.months = { $quantity ->
    [one] du { $first } au { $last } ({ $count } mois)
    [many] du { $first } au { $last } ({ $count } de mois)
   *[other] du { $first } au { $last } ({ $count } mois)
}

journal.window.body.import.span.month = {$month}{ $slot1 }(par mois)

journal.window.body.import.span.unknown = période inconnue

journal.window.body.link.label.body.overview = aperçu du corps →

journal.window.body.link.label.body.overview.variant2 = ← aperçu du corps

journal.window.body.link.label.body.overview.variant3 = aperçu du corps

journal.window.body.logged.who.by = toi, dans{ $slot1 }{$source}

journal.window.body.logged.who.you = toi

journal.window.body.message.it.may.already.be.back.in = les données sont peut-être déjà de retour dans ton journal. recharge pour vérifier.

journal.window.body.message.it.may.already.be.erased.reload = les données sont peut-être déjà effacées. recharge pour vérifier.

journal.window.body.message.it.may.already.be.in.the = les données sont peut-être déjà dans la corbeille. recharge pour vérifier.

journal.window.body.message.it.s.back.in.your.journal = les données sont de retour dans ton journal.

journal.window.body.message.it.s.in.the.trash.you = les données sont dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.body.message.it.s.still.in.the.trash = les données sont encore dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.body.message.it.s.still.in.your.journal = les données sont encore dans ton journal.

journal.window.body.section.heading.counts = décomptes

journal.window.body.section.heading.earlier.imports.kept.but.not.read = importations antérieures, conservées et non lues ici

journal.window.body.section.heading.every.day.held = tous les jours conservés

journal.window.body.section.heading.for.this.date = pour cette date

journal.window.body.section.heading.imports = importations

journal.window.body.section.heading.logged = entrées enregistrées

journal.window.body.section.heading.readings = mesures

journal.window.body.section.heading.sources.held = sources conservées

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = phase de sommeil{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = impossible de charger les données du corps de ce jour

journal.window.body.status.text.couldn.t.load.your.body.data = impossible de charger tes données du corps

journal.window.body.strava.commute = trajet domicile-travail

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }h

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }min

journal.window.body.strava.duration.time = {$hours}{ $slot1 }h{ $slot2 }{$minutes}{ $slot3 }min

journal.window.body.strava.elevation = dénivelé positif{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = fréq. cardiaque moy.{ $slot1 }{$average}, max.{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = fréquence cardiaque moy.{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = fréquence cardiaque max.{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = saisie manuelle

journal.window.body.strava.moving.hours = en mouvement { $hours } h

journal.window.body.strava.moving.minutes = en mouvement { $minutes } min

journal.window.body.strava.moving.time = en mouvement { $hours } h { $minutes } min

journal.window.body.strava.power = puissance moy.{ $slot1 }{$average}{ $slot2 }W, pond.{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = puissance moy.{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = puissance pondérée{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = séance d’entraînement

journal.window.body.title.couldn.t.erase.that.workout = impossible d’effacer cette séance d’entraînement

journal.window.body.title.couldn.t.move.that.to.the = impossible de mettre cet élément à la corbeille

journal.window.body.title.couldn.t.recover.that.workout = impossible de récupérer cette séance d’entraînement

journal.window.body.title.delete.this.workout = supprimer cette séance d’entraînement ?

journal.window.body.title.erase.this.workout.now = effacer cette séance d’entraînement maintenant ?

journal.window.body.title.moved.to.the.trash = mise à la corbeille effectuée

journal.window.body.title.workout.erased.from.your.journal = séance d’entraînement effacée de ton journal

journal.window.body.title.workout.recovered = séance d’entraînement récupérée

journal.window.body.title.your.journal.didn.t.answer = ton journal n’a pas répondu

journal.window.body.visible.text.nothing.for.this.day = rien pour ce jour.

journal.window.body.visible.text.part.of.this.day.couldn.t = impossible de lire une partie des données de ce jour.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = les données de ton corps, dans ton journal.

journal.window.body.window.state.text.loading.body.data = chargement des données du corps…

journal.window.body.window.state.text.loading.body.day = chargement des données du corps pour ce jour…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = si tu importes de nouveau un téléchargement Strava, cette séance d’entraînement revient. un jour que tu as masqué reste masqué après une nouvelle importation.

journal.window.body.workout.copy.back.back = retour

journal.window.body.workout.copy.cancel.cancel = annuler

journal.window.body.workout.copy.erase.now.erase.now = effacer maintenant

journal.window.body.workout.copy.move.to.trash.move.to.trash = mettre à la corbeille

journal.window.body.workout.copy.open.trash.open.trash = ouvrir la corbeille

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = la séance d’entraînement quitte ton journal maintenant et ne pourra plus être récupérée.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = la séance d’entraînement quitte ton journal et reste dans la corbeille jusqu’à son effacement. tu peux la récupérer d’ici là.

journal.window.body.workout.copy.recover.recover = récupérer

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = les activités, résumés et entités qui en découlent ailleurs dans ton journal ne sont pas effacés et peuvent encore le mentionner.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = les activités, résumés et entités qui en découlent ailleurs dans ton journal restent là où ils sont et peuvent encore le mentionner.

journal.window.body.workout.delete.name = supprimer { $workout_name }

journal.window.body.workout.strava.additional.count = { $quantity ->
    [one] autre résultat Strava · { $count }
    [many] autres résultats Strava · { $count }
   *[other] autres résultats Strava · { $count }
}

journal.window.body.workout.strava.figures = chiffres de Strava : { $figures }

journal.window.body.workout.trash.recovers.until.day = effacement le { $erase_day }, sauf si tu la récupères.

journal.window.calendar.note.added = Événement de calendrier ajouté

journal.window.calendar.note.added.titled = Événement de calendrier ajouté : { $title }

journal.window.calendar.note.attendee.owner = { $name }, toi

journal.window.calendar.note.attendee.pair = { $attendees } ; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = Calendrier : { $calendar }

journal.window.calendar.note.calendar.account = Calendrier : { $calendar } ({ $account })

journal.window.calendar.note.changed = Événement de calendrier modifié

journal.window.calendar.note.changed.titled = Événement de calendrier modifié : { $title }

journal.window.calendar.note.date = { $weekday } { $day } { $month } { $year }

journal.window.calendar.note.invited = Invitations : { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
    [one] Invitations : { $attendees } et { $remaining } autre personne
    [many] Invitations : { $attendees } et { $remaining } d’autres personnes
   *[other] Invitations : { $attendees } et { $remaining } autres personnes
}

journal.window.calendar.note.notes = Notes : { $notes }

journal.window.calendar.note.recorded = Enregistré le { $date } à { $time } ({ $offset })

journal.window.calendar.note.removed = Événement de calendrier retiré

journal.window.calendar.note.removed.titled = Événement de calendrier retiré : { $title }

journal.window.calendar.note.repeats = Répétition : { $repeats }

journal.window.calendar.note.when.across.days = Quand : du { $start_date } à { $start_time } au { $end_date } à { $end_time }

journal.window.calendar.note.when.across.days.zoned = Quand : du { $start_date } à { $start_time } au { $end_date } à { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = Quand : le { $date }, toute la journée

journal.window.calendar.note.when.all.days = Quand : du { $start_date } au { $end_date }, journées entières

journal.window.calendar.note.when.same.day = Quand : le { $date }, de { $start_time } à { $end_time }

journal.window.calendar.note.when.same.day.zoned = Quand : le { $date }, de { $start_time } à { $end_time } ({ $zone })

journal.window.calendar.note.when.time = Quand : le { $date } à { $time }

journal.window.calendar.note.when.time.zoned = Quand : le { $date } à { $time } ({ $zone })

journal.window.calendar.note.where = Lieu : { $location }

journal.window.chrome.connection.connecting = connexion en cours…

journal.window.chrome.connection.delayed = certaines fonctions peuvent prendre du retard

journal.window.chrome.connection.reconnecting = connexion interrompue. reconnexion en cours

journal.window.chrome.console.action.clear = effacer

journal.window.chrome.console.action.close = fermer

journal.window.chrome.console.action.send = envoyer

journal.window.chrome.console.action.send.all = envoyer à l’assistance

journal.window.chrome.console.action.show.details = afficher les détails

journal.window.chrome.console.detail.location.label = emplacement

journal.window.chrome.console.detail.message.label = message

journal.window.chrome.console.detail.stack.label = pile d’appels

journal.window.chrome.console.empty = aucun message système pour cette session.

journal.window.chrome.console.heading = messages système

journal.window.chrome.console.link.label = messages système

journal.window.chrome.console.reporting.off = l’envoi de rapports est désactivé.

journal.window.chrome.console.summary.load.failed = impossible de charger une partie de cette page.

journal.window.chrome.console.summary.request.failed = impossible de terminer cette demande.

journal.window.chrome.console.summary.unexpected = un élément de cette page n’a pas fonctionné.

journal.window.chrome.console.tab.all = tout

journal.window.chrome.console.tab.errors = erreurs

journal.window.chrome.console.tab.info = info

journal.window.chrome.console.tab.warnings = avertissements

journal.window.chrome.day.zones.all = les horaires de ce jour sont exprimés dans ces fuseaux : { $zones }

journal.window.chrome.day.zones.part = certains horaires de ce jour sont exprimés dans ces fuseaux : { $zones }

journal.window.chrome.log.read.failed = impossible de lire ce log. recharge pour réessayer.

journal.window.chrome.reload.hint = recharge pour réessayer.

journal.window.chrome.report.action.cancel = annuler

journal.window.chrome.report.action.send = continuer vers l’assistance

journal.window.chrome.report.app.label = app

journal.window.chrome.report.button.label = signaler le problème

journal.window.chrome.report.default.subject = erreur du tableau de bord

journal.window.chrome.report.error.code.label = code d’erreur

journal.window.chrome.report.privacy.note = rien ne quitte ce journal tant que tu n’envoies pas le formulaire sur le site d’assistance.

journal.window.chrome.report.recent.label = lignes d’erreur récentes

journal.window.chrome.report.route.label = route

journal.window.chrome.report.title = vérifier ce rapport

journal.window.chrome.retry = réessayer

journal.window.chrome.section.error = impossible de charger cette section

journal.window.chrome.still.working = toujours en cours…

journal.window.chrome.unknown.error = une erreur s’est produite. recharge pour réessayer.

journal.window.chrome.view.document.title = { $view ->
        [agents] agents - journal
        [activities] activités - journal
        [backup] sauvegarde - journal
        [body] corps - journal
        [curation] suggestions - journal
        [entities] entités - journal
        [health] état du système - journal
        [home] accueil - journal
        [import] importation - journal
        [map] carte - journal
        [more] plus - journal
        [network] réseau - journal
        [search] recherche - journal
        [settings] paramètres - journal
        [sources] sources - journal
        [speakers] intervenants - journal
        [stats] statistiques - journal
        [support] assistance - journal
        [thinking] réflexion - journal
        [transcripts] transcriptions - journal
        [year] année - journal
       *[other] { $fallback_label } - journal
    }

journal.window.chrome.view.status.document.title = { $view ->
        [agents] agents - journal
        [activities] activités - journal
        [backup] sauvegarde - journal
        [body] corps - journal
        [curation] suggestions - journal
        [entities] entités - journal
        [health] état - journal
        [home] accueil - journal
        [import] importation - journal
        [map] carte - journal
        [more] plus - journal
        [network] réseau - journal
        [search] recherche - journal
        [settings] paramètres - journal
        [sources] sources - journal
        [speakers] intervenants - journal
        [stats] statistiques - journal
        [support] assistance - journal
        [thinking] réflexion - journal
        [transcripts] transcriptions - journal
        [year] année - journal
       *[other] { $fallback_label } - journal
    }

journal.window.chrome.zone.time = heure ({ $label })

journal.window.content.action.heading = ### { $action } par { $actor }

journal.window.content.action.parameters = **Paramètres :**

journal.window.content.action.source = **Source :** { $source }

journal.window.content.action.talent = **Talent :** [{ $id }](/app/thinking/#runs/run/{ $id })

journal.window.content.action.time = **Heure :** { $time }

journal.window.content.action.unknown = inconnu

journal.window.content.activity.field.activity = - Activité : { $value }

journal.window.content.activity.field.day = - Jour : { $value }

journal.window.content.activity.field.description = - Description : { $value }

journal.window.content.activity.field.details = - Détails : { $value }

journal.window.content.activity.field.facet = - Facette : { $value }

journal.window.content.activity.field.kind = - Type : { $value }

journal.window.content.activity.field.level = - Niveau du dernier segment actif : { $value }

journal.window.content.activity.field.time = - Heure : { $value }

journal.window.content.activity.hidden = - Masqué : oui

journal.window.content.activity.omitted = Tout ce qui est enregistré avec cette activité ne tient pas dans cette entrée. La fiche complète de l’activité contient l’ensemble.

journal.window.content.activity.role.attendee = - Personnes présentes : { $names }

journal.window.content.activity.role.heard = - Dans la conversation : { $names }

journal.window.content.activity.role.mentioned = - Personnes mentionnées : { $names }

journal.window.content.activity.role.other = - Participation : { $names }

journal.window.content.activity.role.visible = - À l’écran : { $names }

journal.window.content.activity.saved.relation = Relation enregistrée : { $value }

journal.window.content.activity.topics = Sujets : { $topics }

journal.window.content.activity.untitled = Activité sans titre

journal.window.content.body.attribution = d’après les données enregistrées par { $source }

journal.window.content.body.attribution.from = d’après les données de { $by } enregistrées par { $source }

journal.window.content.body.attribution.values = { $attribution } : { $values }

journal.window.content.body.heading = ## { $source } { $kind } : { $label }

journal.window.content.body.kind.default = expérience

journal.window.content.body.span = de { $start } à { $end }

journal.window.content.browser.app.paused = l’app solstone est en pause

journal.window.content.browser.context = contexte : { $details }

journal.window.content.browser.duration.d = { $days } j

journal.window.content.browser.duration.dh = { $days } j { $hours } h

journal.window.content.browser.duration.h = { $hours } h

journal.window.content.browser.duration.hm = { $hours } h { $minutes } min

journal.window.content.browser.duration.m = { $minutes } min

journal.window.content.browser.duration.s = { $seconds } s

journal.window.content.browser.language = langue { $lang }

journal.window.content.browser.media.playing = média en cours de lecture

journal.window.content.browser.media.playing.muted = média en cours de lecture, son coupé

journal.window.content.browser.page.default = Page du navigateur

journal.window.content.browser.tab.age = onglet ouvert depuis au moins { $duration }

journal.window.content.browser.tab.background = onglet en arrière-plan

journal.window.content.browser.tab.front = onglet au premier plan

journal.window.content.browser.tab.front.focused = onglet au premier plan, fenêtre active

journal.window.content.browser.tab.front.unfocused = onglet au premier plan, fenêtre inactive

journal.window.content.chat.speaker.assistant = Assistant

journal.window.content.chat.speaker.human = Personne

journal.window.content.chat.speaker.unknown = Inconnu

journal.window.content.chat.speaker.you = Toi

journal.window.content.chat.turn = **{ $speaker } :** { $text }

journal.window.content.desktop.activity.field.app = app : { $value }

journal.window.content.desktop.activity.field.app.id = identifiant de l’app : { $value }

journal.window.content.desktop.activity.field.capability = fonction : { $value }

journal.window.content.desktop.activity.field.cwd = répertoire de travail : { $value }

journal.window.content.desktop.activity.field.end = fin (ms) : { $value }

journal.window.content.desktop.activity.field.exe = exécutable : { $value }

journal.window.content.desktop.activity.field.kind = type : { $value }

journal.window.content.desktop.activity.field.method = méthode : { $value }

journal.window.content.desktop.activity.field.pane.title = titre du panneau : { $value }

journal.window.content.desktop.activity.field.path = chemin : { $value }

journal.window.content.desktop.activity.field.session = session : { $value }

journal.window.content.desktop.activity.field.start = début (ms) : { $value }

journal.window.content.desktop.activity.field.state = état : { $value }

journal.window.content.desktop.activity.field.status = état : { $value }

journal.window.content.desktop.activity.field.stream = flux de données : { $value }

journal.window.content.desktop.activity.field.title = titre : { $value }

journal.window.content.desktop.activity.field.url = URL : { $value }

journal.window.content.desktop.activity.field.window = fenêtre : { $value }

journal.window.content.desktop.activity.heading = activité du bureau

journal.window.content.document.absent = Non précisé dans ce document

journal.window.content.document.asset.unnamed = Actif sans nom

journal.window.content.document.detail.applies = S’applique à : { $value }

journal.window.content.document.detail.timing = Calendrier : { $value }

journal.window.content.document.party.unnamed = Partie sans nom

journal.window.content.document.section.assets = Actifs et biens

journal.window.content.document.section.conditions = Conditions et déclencheurs

journal.window.content.document.section.dates = Dates importantes

journal.window.content.document.section.overview = Aperçu

journal.window.content.document.section.parties = Parties et rôles

journal.window.content.document.section.provisions = Dispositions principales

journal.window.content.document.section.summary = Résumé

journal.window.content.entity.aka = **Autres noms :** { $items }

journal.window.content.entity.description.none = *(Aucune description disponible)*

journal.window.content.entity.name.unnamed = Sans nom

journal.window.content.entity.tags = **Étiquettes :** { $items }

journal.window.content.entity.type.unknown = Inconnu

journal.window.content.event.created = **Créé le :** { $date }

journal.window.content.event.heading.occurred = ### { $kind } : { $title }

journal.window.content.event.heading.planned = ### Prévu ({ $kind }) : { $title }

journal.window.content.event.participants.occurred = **Participants :** { $names }

journal.window.content.event.participants.planned = **Participants attendus :** { $names }

journal.window.content.event.time.occurred = **Heure effective :** { $start }

journal.window.content.event.time.occurred.range = **Horaire effectif :** { $start } - { $end }

journal.window.content.event.time.scheduled = **Heure prévue :** { $start }

journal.window.content.event.time.scheduled.range = **Horaire prévu :** { $start } - { $end }

journal.window.content.event.type.default = Événement

journal.window.content.import.attendees = Personnes présentes : { $attendees }

journal.window.content.import.book.by = ## { $book }, par { $author }

journal.window.content.import.book.unknown = Livre inconnu

journal.window.content.import.duration.min = { $minutes } min

journal.window.content.import.event.untitled = Événement sans titre

journal.window.content.import.links = Liens : { $links }

journal.window.content.import.loc = Lieu { $location }

journal.window.content.import.location = Lieu : { $location }

journal.window.content.import.note.line = Note : { $content }

journal.window.content.import.note.untitled = Note sans titre

journal.window.content.import.page = Page { $page }

journal.window.content.import.tags = Étiquettes : { $tags }

journal.window.content.objects.class.bird = oiseau

journal.window.content.objects.class.bottle = bouteille

journal.window.content.objects.class.bowl = bol

journal.window.content.objects.class.car = voiture

journal.window.content.objects.class.cell.phone = téléphone portable

journal.window.content.objects.class.cup = tasse

journal.window.content.objects.class.laptop = ordinateur portable

journal.window.content.objects.class.person = personne

journal.window.content.objects.class.tie = cravate

journal.window.content.objects.class.truck = camion

journal.window.content.objects.class.tv = téléviseur

journal.window.content.objects.count = { $name } ×{ $count }

journal.window.content.objects.line = **Objets :** { $summary }

journal.window.content.observation.observed = - { $content } (date d’observation : { $day })

journal.window.content.possible.name = nom possible : { $name }

journal.window.content.protected.video.body = Une fenêtre de { $service } était à l’écran pendant environ { $duration }, alors que la réception des données d’écran et audio était en pause.

journal.window.content.protected.video.body.app = Une fenêtre de { $service } était à l’écran dans { $app } pendant environ { $duration }, alors que la réception des données d’écran et audio était en pause.

journal.window.content.protected.video.body.app.title = Une fenêtre de { $service } intitulée "{ $title }" était à l’écran dans { $app } pendant environ { $duration }, alors que la réception des données d’écran et audio était en pause.

journal.window.content.protected.video.body.title = Une fenêtre de { $service } intitulée "{ $title }" était à l’écran pendant environ { $duration }, alors que la réception des données d’écran et audio était en pause.

journal.window.content.protected.video.heading = ## Vidéo protégée : { $service }

journal.window.content.protected.video.minutes = {
    $quantity ->
        [one] 1 minute
        [many] { $quantity } de minutes
       *[other] { $quantity } minutes
}

journal.window.content.raw.screen.category = **Catégorie :** { $category }

journal.window.content.raw.screen.meeting = **Réunion** ({ $platform })

journal.window.content.raw.screen.participants = **Participants :**

journal.window.content.raw.screen.share = **Partage d’écran :**

journal.window.content.raw.screen.share.by = **Partage d’écran par { $presenter } :**

journal.window.content.raw.screen.unknown = inconnu

journal.window.content.raw.screen.unknown.title = Inconnu

journal.window.content.screen.entities.heading = ## Entités

journal.window.content.screen.entities.none = Non précisé

journal.window.content.screen.entity.default = Entité

journal.window.content.workout.calories = { $kcal } kcal

journal.window.content.workout.distance = { $km } km

journal.window.content.workout.duration.h = { $hours } h

journal.window.content.workout.duration.hm = { $hours } h { $minutes } min

journal.window.content.workout.duration.m = { $minutes } min

journal.window.content.workout.elapsed = durée totale { $duration }

journal.window.content.workout.elevation = dénivelé positif de { $m } m

journal.window.content.workout.flag.commute = trajet domicile-travail

journal.window.content.workout.flag.manual = saisie manuelle

journal.window.content.workout.heading = ## Séance d’entraînement Strava : { $name }

journal.window.content.workout.hr.avg = fréquence cardiaque moyenne de { $avg } bpm

journal.window.content.workout.hr.avg.max = fréquence cardiaque moyenne de { $avg } bpm, maximale de { $max } bpm

journal.window.content.workout.hr.max = fréquence cardiaque maximale de { $max } bpm

journal.window.content.workout.more = autres résultats Strava :

journal.window.content.workout.moving = { $duration } en mouvement

journal.window.content.workout.name.default = séance d’entraînement

journal.window.content.workout.power.avg = puissance moyenne de { $avg } W

journal.window.content.workout.power.avg.weighted = puissance moyenne de { $avg } W, pondérée de { $weighted } W

journal.window.content.workout.power.weighted = puissance pondérée de { $weighted } W

journal.window.content.workout.recorded = d’après les données de Strava : { $details }

journal.window.content.workout.started = début à { $time }

journal.window.home.accessible.name.days.of.the.week = jours de la semaine

journal.window.home.accessible.name.originals.pages = pages des originaux

journal.window.home.accessible.name.which.day = quel jour

journal.window.home.account.tab.today = aujourd’hui

journal.window.home.account.tab.yesterday = hier

journal.window.home.action.all.of.todays.activities = toutes les activités d’aujourd’hui →

journal.window.home.action.all.of.yesterdays.activities = toutes les activités d’hier

journal.window.home.action.check.status = vérifier l’état

journal.window.home.action.copy = copier

journal.window.home.action.how.this.was.written = comment ce texte a été rédigé →

journal.window.home.action.open.experiences = ouvrir les expériences

journal.window.home.action.open.it = ouvrir →

journal.window.home.action.open.your.week = ouvrir ta semaine →

journal.window.home.action.see.health = voir l’état du système →

journal.window.home.action.see.status = voir l’état →

journal.window.home.action.see.the.run = voir l’exécution →

journal.window.home.action.undo = annuler

journal.window.home.action.what.it.fixes = ce que la mise à jour corrige ↗

journal.window.home.activity.source.browser = depuis ton navigateur

journal.window.home.activity.source.browser.named = depuis ton navigateur ({ $device })

journal.window.home.activity.source.computer = depuis ton ordinateur

journal.window.home.activity.source.computer.named = depuis ton ordinateur ({ $device })

journal.window.home.activity.source.ipad = depuis ton ipad

journal.window.home.activity.source.ipad.named = depuis ton ipad ({ $device })

journal.window.home.activity.source.iphone = depuis ton iphone

journal.window.home.activity.source.iphone.named = depuis ton iphone ({ $device })

journal.window.home.activity.source.mac = depuis ton mac

journal.window.home.activity.source.mac.named = depuis ton mac ({ $device })

journal.window.home.activity.source.phone = depuis ton téléphone

journal.window.home.activity.source.phone.named = depuis ton téléphone ({ $device })

journal.window.home.activity.source.phrase = depuis ton appareil{ $slot1 }({ $kind })

journal.window.home.activity.source.phrase.named = depuis ton appareil{ $slot1 }({ $kind }){ $slot2 }· { $device }

journal.window.home.activity.source.tablet = depuis ta tablette

journal.window.home.activity.source.tablet.named = depuis ta tablette ({ $device })

journal.window.home.activity.source.terminal = depuis ton terminal

journal.window.home.activity.source.terminal.named = depuis ton terminal ({ $device })

journal.window.home.activity.source.watch = depuis ta montre

journal.window.home.activity.source.watch.named = depuis ta montre ({ $device })

journal.window.home.activity.title.fallback = activité sans titre

journal.window.home.attention.agent.errors.count = { $quantity ->
    [one] { $count } erreur d’agent aujourd’hui. demande ce qui s’est passé
    [many] { $count } d’erreurs d’agent aujourd’hui. demande ce qui s’est passé
   *[other] { $count } erreurs d’agent aujourd’hui. demande ce qui s’est passé
}

journal.window.home.attention.heading = en attente de ta réponse

journal.window.home.attention.import.complete = importation terminée.

journal.window.home.body.account.mindfulness = pleine conscience

journal.window.home.body.account.sleep = sommeil

journal.window.home.body.activity.line = { $arrangement ->
       *[untimed-no-distance-no-source-intact] { $activity }.
        [untimed-no-distance-no-source-part-removed] { $activity }, avec une partie en moins.
        [untimed-no-distance-logged-intact] { $activity }, saisie manuelle.
        [untimed-no-distance-logged-part-removed] { $activity }, saisie manuelle, avec une partie en moins.
        [untimed-no-distance-recorded-intact] { $activity }, données de { $source_names }.
        [untimed-no-distance-recorded-part-removed] { $activity }, données de { $source_names }, avec une partie en moins.
        [untimed-distance-no-source-intact] { $activity }, { $distance }.
        [untimed-distance-no-source-part-removed] { $activity }, { $distance }, avec une partie en moins.
        [untimed-distance-logged-intact] { $activity }, { $distance }, saisie manuelle.
        [untimed-distance-logged-part-removed] { $activity }, { $distance }, saisie manuelle, avec une partie en moins.
        [untimed-distance-recorded-intact] { $activity }, { $distance }, données de { $source_names }.
        [untimed-distance-recorded-part-removed] { $activity }, { $distance }, données de { $source_names }, avec une partie en moins.
        [start-no-distance-no-source-intact] { $activity }, à partir de { $started_at }.
        [start-no-distance-no-source-part-removed] { $activity }, à partir de { $started_at }, avec une partie en moins.
        [start-no-distance-logged-intact] { $activity }, à partir de { $started_at }, saisie manuelle.
        [start-no-distance-logged-part-removed] { $activity }, à partir de { $started_at }, saisie manuelle, avec une partie en moins.
        [start-no-distance-recorded-intact] { $activity }, à partir de { $started_at }, données de { $source_names }.
        [start-no-distance-recorded-part-removed] { $activity }, à partir de { $started_at }, données de { $source_names }, avec une partie en moins.
        [start-distance-no-source-intact] { $activity }, à partir de { $started_at }, { $distance }.
        [start-distance-no-source-part-removed] { $activity }, à partir de { $started_at }, { $distance }, avec une partie en moins.
        [start-distance-logged-intact] { $activity }, à partir de { $started_at }, { $distance }, saisie manuelle.
        [start-distance-logged-part-removed] { $activity }, à partir de { $started_at }, { $distance }, saisie manuelle, avec une partie en moins.
        [start-distance-recorded-intact] { $activity }, à partir de { $started_at }, { $distance }, données de { $source_names }.
        [start-distance-recorded-part-removed] { $activity }, à partir de { $started_at }, { $distance }, données de { $source_names }, avec une partie en moins.
        [range-no-distance-no-source-intact] { $activity }, de { $started_at } à { $ended_at }.
        [range-no-distance-no-source-part-removed] { $activity }, de { $started_at } à { $ended_at }, avec une partie en moins.
        [range-no-distance-logged-intact] { $activity }, de { $started_at } à { $ended_at }, saisie manuelle.
        [range-no-distance-logged-part-removed] { $activity }, de { $started_at } à { $ended_at }, saisie manuelle, avec une partie en moins.
        [range-no-distance-recorded-intact] { $activity }, de { $started_at } à { $ended_at }, données de { $source_names }.
        [range-no-distance-recorded-part-removed] { $activity }, de { $started_at } à { $ended_at }, données de { $source_names }, avec une partie en moins.
        [range-distance-no-source-intact] { $activity }, de { $started_at } à { $ended_at }, { $distance }.
        [range-distance-no-source-part-removed] { $activity }, de { $started_at } à { $ended_at }, { $distance }, avec une partie en moins.
        [range-distance-logged-intact] { $activity }, de { $started_at } à { $ended_at }, { $distance }, saisie manuelle.
        [range-distance-logged-part-removed] { $activity }, de { $started_at } à { $ended_at }, { $distance }, saisie manuelle, avec une partie en moins.
        [range-distance-recorded-intact] { $activity }, de { $started_at } à { $ended_at }, { $distance }, données de { $source_names }.
        [range-distance-recorded-part-removed] { $activity }, de { $started_at } à { $ended_at }, { $distance }, données de { $source_names }, avec une partie en moins.
    }

journal.window.home.body.sources.and = { $start }{ $slot1 }et{ $slot2 }{ $last }

journal.window.home.body.time.with.day = { $time }{ $slot1 }le{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = le résumé d’hier est généralement prêt à 10 h.

journal.window.home.briefing.late.hour.count = { $quantity ->
    [one] il a { $hours } h de retard.
    [many] il a { $hours } h de retard.
   *[other] il a { $hours } h de retard.
}

journal.window.home.briefing.written.timestamp = rédigé à { $written_at }

journal.window.home.button.label.show.all = tout afficher →

journal.window.home.button.label.try.again = Réessayer

journal.window.home.connections.events.count = { $quantity ->
    [one] { $count } événement
    [many] { $count } d’événements
   *[other] { $count } événements
}

journal.window.home.connections.evidence.transcription = transcrit ainsi : "{ $label }"

journal.window.home.connections.horizon.day = les connexions liées à des moments passés au même endroit ne remontent pas au-delà du { $day }.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
    [one] { $earlier_days } jour antérieur reste dans ton journal ; ces connexions n’ont pas encore été établies.
    [many] { $earlier_days } de jours antérieurs restent dans ton journal ; ces connexions n’ont pas encore été établies.
   *[other] { $earlier_days } jours antérieurs restent dans ton journal ; ces connexions n’ont pas encore été établies.
}

journal.window.home.connections.mentions.count = { $quantity ->
    [one] { $count } nom mentionné dans ton journal
    [many] { $count } de noms mentionnés dans ton journal
   *[other] { $count } noms mentionnés dans ton journal
}

journal.window.home.connections.moments.count = { $quantity ->
        [one] { $count } moment
        [many] { $count } de moments
       *[other] { $count } moments
    }

journal.window.home.connections.moments.recent.count = { $quantity ->
    [one] { $count } moment · le plus récent le { $day }
    [many] { $count } de moments · le plus récent le { $day }
   *[other] { $count } moments · le plus récent le { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
    [one] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } jour.
    [many] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } de jours.
   *[other] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } jours.
}

journal.window.home.device.last.added.hour = { $quantity ->
    [one] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } heure.
    [many] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } d’heures.
   *[other] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } heures.
}

journal.window.home.device.last.added.minute = { $quantity ->
    [one] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } minute.
    [many] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } de minutes.
   *[other] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } minutes.
}

journal.window.home.device.last.added.month = { $quantity ->
    [one] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } mois.
    [many] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } de mois.
   *[other] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } mois.
}

journal.window.home.device.last.added.second = { $quantity ->
    [one] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } seconde.
    [many] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } de secondes.
   *[other] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } secondes.
}

journal.window.home.device.last.added.week = { $quantity ->
    [one] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } semaine.
    [many] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } de semaines.
   *[other] l’app solstone sur { $name } a ajouté des données à ton journal pour la dernière fois il y a { $count } semaines.
}

journal.window.home.device.paired = l’app solstone sur{ $slot1 }{ $name }{ $slot2 }est associée.

journal.window.home.device.paired.awaiting = l’app solstone sur{ $slot1 }{ $name }{ $slot2 }est associée. ce que tu partages avec elle arrive dans ton journal environ toutes les 5 minutes.

journal.window.home.disclosure.label.review.originals = vérifier les fichiers d’origine

journal.window.home.disclosure.label.what.this.summary.covers = ce que ce résumé présente

journal.window.home.download.speech.progress = téléchargement du modèle de reconnaissance vocale · { $downloaded_gb } Go sur { $total_gb } Go

journal.window.home.download.thinking.progress = téléchargement du modèle local · { $downloaded_gb } Go sur { $total_gb } Go

journal.window.home.first.segment.arrived = ton premier segment, de{ $slot1 }{ $time }, est arrivé.

journal.window.home.first.segment.pending = ton premier segment, de{ $slot1 }{ $time }, est arrivé. la réflexion ne l’a pas encore traité.

journal.window.home.first.segment.read = ton premier segment, de{ $slot1 }{ $time }, est arrivé. la réflexion l’a lu.

journal.window.home.health.age.just.now = à l’instant

journal.window.home.health.attention.count = { $quantity ->
    [one] { $count } élément demande ton attention
    [many] { $count } d’éléments demandent ton attention
   *[other] { $count } éléments demandent ton attention
}

journal.window.home.health.awaiting.first.headline = l’app solstone sur l’un de tes appareils n’a encore rien ajouté à ton journal.

journal.window.home.health.backlog.day.needs.help = un jour de ton journal a besoin de ton aide.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = configurer un appareil →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = voir les appareils →

journal.window.home.health.empty.registry.headline = l’app solstone ne fonctionne encore sur aucun appareil. configure un appareil pour démarrer ton journal.

journal.window.home.health.no.eligible.headline = l’app solstone n’est configurée sur aucun de tes appareils pour ajouter des données à ton journal en ce moment.

journal.window.home.health.not.yet.active.headline = l’app solstone ajoute des données à ton journal.

journal.window.home.health.quiet.devices = { $quantity ->
    [one] { $count } appareil n’a rien ajouté à ton journal récemment : { $devices }.
    [many] { $count } d’appareils n’ont rien ajouté à ton journal récemment : { $devices }.
   *[other] { $count } appareils n’ont rien ajouté à ton journal récemment : { $devices }.
    }

journal.window.home.health.quiet.elapsed.day = { $quantity ->
    [one] { $device } n’a rien ajouté à ton journal depuis { $count } jour.
    [many] { $device } n’a rien ajouté à ton journal depuis { $count } de jours.
   *[other] { $device } n’a rien ajouté à ton journal depuis { $count } jours.
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
    [one] { $device } n’a rien ajouté à ton journal depuis { $count } heure.
    [many] { $device } n’a rien ajouté à ton journal depuis { $count } d’heures.
   *[other] { $device } n’a rien ajouté à ton journal depuis { $count } heures.
}

journal.window.home.health.quiet.elapsed.just.now = { $device } a ajouté des données à ton journal pour la dernière fois à l’instant.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
    [one] { $device } n’a rien ajouté à ton journal depuis { $count } minute.
    [many] { $device } n’a rien ajouté à ton journal depuis { $count } de minutes.
   *[other] { $device } n’a rien ajouté à ton journal depuis { $count } minutes.
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
    [one] { $device } n’a rien ajouté à ton journal depuis { $count } mois.
    [many] { $device } n’a rien ajouté à ton journal depuis { $count } de mois.
   *[other] { $device } n’a rien ajouté à ton journal depuis { $count } mois.
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
    [one] { $device } n’a rien ajouté à ton journal depuis { $count } seconde.
    [many] { $device } n’a rien ajouté à ton journal depuis { $count } de secondes.
   *[other] { $device } n’a rien ajouté à ton journal depuis { $count } secondes.
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
    [one] { $device } n’a rien ajouté à ton journal depuis { $count } semaine.
    [many] { $device } n’a rien ajouté à ton journal depuis { $count } de semaines.
   *[other] { $device } n’a rien ajouté à ton journal depuis { $count } semaines.
}

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }n’a rien ajouté à ton journal récemment.

journal.window.home.health.ready = tout fonctionne

journal.window.home.health.residue.headline = rien ne demande ton attention pour l’instant.

journal.window.home.health.unavailable.headline = l’état de tes appareils est actuellement incertain.

journal.window.home.health.unnamed.idle.issue = l’app solstone sur l’un de tes appareils n’a rien ajouté à ton journal récemment.

journal.window.home.health.upload.devices = { $quantity ->
    [one] ton journal n’a pas pu accepter les envois de { $devices }.
    [many] ton journal n’a pas pu accepter les envois de { $count } d’appareils : { $devices }.
   *[other] ton journal n’a pas pu accepter les envois de { $count } appareils : { $devices }.
}

journal.window.home.held.activity.safety.check = le traitement des activités est suspendu pour une vérification de sécurité.

journal.window.home.held.all.safety.check = toutes les tâches en attente sont suspendues pour une vérification de sécurité.

journal.window.home.held.daily.safety.check = le traitement quotidien est suspendu pour une vérification de sécurité.

journal.window.home.held.flush.safety.check = la finalisation des activités est suspendue pour une vérification de sécurité.

journal.window.home.held.queued.safety.check = les traitements en attente sont suspendus pour une vérification de sécurité.

journal.window.home.held.search.safety.check = les mises à jour de la recherche sont suspendues pour une vérification de sécurité.

journal.window.home.held.segment.safety.check = le traitement des segments est suspendu pour une vérification de sécurité.

journal.window.home.held.weekly.safety.check = la réflexion hebdomadaire est suspendue pour une vérification de sécurité.

journal.window.home.integrity.incomplete.days = { $quantity ->
    [one] la vérification de l’intégrité s’est arrêtée après { $checked } sur { $total } jour.
    [many] la vérification de l’intégrité s’est arrêtée après { $checked } sur { $total } de jours.
   *[other] la vérification de l’intégrité s’est arrêtée après { $checked } sur { $total } jours.
}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
    [one] impossible de lire { $count } jour lors de la vérification de l’intégrité.
    [many] impossible de lire { $count } de jours lors de la vérification de l’intégrité.
   *[other] impossible de lire { $count } jours lors de la vérification de l’intégrité.
}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
    [one] { $count } fichier d’origine a changé sur le disque.
    [many] { $count } de fichiers d’origine ont changé sur le disque.
   *[other] { $count } fichiers d’origine ont changé sur le disque.
}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
    [one] impossible de lire { $count } fichier contenant des données du journal.
    [many] impossible de lire { $count } de fichiers contenant des données du journal.
   *[other] impossible de lire { $count } fichiers contenant des données du journal.
}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
    [one] { $count } fichier de transcription ou de log enregistré contient des lignes endommagées.
    [many] { $count } de fichiers de transcription ou de log enregistrés contiennent des lignes endommagées.
   *[other] { $count } fichiers de transcription ou de log enregistrés contiennent des lignes endommagées.
}

journal.window.home.integrity.issue.heal.recurrence = ton journal a dû se réparer plus d’une fois cette semaine.

journal.window.home.integrity.issue.low.disk = l’espace vient à manquer là où se trouve ton journal.

journal.window.home.integrity.issue.missing.original = { $quantity ->
    [one] il manque un fichier d’origine dans { $count } segment, sans trace de suppression.
    [many] il manque des fichiers d’origine dans { $count } de segments, sans trace de suppression.
   *[other] il manque des fichiers d’origine dans { $count } segments, sans trace de suppression.
}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
    [one] { $count } fichier reçu a été mis de côté.
    [many] { $count } de fichiers reçus ont été mis de côté.
   *[other] { $count } fichiers reçus ont été mis de côté.
}

journal.window.home.integrity.issue.search = impossible de terminer la mise à jour de la recherche.

journal.window.home.integrity.issue.search.check.overdue = la vérification quotidienne de la recherche n’a pas abouti récemment.

journal.window.home.integrity.issue.search.edges.failed = impossible de terminer la mise à jour des connexions pour la recherche.

journal.window.home.integrity.issue.search.newer.generation = la recherche a besoin d’une version plus récente du journal pour se mettre à jour.

journal.window.home.integrity.issue.search.prune.guarded = la recherche conserve encore des entrées pour les jours supprimés.

journal.window.home.integrity.issue.search.repeated.rebuild = la recherche a dû se reconstruire plus d’une fois cette semaine.

journal.window.home.integrity.issue.zero.byte = { $quantity ->
    [one] { $count } fichier d’origine est vide sur le disque.
    [many] { $count } de fichiers d’origine sont vides sur le disque.
   *[other] { $count } fichiers d’origine sont vides sur le disque.
}

journal.window.home.integrity.not.checked.yet = aucune vérification de l’intégrité n’a encore eu lieu.

journal.window.home.integrity.unavailable = impossible de lire la dernière vérification de l’intégrité.

journal.window.home.link.label.all.connections = toutes les connexions →

journal.window.home.link.label.cancel.on.the.thinking.page = annuler sur la page de réflexion →

journal.window.home.link.label.check.journal.status = vérifier l’état du journal →

journal.window.home.link.label.check.system.health = vérifier l’état du système →

journal.window.home.link.label.health = état du système →

journal.window.home.link.label.name.voices.in.speakers = nommer les voix dans la page des intervenants →

journal.window.home.link.label.other.agents.and.pairing.codes = autres agents et codes d’association →

journal.window.home.link.label.pair.a.device = associer un appareil →

journal.window.home.link.label.try.again.on.the.thinking.page = réessayer sur la page de réflexion →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
   [one] d’après { $processed_segments } sur { $batch_segments } segment traité et { $processed_activities } sur { $batch_activities } { $activity_quantity ->
        [one] entrée d’activité
        [many] d’entrées d’activité
        *[other] entrées d’activité
     } dans ce lot.
   [many] d’après { $processed_segments } sur { $batch_segments } de segments traités et { $processed_activities } sur { $batch_activities } { $activity_quantity ->
        [one] entrée d’activité
        [many] d’entrées d’activité
        *[other] entrées d’activité
     } dans ce lot.
   *[other] d’après { $processed_segments } sur { $batch_segments } segments traités et { $processed_activities } sur { $batch_activities } { $activity_quantity ->
        [one] entrée d’activité
        [many] d’entrées d’activité
        *[other] entrées d’activité
     } dans ce lot.
}

journal.window.home.narrative.coverage.clock = c’est l’heure du traitement, pas celle de l’activité.

journal.window.home.narrative.coverage.overlap = les entrées peuvent se chevaucher ; ce résumé ne couvre pas toute la journée.

journal.window.home.narrative.coverage.started = la période de traitement commence à { $start_time }.

journal.window.home.narrative.updated.timestamp = mis à jour à { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }n’arrive pas à joindre ton journal.

journal.window.home.needs.devices.named = { $quantity ->
    [one] { $count } appareil n’arrive pas à joindre ton journal : { $names }.
    [many] { $count } d’appareils n’arrivent pas à joindre ton journal : { $names }.
   *[other] { $count } appareils n’arrivent pas à joindre ton journal : { $names }.
}

journal.window.home.needs.devices.unnamed = { $quantity ->
    [one] { $count } appareil n’arrive pas à joindre ton journal.
    [many] { $count } d’appareils n’arrivent pas à joindre ton journal.
   *[other] { $count } appareils n’arrivent pas à joindre ton journal.
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
    [one] { $count } appareil sans nom
    [many] { $count } d’appareils sans nom
   *[other] { $count } appareils sans nom
}

journal.window.home.needs.sources.failing = l’app solstone sur l’un de tes appareils a du mal à ajouter{ $slot1 }{ $sources }{ $slot2 }à ton journal.

journal.window.home.needs.voice.candidate.ready = ton journal a peut-être trouvé ta voix. écoute quelques extraits et indique si c’est bien toi.

journal.window.home.needs.voice.damaged = impossible de lire ta voix enregistrée. retire-la dans les intervenants, puis apprends de nouveau ta voix au journal.

journal.window.home.needs.voice.declined.template = ta voix n’est pas encore configurée. ton journal relancera la recherche après le{ $slot1 }{ $date }, ou tu peux lui apprendre à la reconnaître dès maintenant.

journal.window.home.needs.voice.needs.more.audio = ta voix n’est pas encore configurée. ton journal la cherche chaque jour, ou tu peux lui apprendre à la reconnaître dès maintenant.

journal.window.home.needs.voice.next.look.date = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = ta voix n’est pas configurée. tes propos sont surtout brefs ou mêlés à d’autres voix. apprends au journal à la reconnaître.

journal.window.home.needs.voice.unusable = les éléments disponibles ne permettent pas de configurer ta voix. apprends à ton journal à la reconnaître sur la page des intervenants.

journal.window.home.night.briefing.not.written = le résumé d’hier n’a pas été rédigé.

journal.window.home.night.gap.additional = { $quantity ->
    [one] …et { $count } autre tâche n’a pas abouti.
    [many] …et { $count } d’autres tâches n’ont pas abouti.
   *[other] …et { $count } autres tâches n’ont pas abouti.
}

journal.window.home.night.gap.runs.failed = { $quantity ->
    [one] l’exécution de { $label } n’a pas abouti.
    [many] { $count } d’exécutions de { $label } n’ont pas abouti.
   *[other] { $count } exécutions de { $label } n’ont pas abouti.
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
    [one] l’exécution du résumé quotidien n’a pas abouti.
    [many] { $count } d’exécutions du résumé quotidien n’ont pas abouti.
   *[other] { $count } exécutions du résumé quotidien n’ont pas abouti.
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
    [one] le traitement du document n’a pas abouti.
    [many] { $count } de traitements de documents n’ont pas abouti.
   *[other] { $count } traitements de documents n’ont pas abouti.
}

journal.window.home.night.gap.runs.lost = { $quantity ->
    [one] l’exécution de { $label } n’a pas pu démarrer.
    [many] { $count } d’exécutions de { $label } n’ont pas pu démarrer.
   *[other] { $count } exécutions de { $label } n’ont pas pu démarrer.
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
    [one] l’exécution du résumé quotidien n’a pas pu démarrer.
    [many] { $count } d’exécutions du résumé quotidien n’ont pas pu démarrer.
   *[other] { $count } exécutions du résumé quotidien n’ont pas pu démarrer.
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
    [one] le traitement du document n’a pas pu démarrer.
    [many] { $count } de traitements de documents n’ont pas pu démarrer.
   *[other] { $count } traitements de documents n’ont pas pu démarrer.
}

journal.window.home.night.notes.not.written = certaines notes d’hier n’ont pas été rédigées.

journal.window.home.night.processing.did.not.finish = certains traitements de la nuit n’ont pas abouti.

journal.window.home.night.review.did.not.finish = la vérification de la nuit n’a pas abouti.

journal.window.home.night.status.unavailable = l’état du traitement d’hier est indisponible.

journal.window.home.night.work.did.not.finish = certaines tâches de la nuit n’ont pas abouti.

journal.window.home.originals.bulk.limit = choisis jusqu’à { $selection_limit } éléments à la fois. rien n’a été supprimé.

journal.window.home.originals.bulk.selection.count = { $quantity ->
    [one] { $selected_count } élément sélectionné
    [many] { $selected_count } d’éléments sélectionnés
   *[other] { $selected_count } éléments sélectionnés
}

journal.window.home.originals.bulk.selection.over.cap = sélection : { $selected_count }. une action porte sur { $selection_limit } éléments au maximum.

journal.window.home.originals.card.page.total = { $quantity ->
    [one] sur cette page : { $original_count } original · { $size }
    [many] sur cette page : { $original_count } d’originaux · { $size }
   *[other] sur cette page : { $original_count } originaux · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = cette action supprime { $original_count } originaux.

journal.window.home.originals.confirm.bulk.delete.third = rien d’autre n’est supprimé avec eux.

journal.window.home.originals.confirm.bulk.trash.third = ils restent dans la corbeille jusqu’à leur effacement, qui libère la place qu’ils occupent.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = cette action met { $original_count } originaux à la corbeille.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = tu peux les récupérer d’ici là.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
    [one] la corbeille les efface après { $retention_days } jour et libère alors la place qu’ils occupent.
    [many] la corbeille les efface après { $retention_days } de jours et libère alors la place qu’ils occupent.
   *[other] la corbeille les efface après { $retention_days } jours et libère alors la place qu’ils occupent.
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
    [one] le supprimer
    [many] les supprimer
   *[other] les supprimer
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
    [one] cette action supprime { $original_count } original du { $date_and_time }.
    [many] cette action supprime { $original_count } d’originaux du { $date_and_time }.
   *[other] cette action supprime { $original_count } originaux du { $date_and_time }.
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
    [one] supprimer cet original ?
    [many] supprimer ces originaux ?
   *[other] supprimer ces originaux ?
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
    [one] cette action supprime { $original_count } original du { $date_and_time } · { $stream_name }.
    [many] cette action supprime { $original_count } d’originaux du { $date_and_time } · { $stream_name }.
   *[other] cette action supprime { $original_count } originaux du { $date_and_time } · { $stream_name }.
}

journal.window.home.originals.confirm.delete.named.stream.fourth = cette action est irréversible.

journal.window.home.originals.confirm.delete.named.stream.second = ta sauvegarde contient une copie qu’il est impossible de vérifier ici.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
    [one] rien d’autre n’est supprimé avec lui.
    [many] rien d’autre n’est supprimé avec eux.
   *[other] rien d’autre n’est supprimé avec eux.
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
    [one] ta sauvegarde a copié l’original à supprimer hors de ton appareil.
    [many] ta sauvegarde a copié les originaux à supprimer hors de ton appareil.
   *[other] ta sauvegarde a copié les originaux à supprimer hors de ton appareil.
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
    [one] sa suppression est irréversible.
    [many] leur suppression est irréversible.
   *[other] leur suppression est irréversible.
}

journal.window.home.originals.confirm.mixed.summary = cette action supprime { $deleted_count } de ces originaux et en met { $trashed_count } à la corbeille. elle ne touche à rien d’autre.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
    [one] l’original mis à la corbeille y reste jusqu’à son effacement, qui libère la place qu’il occupe.
    [many] les originaux mis à la corbeille y restent jusqu’à leur effacement, qui libère la place qu’ils occupent.
   *[other] les originaux mis à la corbeille y restent jusqu’à leur effacement, qui libère la place qu’ils occupent.
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
   [one] l’original mis à la corbeille est effacé après { $days_quantity ->
        [one] { $retention_days } jour
        [many] { $retention_days } de jours
        *[other] { $retention_days } jours
     }, ce qui libère la place qu’il occupe.
   [many] les originaux mis à la corbeille sont effacés après { $days_quantity ->
        [one] { $retention_days } jour
        [many] { $retention_days } de jours
        *[other] { $retention_days } jours
     }, ce qui libère la place qu’ils occupent.
   *[other] les originaux mis à la corbeille sont effacés après { $days_quantity ->
        [one] { $retention_days } jour
        [many] { $retention_days } de jours
        *[other] { $retention_days } jours
     }, ce qui libère la place qu’ils occupent.
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
    [one] il reste dans la corbeille jusqu’à son effacement, qui libère la place qu’il occupe.
    [many] ils restent dans la corbeille jusqu’à leur effacement, qui libère la place qu’ils occupent.
   *[other] ils restent dans la corbeille jusqu’à leur effacement, qui libère la place qu’ils occupent.
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
    [one] cette action met { $original_count } original du { $date_and_time } à la corbeille.
    [many] cette action met { $original_count } d’originaux du { $date_and_time } à la corbeille.
   *[other] cette action met { $original_count } originaux du { $date_and_time } à la corbeille.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
    [one] cette action met { $original_count } original du { $date_and_time } · { $stream_name } à la corbeille.
    [many] cette action met { $original_count } d’originaux du { $date_and_time } · { $stream_name } à la corbeille.
   *[other] cette action met { $original_count } originaux du { $date_and_time } · { $stream_name } à la corbeille.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
    [one] tu peux le récupérer d’ici là.
    [many] tu peux les récupérer d’ici là.
   *[other] tu peux les récupérer d’ici là.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
   [one] la corbeille l’efface après { $days_quantity ->
        [one] { $retention_days } jour
        [many] { $retention_days } de jours
        *[other] { $retention_days } jours
     }, ce qui libère la place qu’il occupe.
   [many] la corbeille les efface après { $days_quantity ->
        [one] { $retention_days } jour
        [many] { $retention_days } de jours
        *[other] { $retention_days } jours
     }, ce qui libère la place qu’ils occupent.
   *[other] la corbeille les efface après { $days_quantity ->
        [one] { $retention_days } jour
        [many] { $retention_days } de jours
        *[other] { $retention_days } jours
     }, ce qui libère la place qu’ils occupent.
}

journal.window.home.originals.copy.bulk.clear = désélectionner

journal.window.home.originals.copy.bulk.delete = supprimer la sélection

journal.window.home.originals.copy.bulk.keep = conserver la sélection

journal.window.home.originals.copy.bulk.select.all = sélectionner cette page

journal.window.home.originals.copy.card.empty = rien n’attend ton intervention.

journal.window.home.originals.copy.card.heading = originaux en attente de ton intervention

journal.window.home.originals.copy.card.loading = chargement des originaux…

journal.window.home.originals.copy.card.subhead = originaux audio et vidéo marqués pour suppression et éléments laissés par une suppression inachevée. rien de ce qui est marqué ici n’est supprimé sans ton accord.

journal.window.home.originals.copy.card.support = demander de l’aide à l’assistance

journal.window.home.originals.copy.card.too.large = les détails de suppression de cet élément sont trop longs pour être examinés ici.

journal.window.home.originals.copy.card.unavailable = impossible de charger la liste.

journal.window.home.originals.copy.confirm.cancel = annuler

journal.window.home.originals.copy.confirm.go.trash = mettre à la corbeille

journal.window.home.originals.copy.confirm.recover.body = cette action termine toutes les suppressions interrompues. les originaux encore présents reviennent dans leur segment. les autres restent supprimés, et ceux que tes paramètres de conservation ont marqués sont dans la corbeille.

journal.window.home.originals.copy.confirm.recover.go = les terminer

journal.window.home.originals.copy.confirm.recover.heading = terminer les suppressions interrompues ?

journal.window.home.originals.copy.done.clause.halted = l’opération s’est arrêtée là.

journal.window.home.originals.copy.done.clause.nothing.deleted = rien n’a été supprimé.

journal.window.home.originals.copy.done.declined.failed = impossible de retirer cet élément de la liste. il y reste. rien n’a été supprimé.

journal.window.home.originals.copy.done.declined.unknown = rien n’a été supprimé. impossible de savoir si l’élément est toujours sur la liste.

journal.window.home.originals.copy.done.kept.offload = conservé pour l’instant. il reviendra après ta prochaine sauvegarde.

journal.window.home.originals.copy.done.kept.policy = conservé pour l’instant. il reviendra quand cette partie de la liste sera reconstruite.

journal.window.home.originals.copy.done.open.trash = ouvrir la corbeille

journal.window.home.originals.copy.done.recover.failed = impossible de les terminer. ce qui reste est toujours là.

journal.window.home.originals.copy.done.recover.unknown = l’opération s’est arrêtée avant que le résultat puisse être confirmé. impossible de savoir ce qui a abouti.

journal.window.home.originals.copy.done.recovered = les suppressions interrompues sont terminées.

journal.window.home.originals.copy.done.recovered.leftover = certaines suppressions sont terminées. au moins une suppression interrompue reste en attente.

journal.window.home.originals.copy.done.recovered.none = il ne restait rien à terminer.

journal.window.home.originals.copy.done.unknown = la suppression s’est arrêtée avant que le résultat puisse être confirmé. impossible de savoir ce qui a été supprimé.

journal.window.home.originals.copy.failed.badge = inachevé

journal.window.home.originals.copy.failed.body = une suppression que tu as lancée s’est interrompue. la terminer remet en place les originaux qui n’avaient pas encore été supprimés. les autres restent supprimés.

journal.window.home.originals.copy.failed.finish = terminer la suppression

journal.window.home.originals.copy.operation.completed = suppression terminée.

journal.window.home.originals.copy.operation.held = la suppression n’est pas entièrement terminée.

journal.window.home.originals.copy.operation.record.unavailable = le relevé de suppression est indisponible.

journal.window.home.originals.copy.operation.refused = la suppression n’a pas démarré.

journal.window.home.originals.copy.operation.running = suppression en cours.

journal.window.home.originals.copy.operation.stop = arrêter la suppression

journal.window.home.originals.copy.operation.stop.pending = demande d’arrêt en cours.

journal.window.home.originals.copy.operation.stopping = arrêt demandé. l’opération doit se terminer.

journal.window.home.originals.copy.operation.submitting = envoi de ta demande de suppression.

journal.window.home.originals.copy.operation.unavailable = impossible de vérifier le résultat actuel.

journal.window.home.originals.copy.operation.unknown = impossible de savoir ce qui a été supprimé.

journal.window.home.originals.copy.page.selection = la sélection concerne cette page et se réinitialise quand tu changes de page.

journal.window.home.originals.copy.row.delete = supprimer les originaux

journal.window.home.originals.copy.row.keep = conserver pour l’instant

journal.window.home.originals.heading.count = { $quantity ->
    [one] originaux · { $count } élément
    [many] originaux · { $count } d’éléments
   *[other] originaux · { $count } éléments
}

journal.window.home.originals.page.item.range = éléments { $first_item } à { $last_item } sur { $total_items }

journal.window.home.originals.receipt.deleted = { $quantity ->
    [one] { $original_count } original supprimé.
    [many] { $original_count } d’originaux supprimés.
   *[other] { $original_count } originaux supprimés.
}

journal.window.home.originals.receipt.kept = { $quantity ->
    [one] { $original_count } conservé pour l’instant.
    [many] { $original_count } conservés pour l’instant.
   *[other] { $original_count } conservés pour l’instant.
}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
    [one] { $original_count } original mis à la corbeille.
    [many] { $original_count } d’originaux mis à la corbeille.
   *[other] { $original_count } originaux mis à la corbeille.
}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
    [one] impossible de le supprimer. rien n’a été supprimé.
    [many] impossible de les supprimer. rien n’a été supprimé.
   *[other] impossible de les supprimer. rien n’a été supprimé.
}

journal.window.home.originals.receipt.not.kept = { $quantity ->
    [one] impossible de retirer { $remaining_count } autre élément de la liste. il y reste.
    [many] impossible de retirer { $remaining_count } d’autres éléments de la liste. ils y restent.
   *[other] impossible de retirer { $remaining_count } autres éléments de la liste. ils y restent.
}

journal.window.home.originals.receipt.not.removed = { $quantity ->
    [one] impossible de supprimer { $remaining_count } autre élément.
    [many] impossible de supprimer { $remaining_count } d’autres éléments.
   *[other] impossible de supprimer { $remaining_count } autres éléments.
}

journal.window.home.originals.receipt.refused.named = { $original_name } : { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
    [one] il sera effacé le { $erase_day }, et la place qu’il occupe sera libérée. tu peux l’effacer plus tôt depuis la corbeille.
    [many] ils seront effacés le { $erase_day }, et la place qu’ils occupent sera libérée. tu peux les effacer plus tôt depuis la corbeille.
   *[other] ils seront effacés le { $erase_day }, et la place qu’ils occupent sera libérée. tu peux les effacer plus tôt depuis la corbeille.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    [one] la place qu’il occupe sera libérée quand il sera effacé de la corbeille.
    [many] la place qu’ils occupent sera libérée quand ils seront effacés de la corbeille.
   *[other] la place qu’ils occupent sera libérée quand ils seront effacés de la corbeille.
}

journal.window.home.originals.review.unfinished = examiner les originaux · les suppressions inachevées sont à vérifier

journal.window.home.originals.row.contents.count = { $quantity ->
    [one] { $original_count } original · { $size }
    [many] { $original_count } d’originaux · { $size }
   *[other] { $original_count } originaux · { $size }
}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
    [one] ta sauvegarde a copié { $original_count } original hors de ton appareil.
    [many] ta sauvegarde a copié { $original_count } d’originaux hors de ton appareil.
   *[other] ta sauvegarde a copié { $original_count } originaux hors de ton appareil.
}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
    [one] impossible de vérifier qu’il est toujours là.
    [many] impossible de vérifier qu’ils sont toujours là.
   *[other] impossible de vérifier qu’ils sont toujours là.
}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
    [one] { $original_count } original marqué par tes paramètres de conservation.
    [many] { $original_count } d’originaux marqués par tes paramètres de conservation.
   *[other] { $original_count } originaux marqués par tes paramètres de conservation.
}

journal.window.home.originals.row.marked.by.retention.detail = cette partie de la liste est reconstruite chaque jour.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
    [one] rien d’autre ne part avec lui.
    [many] rien d’autre ne part avec eux.
   *[other] rien d’autre ne part avec eux.
}

journal.window.home.originals.selection.label = { $checkbox } sélectionner cet élément

journal.window.home.response.briefing.invalid = Réponse du résumé mal formée

journal.window.home.response.pulse.failed = Impossible de charger le pouls

journal.window.home.response.pulse.invalid = Réponse du pouls mal formée

journal.window.home.response.yesterday.failed = impossible de charger la journée d’hier.

journal.window.home.section.heading.connections = connexions

journal.window.home.section.heading.getting.started = premiers pas

journal.window.home.section.heading.next = suivant

journal.window.home.section.heading.your.week = ta semaine

journal.window.home.security.device = il manque un correctif de sécurité à l’app solstone sur{ $slot1 }{ $device }.{ $slot2 }mets-la à jour vers la version{ $slot3 }{ $version }{ $slot4 }ou une version ultérieure.

journal.window.home.security.journal = il manque un correctif de sécurité à ton journal. mets-le à jour vers la version{ $slot1 }{ $version }{ $slot2 }ou une version ultérieure.

journal.window.home.security.unnamed.device = il manque un correctif de sécurité à l’app solstone sur l’un de tes appareils. mets-la à jour vers la version { $version } ou une version ultérieure.

journal.window.home.setup.action.choose = choisir →

journal.window.home.setup.action.finish = terminer →

journal.window.home.setup.agent.choose.connector = dans{ $slot1 }{ $agent }, choisis

journal.window.home.setup.agent.description = autorise{ $slot1 }{ $agent }{ $slot2 }ou un autre agent à lire ton journal.

journal.window.home.setup.phone.download = télécharge solstone sur ton téléphone à l’adresse{ $slot1 }{ $site }, puis associe-le à ton journal.

journal.window.home.setup.speech.package.repair = répare ou réinstalle l’app journal, puis redémarre ton journal.

journal.window.home.shape.duplicates.count = { $quantity ->
    [one] { $count } doublon possible
    [many] { $count } de doublons possibles
   *[other] { $count } doublons possibles
}

journal.window.home.shape.heading = à affiner

journal.window.home.shape.originals.count = { $quantity ->
    [one] { $count } original à examiner
    [many] { $count } d’originaux à examiner
   *[other] { $count } originaux à examiner
}

journal.window.home.shape.suggestions.count = { $quantity ->
    [one] { $count } suggestion à examiner
    [many] { $count } de suggestions à examiner
   *[other] { $count } suggestions à examiner
}

journal.window.home.shape.voice.candidate = vérifier si c’est ta voix

journal.window.home.shape.voice.teach = apprendre au journal à reconnaître ta voix

journal.window.home.status.backup.attention = la sauvegarde chiffrée demande ton attention.

journal.window.home.status.backup.auth.failed = la clé de sauvegarde n’a pas pu ouvrir le stockage de ta sauvegarde. vérifie la sauvegarde dans la page d’état.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · en attente du premier envoi

journal.window.home.status.device.quiet = { $device } · sans ajout depuis { $age }

journal.window.home.status.device.turned.away = { $device } · envois refusés

journal.window.home.status.devices.none = aucun appareil n’est encore associé.

journal.window.home.status.devices.pair = associer un appareil

journal.window.home.status.headline.quiet = rien de nouveau pour l’instant

journal.window.home.status.headline.ready.empty = ton journal est prêt

journal.window.home.status.headline.uncertain = impossible de tout confirmer pour l’instant

journal.window.home.status.import.action = vérifier et confirmer

journal.window.home.status.import.more.count = { $quantity ->
    [one] { $count } autre importation
    [many] { $count } d’autres importations
   *[other] { $count } autres importations
}

journal.window.home.status.import.ready = { $source } · à vérifier

journal.window.home.status.import.swept.note = ton journal retire la copie en attente une heure après son arrivée.

journal.window.home.status.import.waiting.note = à vérifier avant de commencer.

journal.window.home.status.search.attention = la recherche demande ton attention.

journal.window.home.status.service.restarting = { $service } s’arrête et redémarre sans cesse.

journal.window.home.status.service.stopped = { $service } s’est arrêté et n’a pas redémarré de lui-même.

journal.window.home.status.transcripts.today = voir les transcriptions d’aujourd’hui

journal.window.home.text.backup.status.is.unavailable = l’état de la sauvegarde est indisponible.

journal.window.home.text.no.time.measured = aucune durée mesurée

journal.window.home.text.originals.the.list.couldn.t.be = originaux · impossible de charger la liste.

journal.window.home.text.queued.work.status.is.unavailable = l’état des tâches en file d’attente est indisponible.

journal.window.home.text.service.status.is.unavailable = l’état du service est indisponible.

journal.window.home.text.the.backup.key.couldn.t.open = ta clé n’a pas pu ouvrir le stockage de ta sauvegarde. vérifie la sauvegarde dans l’état du système.

journal.window.home.time.ago.day = { $quantity ->
    [one] il y a { $count } jour
    [many] il y a { $count } de jours
    *[other] il y a { $count } jours
    }

journal.window.home.time.ago.hour = { $quantity ->
    [one] il y a { $count } heure
    [many] il y a { $count } d’heures
    *[other] il y a { $count } heures
    }

journal.window.home.time.ago.minute = { $quantity ->
    [one] il y a { $count } minute
    [many] il y a { $count } de minutes
    *[other] il y a { $count } minutes
    }

journal.window.home.time.ago.month = { $quantity ->
    [one] il y a { $count } mois
    [many] il y a { $count } de mois
    *[other] il y a { $count } mois
    }

journal.window.home.time.ago.second = { $quantity ->
    [one] il y a { $count } seconde
    [many] il y a { $count } de secondes
    *[other] il y a { $count } secondes
    }

journal.window.home.time.ago.week = { $quantity ->
    [one] il y a { $count } semaine
    [many] il y a { $count } de semaines
    *[other] il y a { $count } semaines
    }

journal.window.home.today.activity.count = { $quantity ->
    [one] { $activity_count } activité
    [many] { $activity_count } d’activités
   *[other] { $activity_count } activités
}

journal.window.home.today.activity.preview.count = { $quantity ->
    [one] { $preview_count } sur { $activity_count } activité
    [many] { $preview_count } sur { $activity_count } d’activités
   *[other] { $preview_count } sur { $activity_count } activités
}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
    [one] { $hours } h { $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
        *[other] { $minutes } min
    }
    [many] { $hours } h { $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
        *[other] { $minutes } min
    }
    *[other] { $hours } h { $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
        *[other] { $minutes } min
    }
}

journal.window.home.today.duration.hour.count = { $quantity ->
    [one] { $hours } h
    [many] { $hours } h
   *[other] { $hours } h
}

journal.window.home.today.duration.minute.count = { $quantity ->
    [one] { $minutes } min
    [many] { $minutes } min
   *[other] { $minutes } min
}

journal.window.home.today.experiences.note = les expériences d’aujourd’hui sont regroupées en fin de journée.

journal.window.home.today.facets.measured.count = { $quantity ->
    [one] temps par facette · mesure pour { $measured_count } sur { $activity_count } activité
    [many] temps par facette · mesure pour { $measured_count } sur { $activity_count } d’activités
   *[other] temps par facette · mesure pour { $measured_count } sur { $activity_count } activités
}

journal.window.home.visible.text.add.your.phone = ajouter ton téléphone

journal.window.home.visible.text.and.authenticate = et identifie-toi.

journal.window.home.visible.text.choose.another.way.when.you.re = choisis une autre option quand tu le souhaites. ton journal garde tout d’ici là.

journal.window.home.visible.text.connect.an.agent = connecter un agent

journal.window.home.visible.text.connections.are.unavailable.right.now = les connexions sont indisponibles pour l’instant.

journal.window.home.visible.text.connections.found.in.your.journal = connexions trouvées dans ton journal

journal.window.home.visible.text.couldn.t.be.written.out = n’a pas pu être transcrit.

journal.window.home.visible.text.downloading.the.local.model = téléchargement du modèle local

journal.window.home.visible.text.downloading.the.speech.model = téléchargement du modèle de reconnaissance vocale

journal.window.home.visible.text.from = de

journal.window.home.visible.text.from.your.devices.and.apps = depuis tes appareils et tes apps

journal.window.home.visible.text.hasn.t.been.written.out.yet = n’a pas encore été transcrit.

journal.window.home.visible.text.it.appears.here.as.text = le texte s’affiche ici.

journal.window.home.visible.text.leave.out.of.this.week = exclure de cette semaine

journal.window.home.visible.text.left.out.of.this.week = hors de cette semaine ·

journal.window.home.visible.text.loading.your.week = chargement de ta semaine…

journal.window.home.visible.text.next = suivant

journal.window.home.visible.text.no.direct.connections.yet = aucune connexion directe pour l’instant.

journal.window.home.visible.text.no.named.connections.yet = aucune connexion nommée pour l’instant.

journal.window.home.visible.text.no.recent.activity.yet.today = aucune activité récente aujourd’hui pour l’instant.

journal.window.home.visible.text.no.speech.was.found.in.the = aucune parole détectée dans le segment de

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = rien de la journée d’hier à résumer.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = rien de la journée d’hier n’a été résumé.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = aucun contenu sonore n’est encore arrivé dans ton journal. active le microphone dans l’app solstone pour essayer.

journal.window.home.visible.text.often.around.events.only = souvent au même endroit, d’après les événements seuls

journal.window.home.visible.text.on.your.calendar.only = uniquement dans ton calendrier

journal.window.home.visible.text.on.your.journal.s.computer.run = sur l’ordinateur de ton journal, lance :

journal.window.home.visible.text.only.this.week.changes.the.memory = seule cette semaine change. le souvenir reste dans ton journal.

journal.window.home.visible.text.opens.where.it.came.from.so = ouvre la source pour que tu puisses vérifier.

journal.window.home.visible.text.previous = précédent

journal.window.home.visible.text.say.a.sentence.out.loud = prononce une phrase à voix haute

journal.window.home.visible.text.some.source.material.was.unavailable = certaines sources étaient indisponibles :

journal.window.home.visible.text.speech.from = les paroles de

journal.window.home.visible.text.the.local.model.didn.t.finish = le téléchargement du modèle local ne s’est pas terminé.

journal.window.home.visible.text.the.segment.from = le segment de

journal.window.home.visible.text.the.speech.model.didn.t.finish = le modèle de reconnaissance vocale n’a pas fini de se télécharger.

journal.window.home.visible.text.then.type = puis saisis

journal.window.home.visible.text.this.isn.t.right = ce n’est pas correct

journal.window.home.visible.text.try.again = réessayer

journal.window.home.visible.text.waiting.for.the.next.segment.this = en attente du prochain segment. cela peut prendre quelques minutes.

journal.window.home.visible.text.was.written.out = ont été transcrites.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = le périmètre de ce résumé n’a pas été enregistré avec lui.

journal.window.home.visible.text.yesterday.is.being.written.up = rédaction du résumé d’hier…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = ton journal garde tout jusqu’à ce que tu le fasses.

journal.window.home.vitals.last.check.timestamp = dernière vérification : { $checked_at }.

journal.window.home.vitals.last.known = dernier état connu :{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = dernier contact avec ton journal : { $last_reached_at }

journal.window.home.week.card.empty = rien de cette semaine ne s’affiche.

journal.window.home.week.card.first.choose = ta première semaine arrive dès que tu choisis où se fait la réflexion.

journal.window.home.week.card.first.due.friday = ta première semaine arrive vendredi.

journal.window.home.week.card.first.due.monday = ta première semaine arrive lundi.

journal.window.home.week.card.first.due.saturday = ta première semaine arrive samedi.

journal.window.home.week.card.first.due.sunday = ta première semaine arrive dimanche.

journal.window.home.week.card.first.due.thursday = ta première semaine arrive jeudi.

journal.window.home.week.card.first.due.tuesday = ta première semaine arrive mardi.

journal.window.home.week.card.first.due.wednesday = ta première semaine arrive mercredi.

journal.window.home.week.card.next.choose = ta prochaine semaine arrive dès que tu choisis où se fait la réflexion.

journal.window.home.week.card.next.due.friday = ta prochaine semaine arrive vendredi.

journal.window.home.week.card.next.due.monday = ta prochaine semaine arrive lundi.

journal.window.home.week.card.next.due.saturday = ta prochaine semaine arrive samedi.

journal.window.home.week.card.next.due.sunday = ta prochaine semaine arrive dimanche.

journal.window.home.week.card.next.due.thursday = ta prochaine semaine arrive jeudi.

journal.window.home.week.card.next.due.tuesday = ta prochaine semaine arrive mardi.

journal.window.home.week.card.next.due.wednesday = ta prochaine semaine arrive mercredi.

journal.window.home.week.card.unchecked = impossible de vérifier ta semaine.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, dans ton journal, aucun souvenir sur cette page

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, un souvenir de ce jour

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, pas prêt à temps

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, rien dans ton journal

journal.window.home.week.cell.accessible.unknown = { $weekday }{ $legacy_space }{ $day }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, lecture impossible

journal.window.home.week.cell.left.out = dans ton journal, aucun souvenir sur cette page

journal.window.home.week.cell.memory = un souvenir de ce jour

journal.window.home.week.cell.not.ready = pas prêt à temps

journal.window.home.week.cell.nothing.shared = rien dans ton journal

journal.window.home.week.cell.unreadable = lecture impossible

journal.window.home.week.day.activities.summary = { $quantity ->
    [one] activité de ce jour ({ $count })
    [many] activités de ce jour ({ $count })
   *[other] activités de ce jour ({ $count })
}

journal.window.home.week.day.long.friday = vendredi

journal.window.home.week.day.long.monday = lundi

journal.window.home.week.day.long.saturday = samedi

journal.window.home.week.day.long.sunday = dimanche

journal.window.home.week.day.long.thursday = jeudi

journal.window.home.week.day.long.tuesday = mardi

journal.window.home.week.day.long.wednesday = mercredi

journal.window.home.week.day.open.activities = ouvrir dans les activités

journal.window.home.week.day.short.fri = ven.

journal.window.home.week.day.short.mon = lun.

journal.window.home.week.day.short.sat = sam.

journal.window.home.week.day.short.sun = dim.

journal.window.home.week.day.short.thu = jeu.

journal.window.home.week.day.short.tue = mar.

journal.window.home.week.day.short.wed = mer.

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.conjunction = { $leading }{ $slot1 }et{ $slot2 }{ $last }

journal.window.home.week.days.from = pour{ $slot1 }{ $days }.

journal.window.home.week.days.heading = jour par jour

journal.window.home.week.days.unreadable = impossible de lire certaines données{ $slot1 }de{ $slot2 }{ $days }.

journal.window.home.week.days.unready = { $quantity ->
    [one] { $days } n’était pas prêt à temps.
    [many] { $days } n’étaient pas prêts à temps.
   *[other] { $days } n’étaient pas prêts à temps.
}

journal.window.home.week.end = voilà pour la semaine.

journal.window.home.week.intro.empty = rien de cette semaine ne figure sur cette page.

journal.window.home.week.intro.memories = { $quantity ->
    [one] ta semaine, un souvenir d’un jour.
    [many] ta semaine, un souvenir pour chacun des { $count } jours.
   *[other] ta semaine, un souvenir pour chacun des { $count } jours.
}

journal.window.home.week.leave.out.apply.failed = impossible d’exclure ce souvenir. rien n’a changé.

journal.window.home.week.leave.out.undo.failed = impossible de remettre ce souvenir. rien n’a changé.

journal.window.home.week.left.out.unreadable = impossible de vérifier les souvenirs que tu as exclus. tout s’affiche.

journal.window.home.week.load.failed = impossible de charger cette semaine. recharge pour réessayer.

journal.window.home.week.menu.accessible.name = plus d’options pour{ $slot1 }{ $day }

journal.window.home.week.month.april = avril

journal.window.home.week.month.august = août

journal.window.home.week.month.december = décembre

journal.window.home.week.month.february = février

journal.window.home.week.month.january = janvier

journal.window.home.week.month.july = juillet

journal.window.home.week.month.june = juin

journal.window.home.week.month.march = mars

journal.window.home.week.month.may = mai

journal.window.home.week.month.november = novembre

journal.window.home.week.month.october = octobre

journal.window.home.week.month.september = septembre

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.peek.briefing = extrait du résumé quotidien du{ $slot1 }{ $day }

journal.window.home.week.peek.moment = ouvrir ce moment →

journal.window.home.week.peek.thinking = ouvrir dans la réflexion →

journal.window.home.week.said.heading = tes paroles

journal.window.home.week.said.leave.out.scope = seule cette semaine change. tes paroles restent dans ton journal.

journal.window.home.week.said.open = ouvrir le passage où tu l’as dit →

journal.window.home.week.said.unreadable = impossible de lire la liste "tes paroles".

journal.window.home.week.source.link = source

journal.window.home.week.title.current = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.week.title.with.year = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = impossible de lire{ $slot3 }la semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }.

journal.window.home.week.unreadable.with.year = impossible de lire la semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }.

journal.window.home.welcome.first.week.framing = la plupart des éléments que ton journal garde deviennent utiles au bout d’environ une semaine, quand il contient assez de journées pour faire ressortir des tendances. voici ce qui se passe déjà :

journal.window.home.window.explanation.analysis.will.be.available.after.the = l’analyse sera disponible après le prochain cycle de traitement.

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = l’état de la sauvegarde est indisponible pour l’instant.

journal.window.home.window.explanation.choose.where.the.thinking.happens = choisir où se fait la réflexion

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = impossible de remettre ce souvenir. rien n’a changé.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = impossible d’exclure ce souvenir. rien n’a changé.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = impossible d’actualiser le récit. dernier état connu affiché.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = impossible d’actualiser l’état du service. dernier état connu affiché.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = terminer la configuration du traitement confidentiel

journal.window.home.window.explanation.finish.setting.up.local.thinking = terminer la configuration de la réflexion locale

journal.window.home.window.explanation.finish.setting.up.your.own.model = terminer la configuration de ton propre modèle

journal.window.home.window.explanation.no.narrative.yet.one.will.appear = aucun récit pour l’instant. il apparaîtra une fois que du contenu audio sera arrivé dans ton journal.

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = l’état des tâches en attente est indisponible pour l’instant.

journal.window.home.window.explanation.reload.to.try.again = recharge pour réessayer.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = l’état du service est indisponible pour l’instant.

journal.window.home.window.explanation.this.is.where.your.day.comes = c’est ici que ta journée prend forme : ce qui s’est passé, le récit de ces moments, et les personnes et les éléments qui y ont pris part. les sections apparaissent à mesure que ce que tu partages avec l’app solstone arrive dans ton journal.

journal.window.home.window.explanation.time.in.each.facet = temps par facette

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = le résumé d’hier s’affichera ici une fois le traitement confidentiel configuré.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = le résumé d’hier s’affichera ici une fois la réflexion locale configurée.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = le résumé d’hier s’affichera ici dès que tu auras choisi où se fait la réflexion.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = le résumé d’hier s’affichera ici une fois ton propre modèle configuré.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = le résumé d’hier s’affiche ici le lendemain matin de l’arrivée des premières données dans ton journal.

journal.window.home.window.explanation.your.first.day.shows.here.by = ta première journée s’affiche ici au plus tard à 10 h, après la première nuit de ton journal.

journal.window.home.window.explanation.your.journal.s.computer.can.t = l’ordinateur de ton journal ne peut pas exécuter la réflexion locale

journal.window.home.yesterday.activities.heading = activités

journal.window.home.yesterday.experiences.heading = expériences

journal.window.loading.activities = chargement des activités…

journal.window.loading.agents = chargement des agents…

journal.window.loading.backup = chargement de la sauvegarde…

journal.window.loading.day = chargement de la journée…

journal.window.loading.entities = chargement des entités…

journal.window.loading.facets = chargement des facettes…

journal.window.loading.health = chargement de l’état du système…

journal.window.loading.home = chargement de ta journée…

journal.window.loading.import = chargement des importations…

journal.window.loading.map = chargement de la carte…

journal.window.loading.more = chargement des autres options…

journal.window.loading.network = chargement des appareils en cours…

journal.window.loading.profile = chargement du profil…

journal.window.loading.records = chargement des éléments…

journal.window.loading.search = chargement de la recherche…

journal.window.loading.settings = chargement des paramètres…

journal.window.loading.sources = chargement des sources…

journal.window.loading.speakers = chargement des intervenants…

journal.window.loading.stats = chargement des statistiques…

journal.window.loading.status = chargement de l’état…

journal.window.loading.support = chargement de l’assistance…

journal.window.loading.thinking = chargement des paramètres de réflexion…

journal.window.loading.transcripts = chargement des transcriptions…

journal.window.loading.year = chargement de l’année…

journal.window.more.agents.count = { $quantity ->
    [one] { $count } agent connecté
    [many] { $count } d’agents connectés
   *[other] { $count } agents connectés
}

journal.window.more.coverage.since = depuis{ $slot1 }{ $date }

journal.window.more.entities.count = { $quantity ->
    [one] { $count } entité conservée
    [many] { $count } d’entités conservées
   *[other] { $count } entités conservées
}

journal.window.more.field.label.filter.views = filtrer les vues

journal.window.more.field.placeholder.type.to.filter.views = saisis du texte pour filtrer les vues

journal.window.more.group.runs = fonctionnement du journal

journal.window.more.group.shape = ce que tu peux affiner

journal.window.more.imports.count = { $quantity ->
    [one] { $count } importation
    [many] { $count } d’importations
   *[other] { $count } importations
}

journal.window.more.page.heading.more = plus

journal.window.more.pin.action.pin = { $view ->
        [agents] épingler les agents dans la barre latérale
        [activities] épingler les activités dans la barre latérale
        [backup] épingler la sauvegarde dans la barre latérale
        [body] épingler le corps dans la barre latérale
        [curation] épingler les suggestions dans la barre latérale
        [entities] épingler les entités dans la barre latérale
        [health] épingler l’état du système dans la barre latérale
        [home] épingler l’accueil dans la barre latérale
        [import] épingler l’importation dans la barre latérale
        [map] épingler la carte dans la barre latérale
        [more] épingler plus dans la barre latérale
        [network] épingler le réseau dans la barre latérale
        [search] épingler la recherche dans la barre latérale
        [settings] épingler les paramètres dans la barre latérale
        [sources] épingler les sources dans la barre latérale
        [speakers] épingler les intervenants dans la barre latérale
        [stats] épingler les statistiques dans la barre latérale
        [support] épingler l’assistance dans la barre latérale
        [thinking] épingler la réflexion dans la barre latérale
        [transcripts] épingler les transcriptions dans la barre latérale
        [year] épingler l’année dans la barre latérale
       *[other] épingler { $view_name } dans la barre latérale
    }

journal.window.more.pin.action.unpin = { $view ->
        [agents] désépingler les agents de la barre latérale
        [activities] désépingler les activités de la barre latérale
        [backup] désépingler la sauvegarde de la barre latérale
        [body] désépingler le corps de la barre latérale
        [curation] désépingler les suggestions de la barre latérale
        [entities] désépingler les entités de la barre latérale
        [health] désépingler l’état du système de la barre latérale
        [home] désépingler l’accueil de la barre latérale
        [import] désépingler l’importation de la barre latérale
        [map] désépingler la carte de la barre latérale
        [more] désépingler plus de la barre latérale
        [network] désépingler le réseau de la barre latérale
        [search] désépingler la recherche de la barre latérale
        [settings] désépingler les paramètres de la barre latérale
        [sources] désépingler les sources de la barre latérale
        [speakers] désépingler les intervenants de la barre latérale
        [stats] désépingler les statistiques de la barre latérale
        [support] désépingler l’assistance de la barre latérale
        [thinking] désépingler la réflexion de la barre latérale
        [transcripts] désépingler les transcriptions de la barre latérale
        [year] désépingler l’année de la barre latérale
       *[other] désépingler { $view_name } de la barre latérale
    }

journal.window.more.pin.status.action.pin = { $view ->
        [agents] épingler les agents dans la barre latérale
        [activities] épingler les activités dans la barre latérale
        [backup] épingler la sauvegarde dans la barre latérale
        [body] épingler le corps dans la barre latérale
        [curation] épingler les suggestions dans la barre latérale
        [entities] épingler les entités dans la barre latérale
        [health] épingler l’état dans la barre latérale
        [home] épingler l’accueil dans la barre latérale
        [import] épingler l’importation dans la barre latérale
        [map] épingler la carte dans la barre latérale
        [more] épingler plus dans la barre latérale
        [network] épingler le réseau dans la barre latérale
        [search] épingler la recherche dans la barre latérale
        [settings] épingler les paramètres dans la barre latérale
        [sources] épingler les sources dans la barre latérale
        [speakers] épingler les intervenants dans la barre latérale
        [stats] épingler les statistiques dans la barre latérale
        [support] épingler l’assistance dans la barre latérale
        [thinking] épingler la réflexion dans la barre latérale
        [transcripts] épingler les transcriptions dans la barre latérale
        [year] épingler l’année dans la barre latérale
       *[other] épingler { $view_name } dans la barre latérale
    }

journal.window.more.pin.status.action.unpin = { $view ->
        [agents] désépingler les agents de la barre latérale
        [activities] désépingler les activités de la barre latérale
        [backup] désépingler la sauvegarde de la barre latérale
        [body] désépingler le corps de la barre latérale
        [curation] désépingler les suggestions de la barre latérale
        [entities] désépingler les entités de la barre latérale
        [health] désépingler l’état de la barre latérale
        [home] désépingler l’accueil de la barre latérale
        [import] désépingler l’importation de la barre latérale
        [map] désépingler la carte de la barre latérale
        [more] désépingler plus de la barre latérale
        [network] désépingler le réseau de la barre latérale
        [search] désépingler la recherche de la barre latérale
        [settings] désépingler les paramètres de la barre latérale
        [sources] désépingler les sources de la barre latérale
        [speakers] désépingler les intervenants de la barre latérale
        [stats] désépingler les statistiques de la barre latérale
        [support] désépingler l’assistance de la barre latérale
        [thinking] désépingler la réflexion de la barre latérale
        [transcripts] désépingler les transcriptions de la barre latérale
        [year] désépingler l’année de la barre latérale
       *[other] désépingler { $view_name } de la barre latérale
    }

journal.window.more.review.count = { $quantity ->
    [one] { $count } à vérifier
    [many] { $count } à vérifier
   *[other] { $count } à vérifier
    }

journal.window.more.suggestions.pending = { $count }{ $slot1 }à vérifier

journal.window.more.text.no.devices.yet = aucun appareil pour l’instant

journal.window.more.text.none.yet = rien pour l’instant

journal.window.more.text.not.set.up.yet = pas encore configuré

journal.window.more.text.nothing.to.review = rien à vérifier

journal.window.more.text.nothing.yet = rien pour l’instant

journal.window.more.tooltip.always.in.the.side.rail = toujours dans la barre latérale

journal.window.more.visible.text.couldn.t.save.that.try.again = impossible d’enregistrer. réessaie.

journal.window.more.visible.text.every.view.your.journal.has.what = toutes les vues de ton journal, ce qu’elles affichent et d’où vient leur contenu.

journal.window.more.visible.text.no.views.match.that = aucune vue ne correspond.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = corriger et organiser ce qu’il garde

journal.window.more.window.explanation.set.it.up.and.keep.it = le configurer et veiller à son fonctionnement

journal.window.more.window.explanation.what.your.journal.keeps = ce que ton journal garde

journal.window.more.window.explanation.your.days.as.your.journal.holds = tes journées, telles que ton journal les garde

journal.window.pin.offer.action.pin = { $view ->
        [body] épingler le corps
        [map] épingler la carte
        [speakers] épingler les intervenants
       *[other] épingler { $view_name }
    }

journal.window.pin.offer.body.text = ton journal contient maintenant des entrées dans le corps.

journal.window.pin.offer.experiences.text = ton journal contient maintenant des expériences.

journal.window.pin.offer.import.apple.text = ton export Apple Health a ajouté des entrées dans le corps.

journal.window.pin.offer.import.strava.text = ton export Strava a ajouté des entrées dans le corps.

journal.window.pin.offer.map.location.text = ton journal affiche maintenant des données de localisation sur la carte.

journal.window.pin.offer.map.text = ton journal affiche maintenant des lieux sur la carte.

journal.window.pin.offer.not.now = pas maintenant

journal.window.pin.offer.open.body = ouvrir le corps

journal.window.pin.offer.pinned = { $view ->
        [body] le corps est épinglé.
        [map] la carte est épinglée.
        [speakers] les intervenants sont épinglés.
       *[other] épinglage effectué : { $view_name }.
    }

journal.window.pin.offer.speakers.named.text = ton journal contient maintenant des voix dans la page des intervenants.

journal.window.pin.offer.speakers.text = ton journal contient maintenant des voix à nommer dans la page des intervenants.

journal.window.pin.offer.undo = annuler

journal.window.search.agent.action = action

journal.window.search.agent.activity = activité

journal.window.search.agent.audio = audio

journal.window.search.agent.audio.transcript = transcription audio

journal.window.search.agent.body = corps

journal.window.search.agent.brief = résumé

journal.window.search.agent.browser = navigateur

journal.window.search.agent.calendar = calendrier

journal.window.search.agent.conversation.transcript = transcription de conversation

journal.window.search.agent.describe = description

journal.window.search.agent.desktop.activity = activité du bureau

journal.window.search.agent.document.transcript = transcription de document

journal.window.search.agent.documents = documents

journal.window.search.agent.entity.attached = entité associée

journal.window.search.agent.entity.detected = entité détectée

journal.window.search.agent.event = événement

journal.window.search.agent.event.transcript = transcription d’événement

journal.window.search.agent.flow = déroulement

journal.window.search.agent.granola = granola

journal.window.search.agent.image.transcript = transcription d’image

journal.window.search.agent.import = importation

journal.window.search.agent.imported = importé

journal.window.search.agent.location = localisation

journal.window.search.agent.memory = souvenir

journal.window.search.agent.morning.briefing = résumé du matin

journal.window.search.agent.note.transcript = transcription de note

journal.window.search.agent.objects = objets

journal.window.search.agent.observation = observation

journal.window.search.agent.possible.names = noms possibles

journal.window.search.agent.protected.video = vidéo protégée

journal.window.search.agent.pulse = pouls

journal.window.search.agent.reflection = réflexion

journal.window.search.agent.screen = écran

journal.window.search.agent.screen.text = texte à l’écran

journal.window.search.agent.screenshot.transcript = transcription de capture d’écran

journal.window.search.agent.sense = sense

journal.window.search.agent.session.review = examen de session

journal.window.search.agent.story = récit

journal.window.search.agent.topics = sujets

journal.window.search.banner.absent = ton journal n’a pas encore créé son index de recherche.

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
    [one] ton journal n’a pas encore créé son index de recherche ({ $waiting } entrée en attente).
    [many] ton journal n’a pas encore créé son index de recherche ({ $waiting } d’entrées en attente).
   *[other] ton journal n’a pas encore créé son index de recherche ({ $waiting } entrées en attente).
}

journal.window.search.banner.behind = la recherche n’est pas encore à jour avec ton journal. certains résultats peuvent être obsolètes.

journal.window.search.banner.behind.changes = { $changes_quantity ->
    [one] la recherche intègre { $changes } modification. certains résultats peuvent encore être obsolètes.
    [many] la recherche intègre { $changes } de modifications. certains résultats peuvent encore être obsolètes.
   *[other] la recherche intègre { $changes } modifications. certains résultats peuvent encore être obsolètes.
}

journal.window.search.banner.build.action = créer l’index de recherche

journal.window.search.banner.failing = l’index de recherche rencontre un problème. les résultats peuvent être incomplets ou indisponibles.

journal.window.search.banner.open.status = ouvrir la page d’état

journal.window.search.banner.rebuilding = création de l’index de recherche…

journal.window.search.banner.rebuilding.progress = création de l’index de recherche… ({ $indexed } entrées indexées sur { $discovered })

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
    [one] création de l’index de recherche… ({ $waiting } entrée en attente)
    [many] création de l’index de recherche… ({ $waiting } d’entrées en attente)
   *[other] création de l’index de recherche… ({ $waiting } entrées en attente)
}

journal.window.search.banner.unreadable = impossible de lire l’index de recherche. la recherche est indisponible pour l’instant.

journal.window.search.banner.update.action = mettre à jour maintenant

journal.window.search.banner.update.busy = mise à jour en cours…

journal.window.search.banner.update.failed = impossible de lancer la mise à jour de l’index de recherche. réessaie.

journal.window.search.count.results.across.days = { $match_quantity ->
    [one] { $day_quantity ->
        [one] { $match_count } résultat sur { $day_count } jour.
        [many] { $match_count } résultat sur { $day_count } de jours.
        *[other] { $match_count } résultat sur { $day_count } jours.
    }
    [many] { $day_quantity ->
        [one] { $match_count } de résultats sur { $day_count } jour.
        [many] { $match_count } de résultats sur { $day_count } de jours.
        *[other] { $match_count } de résultats sur { $day_count } jours.
    }
    *[other] { $day_quantity ->
        [one] { $match_count } résultats sur { $day_count } jour.
        [many] { $match_count } résultats sur { $day_count } de jours.
        *[other] { $match_count } résultats sur { $day_count } jours.
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
    [one] { $shown_quantity ->
        [one] { $shown_count } meilleur résultat affiché sur { $match_count } résultat pour ce jour.
        [many] { $shown_count } de meilleurs résultats affichés sur { $match_count } résultat pour ce jour.
        *[other] { $shown_count } meilleurs résultats affichés sur { $match_count } résultat pour ce jour.
    }
    [many] { $shown_quantity ->
        [one] { $shown_count } meilleur résultat affiché sur { $match_count } de résultats pour ce jour.
        [many] { $shown_count } de meilleurs résultats affichés sur { $match_count } de résultats pour ce jour.
        *[other] { $shown_count } meilleurs résultats affichés sur { $match_count } de résultats pour ce jour.
    }
    *[other] { $shown_quantity ->
        [one] { $shown_count } meilleur résultat affiché sur { $match_count } résultats pour ce jour.
        [many] { $shown_count } de meilleurs résultats affichés sur { $match_count } résultats pour ce jour.
        *[other] { $shown_count } meilleurs résultats affichés sur { $match_count } résultats pour ce jour.
    }
}

journal.window.search.date.from = de

journal.window.search.date.invalid = choisis une date de fin au moins égale à la date de début.

journal.window.search.date.range = plage de dates

journal.window.search.date.through = jusqu’au

journal.window.search.entry.as.indexed = à la dernière indexation

journal.window.search.entry.close = fermer l’entrée

journal.window.search.entry.loading = chargement de l’entrée…

journal.window.search.entry.open = lire l’entrée trouvée

journal.window.search.entry.reindexed = ce fichier a été réindexé après ta recherche. son contenu peut différer du résultat

journal.window.search.entry.stored.record = l’élément conservé

journal.window.search.heading = rechercher dans ton journal

journal.window.search.hit.names = noms

journal.window.search.intro = retrouve des mots et des expressions dans ton journal, puis lis l’entrée trouvée.

journal.window.search.link.agents = ouvrir dans les agents

journal.window.search.link.day = ouvrir ce jour →

journal.window.search.link.entity = ouvrir l’entité

journal.window.search.link.map = ouvrir sur la carte

journal.window.search.link.transcript = ouvrir la transcription

journal.window.search.link.week = ouvrir cette semaine →

journal.window.search.message.assistant = Assistant

journal.window.search.message.everyone = tout le monde

journal.window.search.message.meta = de { $sender } à { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = Inconnu

journal.window.search.message.you = toi

journal.window.search.paging.accessible.name = pages de résultats de recherche

journal.window.search.paging.day = plus de résultats de ce jour

journal.window.search.paging.first = revenir aux premiers résultats

journal.window.search.paging.newer = jours correspondants plus récents

journal.window.search.paging.older = jours correspondants plus anciens

journal.window.search.query.label = mots ou expression

journal.window.search.query.placeholder = que veux-tu trouver ?

journal.window.search.query.submit = rechercher

journal.window.search.response.agent.name = agent doit être un simple nom de talent

journal.window.search.response.date.format = { $field }{ $slot1 }doit être au format { $slot2 }

journal.window.search.response.date.real = { $field }{ $slot1 }doit être une date réelle

journal.window.search.response.date.reverse = { $slot1 } doit être <= { $slot2 }

journal.window.search.response.day.format = { $slot1 } doit être au format { $slot2 }

journal.window.search.response.entry.absent = cette entrée n’est plus indexée. relance la recherche pour actualiser les résultats.

journal.window.search.response.entry.invalid = référence d’entrée non valide

journal.window.search.response.entry.large = cette entrée est trop longue pour s’afficher ici.

journal.window.search.response.file.not.found = ce fichier n’est pas disponible.

journal.window.search.response.file.read.failed = impossible de lire ce fichier.

journal.window.search.response.filter.agent = aucun agent ne se nomme{ $slot1 }{ $name }. agents :{ $slot2 }{ $available }

journal.window.search.response.filter.facet = aucune facette ne se nomme{ $slot1 }{ $name }. facettes :{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = impossible de lire l’index de recherche. réessaie.

journal.window.search.response.invalid.day = impossible d’utiliser ce jour.

journal.window.search.response.invalid.path = impossible d’utiliser ce chemin.

journal.window.search.response.invalid.value = impossible d’utiliser l’une de ces valeurs.

journal.window.search.response.read.agent.absent = aucun résultat de ce type pour ce jour

journal.window.search.response.read.bound = { $slot1 } doit valoir { $slot2 } pour les lectures { $slot3 }

journal.window.search.response.read.entity = aucun fichier à lire pour les résultats d’entités

journal.window.search.response.read.entry.fields = une entrée indexée exige { $slot1 }, { $slot2 } et { $slot3 } du même résultat de recherche

journal.window.search.response.read.failed = impossible de lire le fichier du journal

journal.window.search.response.read.file.absent = fichier du journal introuvable

journal.window.search.response.read.mixed.entry = une entrée indexée ne peut pas être combinée avec { $slot1 }, { $slot2 } ou { $slot3 }

journal.window.search.response.read.mixed.file = { $slot1 } ne peut pas être combiné avec { $slot2 }, { $slot3 } ou { $slot4 }

journal.window.search.response.read.required = { $slot1 } ou { $slot2 } est requis

journal.window.search.response.read.suffix = retire le suffixe { $slot1 } du résultat avant de lire le chemin

journal.window.search.response.search.failed = impossible de lancer la recherche dans ton journal pour l’instant.

journal.window.search.response.segment.invalid = clé de segment non valide

journal.window.search.status.details = détails

journal.window.search.status.entry.failed = impossible d’ouvrir cette entrée.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = impossible d’ouvrir cette entrée. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = impossible d’ouvrir cette entrée. réessaie.

journal.window.search.status.entry.failure.retry.diagnostic = impossible d’ouvrir cette entrée. réessaie. { $diagnostic }

journal.window.search.status.failure.index.absent = impossible de chercher dans ton journal : il n’a pas encore d’index de recherche.

journal.window.search.status.failure.index.empty = impossible de chercher dans ton journal : rien n’est encore indexé.

journal.window.search.status.failure.index.locked = impossible de chercher dans ton journal : l’index de recherche est occupé.

journal.window.search.status.failure.index.unreadable = impossible de chercher dans ton journal : l’index de recherche est illisible.

journal.window.search.status.failure.retry = impossible de chercher dans ton journal. réessaie.

journal.window.search.status.index.rebuilding = l’index de recherche se reconstruit. des jours anciens peuvent manquer pour l’instant.

journal.window.search.status.initial = cherche dans tout ton journal. mets une "expression exacte" entre guillemets ou réduis la période ci-dessus pour aller plus vite.

journal.window.search.status.loading = recherche dans ton journal…

journal.window.search.status.narrow = ajoute des mots pour affiner ces résultats.

journal.window.search.status.none = aucun résultat. essaie moins de mots ou une période plus large.

journal.window.search.status.progress = recherche toujours en cours…{ $slot1 }{ $seconds }{ $slot2 }s.

journal.window.search.status.progress.all.days = recherche toujours en cours…{ $slot1 }{ $seconds }{ $slot2 }s. la recherche sur un seul jour est généralement bien plus rapide.

journal.window.search.status.relaxed = aucun résultat ne correspond exactement à ta recherche. voici des résultats plus larges.

journal.window.search.status.retry = réessayer

journal.window.search.status.search.failed.other = impossible de chercher dans ton journal.{ $slot1 }{ $detail }

journal.window.shared.api.authentication.required = Authentification requise

journal.window.shared.api.malformed.response = Réponse du serveur mal formée

journal.window.shared.api.request.failed = Échec de la requête

journal.window.shared.api.request.failed.http = Échec de la requête (HTTP{ $slot1 }{ $http_status })

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = impossible de terminer cette demande.

journal.window.shared.app.disclosure.label.show.details = afficher les détails

journal.window.shared.app.label.try.now = Essayer maintenant

journal.window.shared.app.notice.background.task = tâche en arrière-plan ·{ $slot1 }{ $app_name }

journal.window.shared.app.notification.segments = { $count }{ $slot1 }segments

journal.window.shared.app.notification.title = Notification

journal.window.shared.app.request.failed = Échec de la requête

journal.window.shared.app.visible.text.click.to.copy = (cliquer pour copier)

journal.window.shared.app.visible.text.copied = (copié)

journal.window.shared.app.visible.text.reason.code = code du motif :

journal.window.shared.app.visible.text.reference = référence :

journal.window.shared.app.visible.text.server.reason = Motif du serveur :

journal.window.shared.app.visible.text.still.working = toujours en cours…

journal.window.shared.app.visible.text.time = heure :

journal.window.shared.app.window.explanation.also.remove.it.from.your.backups = le retirer aussi de tes sauvegardes

journal.window.shared.app.window.explanation.also.remove.them.from.your.backups = les retirer aussi de tes sauvegardes

journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens = la sauvegarde est en pause. cette action aura lieu quand tu la reprendras.

journal.window.shared.app.window.explanation.couldn.t.load.this.section = impossible de charger cette section

journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some = impossible de joindre ton journal. certaines mises à jour en arrière-plan sont en pause.

journal.window.shared.app.window.explanation.reload.to.try.again = recharge pour réessayer.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = prochaine étape : le retirer de tes sauvegardes.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = il sera retiré de tes sauvegardes quand tu reprendras la sauvegarde.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = prochaine étape : les retirer de tes sauvegardes.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = ils seront retirés de tes sauvegardes quand tu reprendras la sauvegarde.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = restaurer ton journal depuis une sauvegarde ne le récupérera plus. tes sauvegardes restent en place avec tout le reste.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = restaurer ton journal depuis une sauvegarde ne les récupérera plus. tes sauvegardes restent en place avec tout le reste.

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = ton journal n’a pas pu vérifier tes sauvegardes. elles restent donc en l’état.

journal.window.shared.console.link.message.count = { $quantity ->
    [one] messages système ({ $count })
    [many] messages système ({ $count })
   *[other] messages système ({ $count })
}

journal.window.shared.console.link.unread.count = { $quantity ->
    [one] messages système, { $count } non lu
    [many] messages système, { $count } non lus
   *[other] messages système, { $count } non lus
}

journal.window.shared.console.snapshot.message.count = { $quantity ->
    [one] instantané de { $count } message système
    [many] instantané de { $count } de messages système
   *[other] instantané de { $count } messages système
}

journal.window.shared.date.format.duration.hour.and.minute.count = { $quantity ->
    [one] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
        *[other] { $minutes } min
    }
    [many] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
        *[other] { $minutes } min
    }
    *[other] { $hours } h { $minutes_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
        *[other] { $minutes } min
    }
}

journal.window.shared.date.format.duration.hour.count = { $quantity ->
    [one] { $hours } h
    [many] { $hours } h
   *[other] { $hours } h
}

journal.window.shared.date.format.duration.minute.and.second.count = { $quantity ->
    [one] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
        *[other] { $seconds } s
    }
    [many] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
        *[other] { $seconds } s
    }
    *[other] { $minutes } min { $seconds_quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
        *[other] { $seconds } s
    }
}

journal.window.shared.date.format.duration.minute.count = { $quantity ->
    [one] { $minutes } min
    [many] { $minutes } min
   *[other] { $minutes } min
    }

journal.window.shared.date.format.duration.second.count = { $quantity ->
    [one] { $seconds } s
    [many] { $seconds } s
   *[other] { $seconds } s
}

journal.window.shared.date.format.duration.unavailable = durée indisponible

journal.window.shared.date.format.import.audio = audio

journal.window.shared.date.format.import.document = documents

journal.window.shared.date.format.import.ics = calendrier

journal.window.shared.date.format.import.image = images

journal.window.shared.date.format.import.journal.archive = un autre journal

journal.window.shared.date.format.import.obsidian = notes

journal.window.shared.date.format.imported.source.label = { $source_name }{ $slot1 }· importé

journal.window.shared.date.format.lane.byo = ton propre modèle

journal.window.shared.date.format.lane.default = traitement

journal.window.shared.date.format.lane.local = réflexion locale

journal.window.shared.date.format.lane.spp = traitement confidentiel

journal.window.shared.date.format.months.since.apr = avr.

journal.window.shared.date.format.months.since.aug = août

journal.window.shared.date.format.months.since.dec = déc.

journal.window.shared.date.format.months.since.feb = févr.

journal.window.shared.date.format.months.since.jan = janv.

journal.window.shared.date.format.months.since.jul = juil.

journal.window.shared.date.format.months.since.jun = juin

journal.window.shared.date.format.months.since.mar = mars

journal.window.shared.date.format.months.since.may = mai

journal.window.shared.date.format.months.since.nov = nov.

journal.window.shared.date.format.months.since.oct = oct.

journal.window.shared.date.format.months.since.sep = sept.

journal.window.shared.date.format.source.browser = ton navigateur

journal.window.shared.date.format.source.phone = ton téléphone

journal.window.shared.date.format.source.terminal = ton terminal

journal.window.shared.date.format.source.unknown = source inconnue

journal.window.shared.date.format.source.watch = ta montre

journal.window.shared.date.format.time.unavailable = heure indisponible

journal.window.shared.date.nav.accessible.name.change.date.level = changer l’échelle de date

journal.window.shared.date.nav.accessible.name.go.to.today = aller à aujourd’hui

journal.window.shared.date.nav.accessible.name.next = suivant

journal.window.shared.date.nav.accessible.name.next.day = jour suivant

journal.window.shared.date.nav.accessible.name.previous = précédent

journal.window.shared.date.nav.accessible.name.previous.day = jour précédent

journal.window.shared.date.nav.cell.date.and.count = { $day_label }, { $quantity_label }

journal.window.shared.date.nav.days.counting = décompte des jours toujours en cours…

journal.window.shared.date.nav.days.loading = chargement des jours…

journal.window.shared.date.nav.index.failed.day.count = { $quantity ->
    [one] impossible de compter { $count } jour. nouvelle tentative en cours.
    [many] impossible de compter { $count } de jours. nouvelle tentative en cours.
   *[other] impossible de compter { $count } jours. nouvelle tentative en cours.
}

journal.window.shared.date.nav.months.label.april = avril

journal.window.shared.date.nav.months.label.august = août

journal.window.shared.date.nav.months.label.december = décembre

journal.window.shared.date.nav.months.label.february = février

journal.window.shared.date.nav.months.label.january = janvier

journal.window.shared.date.nav.months.label.july = juillet

journal.window.shared.date.nav.months.label.june = juin

journal.window.shared.date.nav.months.label.march = mars

journal.window.shared.date.nav.months.label.may = mai

journal.window.shared.date.nav.months.label.november = novembre

journal.window.shared.date.nav.months.label.october = octobre

journal.window.shared.date.nav.months.label.september = septembre

journal.window.shared.date.nav.months.loading = chargement des mois…

journal.window.shared.date.nav.visible.text.pick.a.day = choisir un jour

journal.window.shared.date.nav.visible.text.today = aujourd’hui

journal.window.shared.date.nav.visible.text.try.again = réessayer

journal.window.shared.date.nav.week.current = Cette semaine

journal.window.shared.date.nav.week.headline.month.day = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.shared.date.nav.week.option.month.day = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.shared.date.nav.week.previous = La semaine dernière

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have = impossible de charger la liste des jours avec du contenu.

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have = impossible de charger la liste des mois avec du contenu.

journal.window.shared.day.grid.calendar.year = calendrier{ $slot1 }{ $year }

journal.window.shared.day.grid.cell.date.and.count = { $day_label } : { $quantity_label }

journal.window.shared.day.grid.cell.date.and.pending.count = { $day_label } : { $quantity_label }, récapitulatif en attente

journal.window.shared.day.grid.range.anchor = termine la période qui commence le{ $slot1 }{ $start_day }

journal.window.shared.day.grid.range.cleared = période effacée

journal.window.shared.day.grid.range.start = la période commence le{ $slot1 }{ $start_day }. choisis le dernier jour.

journal.window.shared.day.grid.visible.text.less = moins

journal.window.shared.day.grid.visible.text.more = plus

journal.window.shared.day.grid.visible.text.none = aucun

journal.window.shared.day.grid.visible.text.open = ouvrir →

journal.window.shared.day.grid.visible.text.pending.rollup = récapitulatif en attente

journal.window.shared.day.grid.visible.text.yes = oui

journal.window.shared.diagnostic.console.reason.code = code du motif

journal.window.shared.diagnostic.console.server.reason = Motif du serveur

journal.window.shared.diagnostic.console.visible.text.http = · HTTP

journal.window.shared.error.handler.window.explanation.couldn.t.load.part.of.this = impossible de charger une partie de cette page.

journal.window.shared.error.handler.window.explanation.navigation.aborted.a.read = la navigation a interrompu une lecture :

journal.window.shared.error.handler.window.explanation.something.on.this.page.didn.t = un élément de cette page n’a pas fonctionné.

journal.window.shared.gate.drawer.audio.recordings.count = { $quantity ->
    [one] enregistrements avec audio : { $count }
    [many] enregistrements avec audio : { $count }
   *[other] enregistrements avec audio : { $count }
}

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
    [one] propos fournis pour apprendre ta voix : { $count }
    [many] propos fournis pour apprendre ta voix : { $count }
   *[other] propos fournis pour apprendre ta voix : { $count }
}

journal.window.shared.gate.drawer.median.length = durée médiane

journal.window.shared.gate.drawer.open.label = pourquoi pas encore ?

journal.window.shared.gate.drawer.statement.median.required.seconds = durée médiane des extraits : { $observed } s, minimum requis : { $minimum } s

journal.window.shared.gate.drawer.statement.median.seconds = durée médiane des extraits : { $observed } s

journal.window.shared.gate.drawer.statement.median.unavailable = durée médiane des extraits indisponible

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = durée médiane des extraits indisponible, minimum requis : { $minimum } s

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
    [one] { $observed } extrait plus long pour l’instant. minimum requis : { $minimum_quantity ->
        [one] { $minimum }
        [many] { $minimum }
        *[other] { $minimum }
    }
    [many] { $observed } d’extraits plus longs pour l’instant. minimum requis : { $minimum_quantity ->
        [one] { $minimum }
        [many] { $minimum }
        *[other] { $minimum }
    }
    *[other] { $observed } extraits plus longs pour l’instant. minimum requis : { $minimum_quantity ->
        [one] { $minimum }
        [many] { $minimum }
        *[other] { $minimum }
    }
}

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
    [one] { $observed } extrait plus long pour l’instant
    [many] { $observed } d’extraits plus longs pour l’instant
   *[other] { $observed } extraits plus longs pour l’instant
}

journal.window.shared.gate.drawer.threshold = minimum requis : { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = choisis des propos plus longs pour apprendre ta voix au journal.

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = choisis des propos où tu es la seule personne à parler.

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = ajoute quelques propos plus longs.

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = les caractéristiques de la voix sont encore trop dispersées

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = tu as fourni assez de propos pour enregistrer ta voix.

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.import.item.kind.conversation = conversation

journal.window.shared.import.item.kind.document = document

journal.window.shared.import.item.kind.message = message

journal.window.shared.import.item.kind.messages = messages

journal.window.shared.import.item.kind.note = note

journal.window.shared.import.item.kind.photo = photo

journal.window.shared.import.item.kind.screenshot = capture d’écran

journal.window.shared.import.item.kind.transcript = transcription

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.email = e-mail

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.imported = importé

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = aucun texte disponible

journal.window.shared.mount.workspace.button.label.try.again = réessayer

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = impossible de charger cette section

journal.window.shared.mount.workspace.visible.text.reload.to.try.again = recharge pour réessayer.

journal.window.shared.question.visible.text.cancel = annuler

journal.window.shared.question.visible.text.name = nom

journal.window.shared.report.error.journal.version = journal{ $slot1 }{ $version }

journal.window.shared.report.error.status.text.your.versions = tes versions

journal.window.shared.report.error.window.explanation.nothing.leaves.this.journal.until.you = rien ne quitte ce journal tant que tu n’envoies pas le formulaire sur le site d’assistance.

journal.window.shared.shell.boot.accessible.name.about = à propos

journal.window.shared.shell.boot.accessible.name.connecting = connexion en cours

journal.window.shared.shell.boot.button.label.try.again = réessayer

journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section = impossible de charger cette section

journal.window.shared.shell.boot.tooltip.connecting = connexion en cours

journal.window.shared.shell.boot.visible.text.more = plus

journal.window.shared.shell.boot.visible.text.reload.to.try.again = recharge pour réessayer.

journal.window.shared.shell.boot.window.explanation.no.system.messages.this.session = aucun message système pour cette session.

journal.window.shared.shell.boot.window.explanation.sending.reports.is.off = l’envoi de rapports est désactivé.

journal.window.shared.status.pane.accessible.label.browser.notifications.enabled = notifications du navigateur activées

journal.window.shared.status.pane.accessible.label.enable.browser.notifications = activer les notifications du navigateur

journal.window.shared.status.pane.accessible.label.notifications.blocked.update.in.browser.settings = notifications bloquées. modifie les paramètres du navigateur

journal.window.shared.status.pane.age.elapsed.day = { $quantity ->
    [one] il y a { $count } jour
    [many] il y a { $count } de jours
    *[other] il y a { $count } jours
    }

journal.window.shared.status.pane.age.elapsed.hour = { $quantity ->
    [one] il y a { $count } heure
    [many] il y a { $count } d’heures
    *[other] il y a { $count } heures
    }

journal.window.shared.status.pane.age.elapsed.minute = { $quantity ->
    [one] il y a { $count } minute
    [many] il y a { $count } de minutes
    *[other] il y a { $count } minutes
    }

journal.window.shared.status.pane.age.elapsed.month = { $quantity ->
    [one] il y a { $count } mois
    [many] il y a { $count } de mois
    *[other] il y a { $count } mois
    }

journal.window.shared.status.pane.age.elapsed.second = { $quantity ->
    [one] il y a { $count } seconde
    [many] il y a { $count } de secondes
    *[other] il y a { $count } secondes
    }

journal.window.shared.status.pane.age.elapsed.week = { $quantity ->
    [one] il y a { $count } semaine
    [many] il y a { $count } de semaines
    *[other] il y a { $count } semaines
    }

journal.window.shared.status.pane.automatic.decline = non merci

journal.window.shared.status.pane.automatic.enable = activer

journal.window.shared.status.pane.automatic.held = mises à jour suspendues

journal.window.shared.status.pane.automatic.installs = s’installe automatiquement

journal.window.shared.status.pane.automatic.paused = les mises à jour automatiques se sont arrêtées après deux tentatives infructueuses.

journal.window.shared.status.pane.automatic.retry = réessayer

journal.window.shared.status.pane.automatic.updates = se met à jour automatiquement

journal.window.shared.status.pane.capture.device.attention = { $device } demande ton attention

journal.window.shared.status.pane.capture.last.reached.day = ses ajouts n’arrivent plus dans ton journal depuis le { $since_day }.

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
    [one] et { $count } autre appareil demande ton attention
    [many] et { $count } d’autres appareils demandent ton attention
   *[other] et { $count } autres appareils demandent ton attention
}

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
    [one] { $count } téléversement refusé.
    [many] { $count } de téléversements refusés.
   *[other] { $count } téléversements refusés.
}

journal.window.shared.status.pane.connected.elapsed.day = { $quantity ->
    [one] connexion établie depuis { $count } jour
    [many] connexion établie depuis { $count } de jours
   *[other] connexion établie depuis { $count } jours
}

journal.window.shared.status.pane.connected.elapsed.hour = { $quantity ->
    [one] connexion établie depuis { $count } heure
    [many] connexion établie depuis { $count } d’heures
   *[other] connexion établie depuis { $count } heures
}

journal.window.shared.status.pane.connected.elapsed.minute = { $quantity ->
    [one] connexion établie depuis { $count } minute
    [many] connexion établie depuis { $count } de minutes
   *[other] connexion établie depuis { $count } minutes
}

journal.window.shared.status.pane.connected.elapsed.month = { $quantity ->
    [one] connexion établie depuis { $count } mois
    [many] connexion établie depuis { $count } de mois
   *[other] connexion établie depuis { $count } mois
}

journal.window.shared.status.pane.connected.elapsed.second = { $quantity ->
    [one] connexion établie depuis { $count } seconde
    [many] connexion établie depuis { $count } de secondes
   *[other] connexion établie depuis { $count } secondes
}

journal.window.shared.status.pane.connected.elapsed.week = { $quantity ->
    [one] connexion établie depuis { $count } semaine
    [many] connexion établie depuis { $count } de semaines
   *[other] connexion établie depuis { $count } semaines
}

journal.window.shared.status.pane.connection.just.now = connexion établie à l’instant

journal.window.shared.status.pane.rejected.elapsed.day = { $quantity ->
    [one] dernier refus il y a { $count } jour
    [many] dernier refus il y a { $count } de jours
   *[other] dernier refus il y a { $count } jours
}

journal.window.shared.status.pane.rejected.elapsed.hour = { $quantity ->
    [one] dernier refus il y a { $count } heure
    [many] dernier refus il y a { $count } d’heures
   *[other] dernier refus il y a { $count } heures
}

journal.window.shared.status.pane.rejected.elapsed.minute = { $quantity ->
    [one] dernier refus il y a { $count } minute
    [many] dernier refus il y a { $count } de minutes
   *[other] dernier refus il y a { $count } minutes
}

journal.window.shared.status.pane.rejected.elapsed.month = { $quantity ->
    [one] dernier refus il y a { $count } mois
    [many] dernier refus il y a { $count } de mois
   *[other] dernier refus il y a { $count } mois
}

journal.window.shared.status.pane.rejected.elapsed.second = { $quantity ->
    [one] dernier refus il y a { $count } seconde
    [many] dernier refus il y a { $count } de secondes
   *[other] dernier refus il y a { $count } secondes
}

journal.window.shared.status.pane.rejected.elapsed.week = { $quantity ->
    [one] dernier refus il y a { $count } semaine
    [many] dernier refus il y a { $count } de semaines
   *[other] dernier refus il y a { $count } semaines
}

journal.window.shared.status.pane.security.device.update.version = il manque un correctif de sécurité à l’app solstone sur { $device_name } (mets-la à jour vers { $fixed_version }).

journal.window.shared.status.pane.security.journal.update.version = il manque un correctif de sécurité à ton journal (mets-le à jour vers { $fixed_version }).

journal.window.shared.status.pane.security.restart = redémarrer ton journal

journal.window.shared.status.pane.security.unnamed.device.update.version = il manque un correctif de sécurité à l’app solstone sur l’un de tes appareils (mets-la à jour vers { $fixed_version }).

journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your = un appareil n’arrive pas à joindre ton journal.

journal.window.shared.status.pane.status.text.a.device.needs.attention = un appareil demande ton attention

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = mets-le à jour ou redémarre-le sur cet appareil. un envoi valide fera disparaître ce message.

journal.window.shared.status.pane.tooltip.browser.notifications.enabled = notifications du navigateur activées

journal.window.shared.status.pane.tooltip.enable.browser.notifications = activer les notifications du navigateur

journal.window.shared.status.pane.tooltip.notifications.blocked.update.in.browser.settings = notifications bloquées. modifie les paramètres du navigateur

journal.window.shared.status.pane.update.just.now = mis à jour à l’instant

journal.window.shared.status.pane.updated.elapsed.day = { $quantity ->
    [one] mis à jour il y a { $count } jour
    [many] mis à jour il y a { $count } de jours
   *[other] mis à jour il y a { $count } jours
}

journal.window.shared.status.pane.updated.elapsed.hour = { $quantity ->
    [one] mis à jour il y a { $count } heure
    [many] mis à jour il y a { $count } d’heures
   *[other] mis à jour il y a { $count } heures
}

journal.window.shared.status.pane.updated.elapsed.minute = { $quantity ->
    [one] mis à jour il y a { $count } minute
    [many] mis à jour il y a { $count } de minutes
   *[other] mis à jour il y a { $count } minutes
}

journal.window.shared.status.pane.updated.elapsed.month = { $quantity ->
    [one] mis à jour il y a { $count } mois
    [many] mis à jour il y a { $count } de mois
   *[other] mis à jour il y a { $count } mois
}

journal.window.shared.status.pane.updated.elapsed.second = { $quantity ->
    [one] mis à jour il y a { $count } seconde
    [many] mis à jour il y a { $count } de secondes
   *[other] mis à jour il y a { $count } secondes
}

journal.window.shared.status.pane.updated.elapsed.week = { $quantity ->
    [one] mis à jour il y a { $count } semaine
    [many] mis à jour il y a { $count } de semaines
   *[other] mis à jour il y a { $count } semaines
}

journal.window.shared.status.pane.version.current.up.to.date = v{ $current_version } · à jour

journal.window.shared.status.pane.version.package.repository.link = installé depuis un paquet. pour recevoir les mises à jour via ton système, ajoute le dépôt solstone : { $repository_link }

journal.window.shared.status.pane.version.unknown.up.to.date = version inconnue · à jour

journal.window.shared.status.pane.version.update.available = v{ $current_version } · { $notice_start }mise à jour disponible (v{ $available_version }){ $notice_end }

journal.window.shared.status.pane.version.update.installed = v{ $current_version } · la version v{ $installed_version } est installée et sera utilisée au prochain démarrage de ton journal

journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart = une mise à jour de sécurité est installée. redémarre ton journal pour terminer.

journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates = impossible de vérifier les mises à jour de sécurité.

journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now = l’état des appareils est indisponible pour l’instant.

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = des appareils ajoutent des données à ton journal

journal.window.shared.status.pane.visible.text.hide.details = masquer les détails

journal.window.shared.status.pane.visible.text.just.now = à l’instant

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = l’app solstone ne fonctionne encore sur aucun appareil. configure un appareil pour démarrer ton journal.

journal.window.shared.status.pane.visible.text.no.messages.yet = aucun message pour l’instant

journal.window.shared.status.pane.visible.text.no.notifications.held.back = aucune notification mise de côté

journal.window.shared.status.pane.visible.text.no.notifications.yet = aucune notification pour l’instant

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = rien de côté, rien de nouveau

journal.window.shared.status.pane.visible.text.notifications = notifications

journal.window.shared.status.pane.visible.text.quiet.notifications = notifications silencieuses

journal.window.shared.status.pane.visible.text.show.details = afficher les détails

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = moins d’une minute

journal.window.shared.status.pane.visible.text.unknown = inconnu

journal.window.shared.status.pane.visible.text.update.status.unknown = état des mises à jour inconnu

journal.window.shared.status.pane.visible.text.view.device.health = voir l’état des appareils →

journal.window.shared.status.pane.visible.text.view.device.status = voir l’état des appareils →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = un appareil n’a rien ajouté à ton journal récemment.

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = un appareil demande ton attention

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = installé depuis un paquet. les mises à jour passent par le système.

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = s’installe sur une connexion dont l’usage n’est pas mesuré

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = une fois par jour, ton journal et l’app solstone vérifient si une nouvelle version est disponible et l’installent en arrière-plan. ton journal ne redémarre jamais de lui-même.

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = une fois par jour, ton journal vérifie si une nouvelle version est disponible et l’installe en arrière-plan. il ne redémarre jamais de lui-même.

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = mettre à jour ton journal automatiquement ?

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = ses ajouts n’arrivent pas dans ton journal.

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = un appareil n’a rien ajouté récemment

journal.window.shared.websocket.label.a.device.needs.attention = un appareil demande ton attention

journal.window.shared.websocket.label.attention = attention

journal.window.shared.websocket.label.can.t.confirm = impossible de confirmer

journal.window.shared.websocket.label.connecting = connexion en cours

journal.window.shared.websocket.label.disconnected = déconnecté

journal.window.shared.websocket.label.going.in = réception en cours

journal.window.shared.websocket.label.no.devices.connected = aucun appareil connecté

journal.window.shared.websocket.label.reconnect.now = Se reconnecter maintenant

journal.window.shared.websocket.label.show.details = Afficher les détails

journal.window.shared.websocket.message.last.reconnect.attempt.failed = échec de la dernière tentative de reconnexion.

journal.window.shared.websocket.message.live.updates.connected = connexion aux mises à jour en direct établie

journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed = reconnexion en cours. certaines fonctions peuvent prendre du retard

journal.window.shared.websocket.reconnect.failed.history = échec de la dernière tentative de reconnexion. tentatives récentes : { $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = échec de la dernière tentative de reconnexion. aucune tentative de reconnexion n’a encore été enregistrée.

journal.window.shared.websocket.title.connection.lost = connexion interrompue

journal.window.shared.websocket.title.reconnected = connexion rétablie

journal.window.shell.badge.attention = ({ $count } à vérifier)

journal.window.shell.badge.review = ({ $count } à examiner)

journal.window.shell.badge.uncertain = (état non confirmé)

journal.window.shell.connecting = connexion en cours…

journal.window.shell.error.pinned.must.be.a.boolean = pinned doit être un booléen

journal.window.shell.error.pins.request.must.be.an.object = la requête pins doit être un objet

journal.window.shell.error.that.view.can.t.be.pinned = impossible d’épingler cette vue

journal.window.shell.error.the.pins.request.could.not.be.read = impossible de lire la requête pins

journal.window.shell.error.unknown.view = vue inconnue

journal.window.shell.error.view.must.be.a.string = view doit être une chaîne

journal.window.shell.error.your.settings.couldn.t.be.read = impossible de lire tes paramètres.

journal.window.shell.guard.authorization.revoked = l’accès de cet appareil associé a été révoqué. il ne peut plus être utilisé.

journal.window.shell.guard.authorization.revoked.detail = accès de l’appareil associé révoqué

journal.window.shell.guard.authorization.unavailable.detail = autorisation de l’appareil associé indisponible

journal.window.shell.guard.authorization.unavailable.mac = ton journal n’a pas pu vérifier quels appareils lui sont associés. si le problème persiste, ouvre le terminal d’administration depuis le menu journal de l’app journal sur le mac qui héberge ton journal, puis exécute `{ $slot1 }`.

journal.window.shell.guard.authorization.unavailable.other = ton journal n’a pas pu vérifier quels appareils lui sont associés. si le problème persiste, exécute `{ $slot1 }` sur l’ordinateur de ton journal.

journal.window.shell.guard.form.denied = ton journal a refusé cette requête car elle ne venait pas de ses propres pages.

journal.window.shell.guard.form.detail = les requêtes qui modifient l’état exigent { $slot1 }

journal.window.shell.guard.host.denied = l’app web de ton journal ne s’ouvre qu’aux adresses { $slot1 }, { $slot2 } ou { $slot3 } sur l’ordinateur de ton journal.

journal.window.shell.guard.host.detail = hôte non autorisé

journal.window.shell.guard.origin.detail = requête inter-origines

journal.window.shell.guard.read.only = ce journal est en lecture seule.

journal.window.shell.guard.site.denied = l’app web de ton journal a refusé cette requête car elle venait d’un autre site.

journal.window.shell.guard.site.detail = requête intersites

journal.window.shell.last.message = dernier message :

journal.window.shell.loading = chargement en cours…

journal.window.shell.notifications.empty = aucune notification pour l’instant

journal.window.shell.notifications.enable = activer les notifications du navigateur

journal.window.shell.notifications.label = notifications

journal.window.shell.notifications.quiet = notifications silencieuses

journal.window.shell.notifications.quiet.explanation = erreurs de services en arrière-plan qui n’ont pas fait l’objet d’une notification.

journal.window.shell.notifications.recent = notifications récentes

journal.window.shell.pin.error.invalid = impossible d’enregistrer ce paramètre, car une valeur était invalide.

journal.window.shell.pin.error.save = impossible d’enregistrer tes paramètres.

journal.window.shell.presentation.banner = PRÉSENTATION — Shift+P pour quitter

journal.window.shell.rail.group.keeps = ton journal

journal.window.shell.rail.group.runs = fonctionnement

journal.window.shell.rail.group.shape = à affiner

journal.window.shell.redirect.instruction = Redirection automatique vers { $destination_link }. Si elle échoue, clique sur le lien.

journal.window.shell.redirect.title = Redirection en cours...

journal.window.shell.settings.read.failed = impossible de lire tes paramètres.

journal.window.shell.skip.to.workspace = aller à l’espace de travail

journal.window.shell.state = état :

journal.window.shell.status = état

journal.window.shell.status.details = détails de l’état du journal

journal.window.shell.status.silent.devices = aucun ajout récent{ $slot1 }· appareils : { $count }

journal.window.shell.technical.details = détails techniques

journal.window.shell.title = journal

journal.window.shell.update.link = comment mettre à jour ton journal

journal.window.shell.uptime = durée de fonctionnement :

journal.window.shell.version = version

journal.window.shell.version.unknown = version inconnue

journal.window.shell.views = vues

journal.window.status.report.failed = échec du rapport d’état

journal.window.status.report.unavailable = rapport d’état indisponible

journal.window.view.activities.date.count = { $quantity ->
        [one] { $count } activité
        [many] { $count } d’activités
       *[other] { $count } activités
    }

journal.window.view.activities.date.none = aucune activité

journal.window.view.activities.date.one = activité

journal.window.view.activities.date.other = activités

journal.window.view.activities.description = ce que tu as fait chaque jour, par facette

journal.window.view.activities.label = activités

journal.window.view.activities.source = rédigé par ton journal à partir de ce que tu as partagé

journal.window.view.agents.description = connecte un agent pour lire et rechercher dans ton journal, dans les limites que tu choisis

journal.window.view.agents.label = agents

journal.window.view.agents.source = les agents que tu connectes

journal.window.view.backup.description = une copie chiffrée de ton journal que tu es la seule personne à pouvoir lire

journal.window.view.backup.label = sauvegarde

journal.window.view.backup.source = ton propre stockage ou le stockage exploité par { $slot1 }

journal.window.view.body.date.count = { $quantity ->
    [one] { $count } mesure
    [many] { $count } de mesures
   *[other] { $count } mesures
}

journal.window.view.body.date.none = aucune mesure

journal.window.view.body.date.one = mesure

journal.window.view.body.date.other = mesures

journal.window.view.body.description = sommeil, séances d’entraînement et mesures cardiaques

journal.window.view.body.label = corps

journal.window.view.body.source = à partir de ce que tu importes

journal.window.view.curation.description = les modifications proposées par ton journal, à accepter ou à ignorer

journal.window.view.curation.label = suggestions

journal.window.view.curation.source = proposé par ton journal pendant son traitement

journal.window.view.entities.description = les personnes, entreprises, projets et outils que ton journal garde, à modifier, fusionner ou masquer

journal.window.view.entities.label = entités

journal.window.view.entities.source = les noms que ton journal a trouvés dans ce qu’il garde

journal.window.view.experiences.date.count = { $quantity ->
    [one] { $count } expérience
    [many] { $count } d’expériences
   *[other] { $count } expériences
}

journal.window.view.experiences.description = des épisodes marquants et des moments regroupés à partir de tes activités

journal.window.view.experiences.label = expériences

journal.window.view.experiences.source = regroupées par ton journal à partir de tes activités, ou commencées par toi

journal.window.view.export.description = prépare une archive ZIP de ton journal à conserver ou à déplacer vers un autre ordinateur

journal.window.view.export.label = exportation

journal.window.view.export.source = tout ce qui se trouve actuellement dans ce journal

journal.window.view.health.description = comment ton journal suit le rythme : traitements, appareils, erreurs

journal.window.view.health.label = état du système

journal.window.view.health.source = les vérifications de ton journal

journal.window.view.home.description = les résumés d’aujourd’hui et d’hier, et ce que ton journal attend de toi

journal.window.view.home.label = accueil

journal.window.view.home.source = rédigé par ton journal à partir de tout ce qu’il contient

journal.window.view.import.description = importe des conversations, calendriers, notes, fichiers audio et séances d’entraînement

journal.window.view.import.label = importation

journal.window.view.import.source = les fichiers que tu importes

journal.window.view.map.date.count = { $quantity ->
    [one] { $count } relevé
    [many] { $count } de relevés
   *[other] { $count } relevés
}

journal.window.view.map.date.none = aucune donnée de localisation

journal.window.view.map.date.one = relevé

journal.window.view.map.date.other = relevés

journal.window.view.map.description = où tu étais, jour après jour, et les lieux que tu nommes

journal.window.view.map.label = carte

journal.window.view.map.source = depuis l’app solstone sur ton téléphone, une fois la localisation activée sur celui-ci

journal.window.view.more.label = plus

journal.window.view.network.description = associe un téléphone ou un ordinateur et vois comment tes appareils accèdent à ton journal

journal.window.view.network.label = réseau

journal.window.view.network.source = tes appareils

journal.window.view.search.description = trouve des mots et des expressions partout dans ton journal

journal.window.view.search.label = recherche

journal.window.view.search.source = tout ce que ton journal garde

journal.window.view.settings.description = ton profil, tes clés, la transcription, le stockage et les facettes

journal.window.view.settings.label = paramètres

journal.window.view.sources.description = la dernière fois où chaque appareil a ajouté quelque chose à ton journal.

journal.window.view.sources.label = sources

journal.window.view.sources.source = tes appareils associés

journal.window.view.speakers.date.count = { $quantity ->
        [one] { $count } segment
        [many] { $count } de segments
       *[other] { $count } segments
    }

journal.window.view.speakers.date.none = aucun segment

journal.window.view.speakers.date.one = segment

journal.window.view.speakers.date.other = segments

journal.window.view.speakers.description = voix dans ton audio : apprends la tienne au journal, nomme les autres, corrige qui a dit quoi

journal.window.view.speakers.label = intervenants

journal.window.view.speakers.source = les voix dans l’audio que tu as partagé

journal.window.view.stats.description = ce que ton journal contient et la quantité de traitements effectués

journal.window.view.stats.label = statistiques

journal.window.view.stats.source = les décomptes de ton journal

journal.window.view.status.label = état

journal.window.view.support.description = faire un signalement ou suivre un signalement déjà envoyé

journal.window.view.support.label = assistance

journal.window.view.thinking.description = où se fait la réflexion, et toutes ses exécutions

journal.window.view.thinking.label = réflexion

journal.window.view.thinking.source = sur l’ordinateur de ton journal, via le traitement confidentiel exploité par { $slot1 }, ou avec ton propre modèle

journal.window.view.transcripts.date.count = { $quantity ->
        [one] { $count } segment
        [many] { $count } de segments
       *[other] { $count } segments
    }

journal.window.view.transcripts.date.none = aucun segment

journal.window.view.transcripts.date.one = segment

journal.window.view.transcripts.date.other = segments

journal.window.view.transcripts.description = ce qui a été dit et ce qui était à l’écran, moment par moment, avec l’audio

journal.window.view.transcripts.label = transcriptions

journal.window.view.transcripts.source = du microphone et de l’écran via l’app solstone, et des importations

journal.window.view.year.description = une année entière d’un coup : chaque jour, et chaque lieu et nom par semaine

journal.window.view.year.label = année

journal.window.view.year.source = décompté à partir de ce que ton journal garde

journal.window.year.copy.days.days = jours

journal.window.year.copy.days.lede.each.square.is.a.day.colored = chaque case représente un jour et sa couleur suit le décompte que tu choisis ci-dessous.

journal.window.year.copy.days.lede.experiences = chaque case représente un jour et sa couleur indique le nombre d’expériences. choisis un jour pour l’ouvrir dans les expériences.

journal.window.year.copy.empty.action.see.your.sources = voir tes sources

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = l’année s’affiche dès que ton journal a un jour avec des activités, des lieux ou des noms.

journal.window.year.copy.empty.nothing.here.yet = rien pour l’instant.

journal.window.year.copy.error.this.didn.t.load = impossible de charger ce contenu.

journal.window.year.copy.find.find.a.place.or.a.name = trouver un lieu ou un nom

journal.window.year.copy.layer.label.what.to.count = que compter

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = les noms ne sont pas affichés : ton journal n’a pas pu vérifier lesquels exclure.

journal.window.year.copy.other.names.other.names = autres noms

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = choisis une ligne, ou une semaine sur cette ligne, pour voir les jours.

journal.window.year.copy.places.places = lieux

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = les lieux ne sont pas affichés : impossible de lire les noms de lieux fournis avec ton journal.

journal.window.year.copy.retry.try.again = réessayer

journal.window.year.copy.step.label.other.years = autres années

journal.window.year.copy.switch.label.how.to.see.this.year = comment afficher cette année

journal.window.year.copy.threads.lede.each.row.is.a.place.or = chaque ligne représente un lieu ou un nom trouvé par ton journal. chaque case représente une semaine. sa couleur indique le nombre de jours de cette semaine où le lieu ou le nom apparaît. les lignes suivent l’ordre de première apparition.

journal.window.year.copy.threads.threads = fils

journal.window.year.copy.title.year = année

journal.window.year.copy.week.after.the.later.week.with.days.on = semaine suivante avec des jours sur cette ligne

journal.window.year.copy.week.before.the.earlier.week.with.days.on = semaine précédente avec des jours sur cette ligne

journal.window.year.days.empty = rien de ce type en { $year }.

journal.window.year.months.label.apr = avr.

journal.window.year.months.label.aug = août

journal.window.year.months.label.dec = déc.

journal.window.year.months.label.feb = févr.

journal.window.year.months.label.jan = janv.

journal.window.year.months.label.jul = juil.

journal.window.year.months.label.jun = juin

journal.window.year.months.label.mar = mars

journal.window.year.months.label.may = mai

journal.window.year.months.label.nov = nov.

journal.window.year.months.label.oct = oct.

journal.window.year.months.label.sep = sept.

journal.window.year.source.or.date.unit.label.activities = activités

journal.window.year.source.or.date.unit.label.activity = activité

journal.window.year.source.or.date.unit.label.experience = expérience

journal.window.year.source.or.date.unit.label.experiences = expériences

journal.window.year.source.or.date.unit.label.location = localisation

journal.window.year.source.or.date.unit.label.no.activities = aucune activité

journal.window.year.source.or.date.unit.label.no.experiences = aucune expérience

journal.window.year.source.or.date.unit.label.no.location = aucune donnée de localisation

journal.window.year.source.or.date.unit.label.record = relevé

journal.window.year.source.or.date.unit.label.records = relevés

journal.window.year.thread.cell.week.days = { $days_quantity ->
    [one] { $thread_name }, semaine du { $week_start } : { $days_count } jour
    [many] { $thread_name }, semaine du { $week_start } : { $days_count } de jours
   *[other] { $thread_name }, semaine du { $week_start } : { $days_count } jours
}

journal.window.year.thread.days.in.year = { $days_quantity ->
    [one] { $days_count } jour en { $year }, le { $first_day }.
    [many] { $days_count } de jours en { $year }, du { $first_day } au { $last_day }, sur { $weeks_quantity ->
        [one] { $weeks_count } semaine.
        [many] { $weeks_count } de semaines.
        *[other] { $weeks_count } semaines.
    }
    *[other] { $days_count } jours en { $year }, du { $first_day } au { $last_day }, sur { $weeks_quantity ->
        [one] { $weeks_count } semaine.
        [many] { $weeks_count } de semaines.
        *[other] { $weeks_count } semaines.
    }
}

journal.window.year.thread.empty = aucun lieu ni nom en { $year }.

journal.window.year.thread.find.empty = aucun résultat pour ce nom en { $year }.

journal.window.year.thread.group.name.count = { $total_quantity ->
    [one] { $total_count } nom
    [many] { $total_count } de noms
   *[other] { $total_count } noms
}

journal.window.year.thread.group.place.count = { $total_quantity ->
    [one] { $total_count } lieu
    [many] { $total_count } de lieux
   *[other] { $total_count } lieux
}

journal.window.year.thread.jump.to.first.day = commencer le { $first_day }

journal.window.year.thread.list.empty = rien dans la liste pour { $year }.

journal.window.year.thread.week.day.links = { $days_quantity ->
    [one] { $days_count } jour de cette semaine : { $day_links }
    [many] { $days_count } de jours de cette semaine : { $day_links }
   *[other] { $days_count } jours de cette semaine : { $day_links }
}

journal.window.year.thread.week.range = semaine du { $start_day } au { $end_day }

journal.window.year.type.labels.company.companies = entreprises

journal.window.year.type.labels.organization.organizations = organisations

journal.window.year.type.labels.person.people = personnes

journal.window.year.type.labels.place.named.places = lieux nommés

journal.window.year.type.labels.project.projects = projets

journal.window.year.type.labels.tool.tools = outils

journal.window.year.view.empty = rien à afficher ici pour { $year }.

journal.window.year.year.invalid = impossible d’utiliser cette année.

journal.window.year.year.invalid.detail = Année non valide, format YYYY attendu
