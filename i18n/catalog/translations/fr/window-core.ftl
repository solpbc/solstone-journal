journal.setup.cancel.admission = admission de l’installateur indisponible

journal.setup.cancel.attempt = tentative de l’installateur indisponible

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

journal.setup.doctor.unreadable = échec de l’analyse du JSON de doctor

journal.setup.downloads.cancel = annuler

journal.setup.downloads.cancelled = annulé

journal.setup.downloads.complete = prêt

journal.setup.downloads.error = échec du téléchargement. réessaie.

journal.setup.downloads.idle = pas démarré

journal.setup.downloads.progress = téléchargement en cours…

journal.setup.downloads.retry = réessayer

journal.setup.downloads.speech = reconnaissance vocale

journal.setup.downloads.thinking = réflexion locale

journal.setup.drive.unsupported = ton journal ne peut pas fonctionner sur ce disque, car il ne permet pas d’enregistrer les fichiers comme ton journal en a besoin. utilise un disque au format mac.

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

journal.setup.footer.computer = ton journal est conservé sur son ordinateur. la réflexion utilise l’option que tu choisis.

journal.setup.footer.phone = ton journal est conservé sur ce téléphone. la réflexion utilise l’option que tu choisis.

journal.setup.heading = ton journal

journal.setup.help.text = ça bloque ou tu as une question ?

journal.setup.identity.ca.invalid = autorité de certification locale non valide : { $detail }

journal.setup.identity.ca.randomness.unavailable = CSPRNG système indisponible

journal.setup.identity.foreign = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }une autre installation de { $platform } a configuré les outils de ligne de commande ou les composants d’arrière-plan de cet ordinateur. rien n’a changé.

journal.setup.identity.invalid = état de connexion locale non valide : { $detail }

journal.setup.identity.io.error = { $path } : { $error }

journal.setup.identity.locations = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }les emplacements de récupération de la configuration sont indisponibles : { $location_error }

journal.setup.identity.lock.timeout = impossible d’obtenir le verrou pour { $path } en { $seconds } s

journal.setup.identity.mark.asset.invalid = ressource de la marque du journal non valide : { $detail }

journal.setup.identity.mark.jid.invalid = identifiant du journal non valide : { $detail }

journal.setup.identity.no.candidate = aucune identité de connexion candidate en attente

journal.setup.identity.program.folder = La réinstallation ou la désinstallation supprime ce dossier du programme. Choisis un emplacement pour ton journal en dehors de ce dossier. Si ton journal s’y trouve déjà, quitte l’app journal. Si la configuration est terminée, exécute `solstone journal service stop`, puis `solstone journal service uninstall` et attends que la désinstallation réussisse. Déplace le dossier du journal en entier hors du dossier du programme avant de réinstaller ou de désinstaller, puis sélectionne son nouvel emplacement avec `solstone journal setup --accept-existing-journal --journal "D:\journal"`, en remplaçant D:\journal par son nouvel emplacement.

journal.setup.identity.recover = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }pour récupérer, arrête le service, retire les fichiers créés lors de la configuration de cette installation et relance `{ $setup }` :{ $stop_service }{ $steps }{ $paragraph }ton journal reste intact. aucun de ces fichiers ne contient tes souvenirs.

journal.setup.identity.spki.invalid = SPKI du journal non valide : { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = état de connexion locale non valide : le lot CA n’est pas un répertoire

journal.setup.identity.state.candidate.ca.is.not.a.directory = état de connexion locale non valide : l’autorité de certification candidate n’est pas un répertoire

journal.setup.identity.state.candidate.cert.pem = état de connexion locale non valide : { $candidate_cert } : { $error }

journal.setup.identity.state.candidate.directory = état de connexion locale non valide : répertoire candidat : { $error }

journal.setup.identity.state.candidate.private.pem = état de connexion locale non valide : { $candidate_key } : { $error }

journal.setup.identity.state.cert.pem = état de connexion locale non valide : { $cert_file } : { $error }

journal.setup.identity.state.identity.directory = état de connexion locale non valide : répertoire d’identité : { $error }

journal.setup.identity.state.private.pem = état de connexion locale non valide : { $key_file } : { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = état de connexion locale non valide : { $identity_key } ne correspond pas à la clé publique de la CA

journal.setup.identity.state.state.json = état de connexion locale non valide : { $state_file } : { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = état de connexion locale non valide : { $identity_key } manque dans { $state_file }

journal.setup.identity.state.state.json.locked.at.is.missing = état de connexion locale non valide : { $locked_key } manque dans { $state_file }

journal.setup.identity.state.state.json.must.be.an.object = état de connexion locale non valide : { $state_file } doit être un objet

journal.setup.identity.uncertain = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }la configuration n’a pas pu identifier l’installation à laquelle appartiennent les outils de ligne de commande ou les composants d’arrière-plan. laisse-les en place et indique ces détails dans une demande d’assistance.

journal.setup.identity.windows = impossible de vérifier cette installation.{ $paragraph }détails : { $error }{ $paragraph }pour rétablir la configuration, exécute d’abord `{ $uninstall }`. en cas d’échec, arrête-toi ici et indique ces détails dans une demande d’assistance. si la commande réussit, exécute ces commandes dans { $shell }, puis relance `{ $setup }` :{ $commands }{ $paragraph }ton journal reste intact. aucun de ces éléments ne contient tes souvenirs.

journal.setup.installer.cleanup.failed = échec du nettoyage de l’admission de l’installateur : { $error }

journal.setup.installer.control.timed.out = délai de contrôle de l’installateur dépassé

journal.setup.installer.control.unavailable = contrôle de l’installateur indisponible

journal.setup.installer.directory.unavailable = répertoire de l’installateur indisponible

journal.setup.installer.exited = l’installateur s’est terminé avant l’admission ({ $code })

journal.setup.installer.identity.unavailable = l’identité de l’installateur est indisponible

journal.setup.installer.job.authority = autorité du Job de l’installateur indisponible

journal.setup.installer.job.cleanup = échec du nettoyage du Job de l’installateur : { $error }

journal.setup.installer.lease.busy = verrou de l’installateur occupé

journal.setup.installer.process.identity.invalid = identité du processus de l’installateur non valide

journal.setup.installer.process.identity.unavailable = identité du processus de l’installateur indisponible

journal.setup.installer.process.observation.unavailable = observation du processus de l’installateur indisponible

journal.setup.installer.registry.unavailable = registre de l’installateur indisponible

journal.setup.installer.still.running = l’installateur est toujours en cours d’exécution

journal.setup.installer.stopped = l’installateur a été arrêté

journal.setup.installer.timed.out = délai d’admission de l’installateur dépassé

journal.setup.installer.tree.not.reaped = arborescence de processus non récoltée : { $reason } ; survivors={ $survivors }

journal.setup.journal.aborted = configuration arrêtée

journal.setup.journal.existing = { $setup } : impossible de continuer en mode non interactif. { $path } contient déjà des données de journal.{ $line }La configuration ne reprend pas automatiquement un journal existant.{ $paragraph }Réessaie avec l’une de ces commandes :{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Retour au mode interactif :{ $indent }{ $verb }{ $paragraph }Exécute { $explain } pour la liste des étapes.

journal.setup.journal.existing.installer = { $setup } : impossible de continuer en mode non interactif. { $path } contient déjà des données de journal.{ $line }La configuration ne reprend pas automatiquement un journal existant.{ $paragraph }Réessaie avec l’une de ces commandes :{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Retour au mode interactif :{ $indent }{ $verb }{ $paragraph }Après l’une d’elles, relance la même commande { $installer } pour terminer l’installation.{ $paragraph }Exécute { $explain } pour la liste des étapes.

journal.setup.journal.path.file = un répertoire était attendu à { $path } ; fichier ordinaire. Relance avec { $option }.

journal.setup.login.help = démarrer automatiquement à l’ouverture de session sur l’ordinateur de ton journal.

journal.setup.login.label = démarrer ton journal à l’ouverture de ta session

journal.setup.mark.error = impossible de charger la marque de ton journal. réessaie.

journal.setup.mark.help = la marque unique de ton journal. les appareils que tu associes l’affichent aussi pour que tu puisses la vérifier.

journal.setup.mark.permanence = continuer fixe définitivement la marque de ton journal.

journal.setup.mark.title = la marque de ton journal

journal.setup.mark.try.another = en essayer une autre

journal.setup.name.error.invalid = saisis ton nom en texte brut.

journal.setup.name.error.path = saisis un nom, pas un chemin de fichier.

journal.setup.name.error.placeholder = saisis un nom par lequel on t’appelle, pas un libellé générique. ton journal l’utilise pour te distinguer des autres.

journal.setup.name.error.required = saisis le nom que tu veux que ton journal utilise.

journal.setup.name.help = ton journal utilise ce nom dans les résumés et les transcriptions, et pour savoir quelle voix est la tienne. tu peux le modifier à tout moment dans les paramètres.

journal.setup.name.label = ton nom

journal.setup.name.placeholder = prénom, ou comment on t’appelle

journal.setup.refusal.action.is.required = une action est requise

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } est requis

journal.setup.refusal.bad.request = Requête incorrecte

journal.setup.refusal.choice.is.required = un choix est requis

journal.setup.refusal.choose.local.thinking.before.starting.its.download = choisis la réflexion locale avant de lancer son téléchargement

journal.setup.refusal.choose.thinking.before.finishing.setup = choisis la réflexion avant de terminer la configuration

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = retire ton propre point de terminaison avant d’exécuter le modèle local fourni.

journal.setup.refusal.conflict = Conflit

journal.setup.refusal.forbidden = Accès interdit

journal.setup.refusal.identity.proposal.conflict = conflit de proposition d’identité

journal.setup.refusal.internal.server.error = Erreur interne du serveur

journal.setup.refusal.invalid.timezone = fuseau horaire non valide

journal.setup.refusal.journal.id.already.locked = identifiant du journal déjà verrouillé

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = l’identifiant du journal doit être verrouillé avant de terminer la configuration

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = lane doit être l’un de : { $byo_value }, confidential, local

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

journal.setup.refusal.setup.target.use.was.refused = usage de la cible de configuration refusé

journal.setup.refusal.speech.recognition.needs.repair = la reconnaissance vocale doit être réparée

journal.setup.refusal.the.restore.didn.t.complete = la restauration ne s’est pas terminée

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = un choix de réflexion est requis avant de terminer la configuration

journal.setup.refusal.thinking.download.could.not.start = téléchargement de la réflexion impossible à lancer

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = ce journal est encore en restauration et n’est pas prêt à terminer la configuration.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = ce journal est encore en cours de restauration. il n’est pas prêt à l’emploi.

journal.setup.refusal.this.journal.isn.t.ready.to.use = ce journal n’est pas prêt à l’emploi.

journal.setup.refusal.unknown.action = action inconnue

journal.setup.refusal.unknown.thinking.choice = choix de réflexion inconnu

journal.setup.refusal.whole.journal.restore.is.pending = la restauration de tout le journal est en attente

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = impossible de configurer l’identité de ton journal.

journal.setup.refusal.your.journal.settings.could.not.be.read = impossible de lire les paramètres de ton journal

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = ton choix de réflexion a changé ; vérifie-le avant de réessayer

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = tes paramètres de réflexion ont changé ; ouvre la réflexion pour choisir quoi utiliser

journal.setup.service.failed = échec du démarrage du service (code { $status })

journal.setup.speech.cannot.start = impossible de lancer l’installation de la reconnaissance vocale

journal.setup.speech.check.progress = vérifie dans un instant où en est la reconnaissance vocale.

journal.setup.speech.retry.unavailable = impossible de réessayer la reconnaissance vocale.

journal.setup.speech.starting = démarrage de l’installation de la reconnaissance vocale

journal.setup.speech.unavailable = impossible de réessayer

journal.setup.step.exit = l’étape { $step } s’est terminée avec le code { $status }

journal.setup.step.failed = échec de l’étape

journal.setup.step.timeout = délai de l’étape { $step } dépassé après { $seconds } s

journal.setup.step.warning = avertissement à cette étape

journal.setup.thinking.change = modifier

journal.setup.thinking.check.unknown = impossible de vérifier la configuration locale.

journal.setup.thinking.choose.later = choisis la réflexion quand tu le souhaites. ton journal garde tout d’ici là.

journal.setup.thinking.default.line = sur l’ordinateur de ton journal · { $size }

journal.setup.thinking.later = décider plus tard

journal.setup.thinking.size.unknown = taille du téléchargement indisponible

journal.setup.welcome.body = l’app { $platform_name } reçoit ce que tu partages avec elle, et tout va dans ton journal.

journal.setup.welcome.title = bienvenue dans { $platform_name }.

journal.setup.wrapper.legacy = le service démarre toujours via { $path }

journal.setup.wrapper.legacy.retry = la configuration retire ce wrapper après le démarrage du service via { $path }.

journal.setup.wrapper.provision = impossible de mettre en place le wrapper { $command } à { $path } ({ $kind } : { $error })

journal.setup.wrapper.provision.remedy = corrige les autorisations de ~/.local/bin et relance `solstone journal setup`, ou lance solstone directement depuis le runtime

journal.setup.wrapper.retire.failed = impossible de retirer les outils de ligne de commande de l’ancienne version : { $error }

journal.setup.wrapper.retry = la configuration réessaiera à sa prochaine exécution.

journal.window.access.notice.removed.body = cet élément n’a plus accès.

journal.window.access.notice.still.body = cet élément a toujours accès.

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
    [one] { $name } : { $count } entrée à { $start } (enregistrée par { $recorder })
    [many] { $name } : { $count } d’entrées à { $start } (enregistrées par { $recorder })
   *[other] { $name } : { $count } entrées à { $start } (enregistrées par { $recorder })
}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
    [one] { $name } : { $count } entrée (enregistrée par { $recorder })
    [many] { $name } : { $count } d’entrées (enregistrées par { $recorder })
   *[other] { $name } : { $count } entrées (enregistrées par { $recorder })
}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
    [one] { $name } : { $count } entrée de { $start } à { $end } (enregistrée par { $recorder })
    [many] { $name } : { $count } d’entrées de { $start } à { $end } (enregistrées par { $recorder })
   *[other] { $name } : { $count } entrées de { $start } à { $end } (enregistrées par { $recorder })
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

journal.window.body.empty.workouts.import.resources = si ton journal tourne sur un ordinateur, tu peux aussi importer un export d’Apple Health dans la vue d’importation, ou des données Oura depuis la ligne de commande de cet ordinateur. { $docs_link_start }en savoir plus sur l’importation de données du corps{ $docs_link_end }.

journal.window.body.error.day.detail = Jour non valide

journal.window.body.error.day.invalid = impossible d’utiliser ce jour.

journal.window.body.error.hidden.body = Le corps de la requête doit être un objet JSON

journal.window.body.error.hidden.days.empty = days doit indiquer au moins un jour

journal.window.body.error.hidden.days.list = days doit être une liste de jours

journal.window.body.error.hidden.hidden = hidden doit valoir true ou false

journal.window.body.error.hidden.unreadable = ton journal ne peut pas lire la liste des jours que tu as masqués.

journal.window.body.error.hidden.unreadable.detail = impossible de lire les jours masqués du corps

journal.window.body.error.hidden.unsaved = impossible d’enregistrer cette modification.

journal.window.body.error.invalid.request = impossible d’utiliser l’une de ces valeurs.

journal.window.body.error.limit.integer = limit doit être un entier

journal.window.body.error.limit.minimum = limit doit être supérieur ou égal à 1

journal.window.body.error.month.invalid = Mois non valide

journal.window.body.error.unreadable = la vue corps n’a pas pu lire ton journal.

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

journal.window.body.grid.held.month = {$date}{ $slot1 }· dans un mois couvert par une importation antérieure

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

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = la recherche et la vue des activités l’excluent, et les agents connectés ne peuvent pas y accéder. une nuit qui commence ce jour-là est aussi masquée, même après minuit.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = afficher de nouveau ce jour

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = ton journal n’a pas répondu

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = les données restent masquées si tu les importes ou les synchronises encore.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = la recherche et les agents connectés peuvent encore les retrouver.

journal.window.body.hide.copy.try.again.try.again = réessayer

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = impossible d’afficher de nouveau ce jour. rien n’a changé.

journal.window.body.hide.copy.unhide.unhide = afficher à nouveau

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = ton journal ne peut pas lire la liste des jours que tu as masqués. tous les jours s’affichent ici, et tu ne peux ni les masquer ni les réafficher. d’ici là, la recherche et les agents connectés omettent toutes tes données du corps.

journal.window.body.hide.data.from.day = masquer les données du corps ({ $day })

journal.window.body.hide.data.receipt = les données du corps ({ $day }) sont masquées.

journal.window.body.hide.previous.day.carryover = le reste d’une nuit ou d’un entraînement ({ $hidden_day_link }, un jour que tu as masqué) est aussi masqué ici.

journal.window.body.import.again.apple.health = importe de nouveau les données à partir d’un nouvel export d’Apple Health.

journal.window.body.import.again.dexcom = pas d’importateur pour Dexcom Clarity pour l’instant, donc les données restent en l’état.

journal.window.body.import.again.oura = importe de nouveau les données depuis ton compte Oura.

journal.window.body.import.old.day = une importation{ $slot1 }{$source}{ $slot2 }antérieure contient les données du corps de ce jour, conservées mais non lues ici.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }pour la période{ $slot2 }{$span}, données conservées et non lues ici.{ $slot3 }{$action}

journal.window.body.import.old.month = une importation{ $slot1 }{$source}{ $slot2 }antérieure contient les données du corps pour{ $slot3 }{$month}, conservées mais non lues ici, donc non affichées sur cette page.{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
   [one] { $done_quantity ->
       [one] toujours en cours : { $done_days } sur { $total_days } jour traité.
       [many] toujours en cours : { $done_days } sur { $total_days } jour traité.
       *[other] toujours en cours : { $done_days } sur { $total_days } jour traité.
    }
   [many] { $done_quantity ->
       [one] toujours en cours : { $done_days } sur { $total_days } de jours traités.
       [many] toujours en cours : { $done_days } sur { $total_days } de jours traités.
       *[other] toujours en cours : { $done_days } sur { $total_days } de jours traités.
    }
   *[other] { $done_quantity ->
       [one] toujours en cours : { $done_days } sur { $total_days } jours traités.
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
       [many] arrêt en cours de route : { $done_days } sur { $total_days } jour traité.
       *[other] arrêt en cours de route : { $done_days } sur { $total_days } jour traité.
    }
   [many] { $done_quantity ->
       [one] arrêt en cours de route : { $done_days } sur { $total_days } de jours traités.
       [many] arrêt en cours de route : { $done_days } sur { $total_days } de jours traités.
       *[other] arrêt en cours de route : { $done_days } sur { $total_days } de jours traités.
    }
   *[other] { $done_quantity ->
       [one] arrêt en cours de route : { $done_days } sur { $total_days } jours traités.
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
    [one] de { $first } à { $last } ({ $count } mois)
    [many] de { $first } à { $last } ({ $count } de mois)
   *[other] de { $first } à { $last } ({ $count } mois)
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

journal.window.body.strava.heart = fréq. card. moy.{ $slot1 }{$average}, max{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = fréquence cardiaque moy.{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = fréquence cardiaque max.{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = saisie manuelle

journal.window.body.strava.moving.hours = en mouvement { $hours } h

journal.window.body.strava.moving.minutes = en mouvement { $minutes } min

journal.window.body.strava.moving.time = en mouvement { $hours } h { $minutes } min

journal.window.body.strava.power = puissance moy.{ $slot1 }{$average}{ $slot2 }W, pond.{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = puissance moy.{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = puissance pondérée{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = entraînement

journal.window.body.title.couldn.t.erase.that.workout = impossible d’effacer cet entraînement

journal.window.body.title.couldn.t.move.that.to.the = impossible de mettre cet élément à la corbeille

journal.window.body.title.couldn.t.recover.that.workout = impossible de récupérer cet entraînement

journal.window.body.title.delete.this.workout = supprimer cet entraînement ?

journal.window.body.title.erase.this.workout.now = effacer cet entraînement maintenant ?

journal.window.body.title.moved.to.the.trash = mis à la corbeille

journal.window.body.title.workout.erased.from.your.journal = entraînement effacé de ton journal

journal.window.body.title.workout.recovered = entraînement récupéré

journal.window.body.title.your.journal.didn.t.answer = ton journal n’a pas répondu

journal.window.body.visible.text.nothing.for.this.day = rien pour ce jour.

journal.window.body.visible.text.part.of.this.day.couldn.t = impossible de lire une partie de ce jour.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = ton corps, apporté dans ton journal.

journal.window.body.window.state.text.loading.body.data = chargement des données du corps…

journal.window.body.window.state.text.loading.body.day = chargement des données du corps pour ce jour…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = importer de nouveau un téléchargement Strava ramène cet entraînement. un jour que tu masques reste masqué quand tu le réimportes.

journal.window.body.workout.copy.back.back = retour

journal.window.body.workout.copy.cancel.cancel = annuler

journal.window.body.workout.copy.erase.now.erase.now = effacer maintenant

journal.window.body.workout.copy.move.to.trash.move.to.trash = mettre à la corbeille

journal.window.body.workout.copy.open.trash.open.trash = ouvrir la corbeille

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = l’entraînement quitte ton journal maintenant et ne pourra plus être récupéré.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = l’entraînement quitte ton journal maintenant, reste dans la corbeille, puis est effacé. tu peux le récupérer d’ici là.

journal.window.body.workout.copy.recover.recover = récupérer

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = les activités, résumés et entités qui en découlent ailleurs dans ton journal ne sont pas effacés et peuvent encore le mentionner.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = les activités, résumés et entités qui en découlent ailleurs dans ton journal restent là où ils sont et peuvent encore le mentionner.

journal.window.body.workout.delete.name = supprimer { $workout_name }

journal.window.body.workout.strava.additional.count = { $quantity ->
    [one] en plus, de Strava · { $count }
    [many] en plus, de Strava · { $count }
   *[other] en plus, de Strava · { $count }
}

journal.window.body.workout.strava.figures = chiffres de Strava : { $figures }

journal.window.calendar.note.added = Évènement de calendrier ajouté

journal.window.calendar.note.added.titled = Évènement de calendrier ajouté : { $title }

journal.window.calendar.note.attendee.owner = { $name }, toi

journal.window.calendar.note.attendee.pair = { $attendees } ; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = Calendrier : { $calendar }

journal.window.calendar.note.calendar.account = Calendrier : { $calendar } ({ $account })

journal.window.calendar.note.changed = Évènement de calendrier modifié

journal.window.calendar.note.changed.titled = Évènement de calendrier modifié : { $title }

journal.window.calendar.note.date = { $weekday } { $day } { $month } { $year }

journal.window.calendar.note.invited = Invités : { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
    [one] Invités : { $attendees } ; et { $remaining } autre personne
    [many] Invités : { $attendees } ; et { $remaining } d’autres personnes
   *[other] Invités : { $attendees } ; et { $remaining } autres personnes
}

journal.window.calendar.note.notes = Notes : { $notes }

journal.window.calendar.note.recorded = Enregistré le { $date } à { $time } ({ $offset })

journal.window.calendar.note.removed = Évènement de calendrier retiré

journal.window.calendar.note.removed.titled = Évènement de calendrier retiré : { $title }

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

journal.window.chrome.connection.reconnecting = connexion perdue. reconnexion en cours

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

journal.window.chrome.day.zones.all = les heures de ce jour suivent { $zones }

journal.window.chrome.day.zones.part = certaines heures de ce jour suivent { $zones }

journal.window.chrome.log.read.failed = impossible de lire ce log. recharge pour réessayer.

journal.window.chrome.reload.hint = recharge pour réessayer.

journal.window.chrome.report.action.cancel = annuler

journal.window.chrome.report.action.send = continuer vers l’assistance

journal.window.chrome.report.app.label = app

journal.window.chrome.report.button.label = signaler le problème

journal.window.chrome.report.default.subject = erreur du tableau de bord

journal.window.chrome.report.error.code.label = code d’erreur

journal.window.chrome.report.privacy.note = tu décriras le problème sur le site d’assistance. rien ne quitte ce journal tant que tu n’envoies pas le formulaire là-bas.

journal.window.chrome.report.recent.label = lignes d’erreur récentes

journal.window.chrome.report.route.label = page

journal.window.chrome.report.title = vérifier ce rapport

journal.window.chrome.retry = réessayer

journal.window.chrome.section.error = impossible de charger cette section

journal.window.chrome.still.working = toujours en cours…

journal.window.chrome.unknown.error = une erreur est survenue. recharge pour réessayer.

journal.window.chrome.view.status.document.title = { $view ->
        [agents] agents - journal
        [activities] activités - journal
        [backup] sauvegarde - journal
        [body] corps - journal
        [curation] suggestions - journal
        [entities] entités - journal
        [health] état - journal
        [home] aujourd’hui - journal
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

journal.window.chrome.zone.time = l’heure ({ $label })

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

journal.window.content.activity.field.level = - Niveau d’engagement du dernier segment : { $value }

journal.window.content.activity.field.time = - Heure : { $value }

journal.window.content.activity.hidden = - Masqué : oui

journal.window.content.activity.omitted = Cette entrée ne contient pas tout ce qui est enregistré avec cette activité. La fiche complète de l’activité contient l’ensemble.

journal.window.content.activity.role.attendee = - Personnes présentes : { $names }

journal.window.content.activity.role.heard = - Dans la conversation : { $names }

journal.window.content.activity.role.mentioned = - Personnes mentionnées : { $names }

journal.window.content.activity.role.other = - Participation : { $names }

journal.window.content.activity.role.visible = - À l’écran : { $names }
journal.window.content.activity.role.photo = - D’après une photo : { $names }
journal.window.content.activity.role.camera = - D’après les images de la caméra : { $names }

journal.window.content.activity.saved.relation = Relation enregistrée : { $value }

journal.window.content.activity.topics = Sujets : { $topics }

journal.window.content.activity.untitled = Activité sans titre

journal.window.content.body.attribution = comme { $source } l’a enregistré

journal.window.content.body.attribution.from = comme { $source } l’a enregistré, depuis { $by }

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

journal.window.content.chat.speaker.human = Humain

journal.window.content.chat.speaker.unknown = Inconnu

journal.window.content.chat.speaker.you = Toi

journal.window.content.chat.turn = **{ $speaker } :** { $text }

journal.window.content.desktop.activity.field.app = app : { $value }

journal.window.content.desktop.activity.field.app.id = identifiant de l’app : { $value }

journal.window.content.desktop.activity.field.capability = capacité : { $value }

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

journal.window.content.desktop.activity.field.status = statut : { $value }

journal.window.content.desktop.activity.field.stream = flux de données : { $value }

journal.window.content.desktop.activity.field.title = titre : { $value }

journal.window.content.desktop.activity.field.url = URL : { $value }

journal.window.content.desktop.activity.field.window = fenêtre : { $value }

journal.window.content.desktop.activity.heading = activité du bureau

journal.window.content.document.absent = Non précisé dans ce document

journal.window.content.document.asset.unnamed = Actif sans nom

journal.window.content.document.detail.applies = S’applique à : { $value }

journal.window.content.document.detail.timing = Moment : { $value }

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

journal.window.content.event.heading.planned = ### { $kind } (prévu) : { $title }

journal.window.content.event.participants.occurred = **Participants :** { $names }

journal.window.content.event.participants.planned = **Participants attendus :** { $names }

journal.window.content.event.time.occurred = **Heure effective :** { $start }

journal.window.content.event.time.occurred.range = **Horaire effectif :** { $start } - { $end }

journal.window.content.event.time.scheduled = **Heure prévue :** { $start }

journal.window.content.event.time.scheduled.range = **Horaire prévu :** { $start } - { $end }

journal.window.content.event.type.default = Évènement

journal.window.content.import.attendees = Participants : { $attendees }

journal.window.content.import.book.by = ## { $book }, par { $author }

journal.window.content.import.book.unknown = Livre inconnu

journal.window.content.import.duration.min = { $minutes } min

journal.window.content.import.event.untitled = Évènement sans titre

journal.window.content.import.links = Liens : { $links }

journal.window.content.import.loc = Emplacement { $location }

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

journal.window.content.protected.video.body = Une fenêtre de { $service } était à l’écran pendant environ { $duration }, alors que la réception (écran et audio) était en pause.

journal.window.content.protected.video.body.app = Une fenêtre de { $service } était à l’écran dans { $app } pendant environ { $duration }, alors que la réception (écran et audio) était en pause.

journal.window.content.protected.video.body.app.title = Une fenêtre de { $service } intitulée "{ $title }" était à l’écran dans { $app } pendant environ { $duration }, alors que la réception (écran et audio) était en pause.

journal.window.content.protected.video.body.title = Une fenêtre de { $service } intitulée "{ $title }" était à l’écran pendant environ { $duration }, alors que la réception (écran et audio) était en pause.

journal.window.content.protected.video.heading = ## Vidéo protégée : { $service }

journal.window.content.protected.video.minutes = {
    $quantity ->
        [one] { $quantity } minute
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

journal.window.content.workout.heading = ## Entraînement Strava : { $name }

journal.window.content.workout.hr.avg = fréquence cardiaque moyenne de { $avg } bpm

journal.window.content.workout.hr.avg.max = fréquence cardiaque moyenne de { $avg } bpm, maximale de { $max } bpm

journal.window.content.workout.hr.max = fréquence cardiaque maximale de { $max } bpm

journal.window.content.workout.more = autres données Strava :

journal.window.content.workout.moving = { $duration } en mouvement

journal.window.content.workout.name.default = entraînement

journal.window.content.workout.power.avg = puissance moyenne de { $avg } W

journal.window.content.workout.power.avg.weighted = puissance moyenne de { $avg } W, pondérée de { $weighted } W

journal.window.content.workout.power.weighted = puissance pondérée de { $weighted } W

journal.window.content.workout.recorded = comme Strava l’a enregistré : { $details }

journal.window.content.workout.started = début : { $time }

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

journal.window.home.action.open.it = l’ouvrir →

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

journal.window.home.activity.source.phrase.named = depuis ton appareil{ $slot1 }({ $kind }),{ $slot2 }{ $device }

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

journal.window.home.attention.heading = en attente de toi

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

journal.window.home.body.time.with.day = { $time }{ $slot1 }le{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = le résumé d’hier est généralement rédigé d’ici 10 h.

journal.window.home.briefing.late.hour.count = { $quantity ->
    [one] il a { $hours } h de retard.
    [many] il a { $hours } h de retard.
   *[other] il a { $hours } h de retard.
}

journal.window.home.briefing.written.timestamp = rédigé à { $written_at }

journal.window.home.button.label.show.all = tout afficher →

journal.window.home.button.label.try.again = Réessayer

journal.window.home.connections.events.count = { $quantity ->
    [one] { $count } évènement
    [many] { $count } d’évènements
   *[other] { $count } évènements
}

journal.window.home.connections.evidence.transcription = transcrit ainsi : "{ $label }"

journal.window.home.connections.horizon.day = les connexions liées à des moments passés au même endroit ne remontent que jusqu’à { $day }.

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
    [one] { $count } moment · le plus récent : { $day }
    [many] { $count } de moments · le plus récent : { $day }
   *[other] { $count } moments · le plus récent : { $day }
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

journal.window.home.device.paired.awaiting = l’app solstone sur{ $slot1 }{ $name }{ $slot2 }est associée. ce que tu partages avec elle arrive dans ton journal environ toutes les 5 min.

journal.window.home.disclosure.label.what.this.summary.covers = ce que couvre ce résumé

journal.window.home.download.speech.progress = téléchargement du modèle de reconnaissance vocale · { $downloaded_gb } Go sur { $total_gb } Go

journal.window.home.download.thinking.progress = téléchargement du modèle local · { $downloaded_gb } Go sur { $total_gb } Go

journal.window.home.first.segment.arrived = ton premier segment{ $slot1 }({ $time }) est arrivé.

journal.window.home.first.segment.pending = ton premier segment{ $slot1 }({ $time }) est arrivé. la réflexion ne l’a pas encore rattrapé.

journal.window.home.first.segment.read = ton premier segment{ $slot1 }({ $time }) est arrivé. la réflexion l’a lu.

journal.window.home.health.age.just.now = à l’instant

journal.window.home.health.attention.count = { $quantity ->
    [one] 1 élément à vérifier
    [many] { $count } d’éléments à vérifier
   *[other] { $count } éléments à vérifier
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

journal.window.home.health.residue.headline = rien à vérifier pour l’instant.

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
    [one] impossible de lire { $count } fichier d’éléments du journal.
    [many] impossible de lire { $count } de fichiers d’éléments du journal.
   *[other] impossible de lire { $count } fichiers d’éléments du journal.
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

journal.window.home.integrity.issue.search.prune.guarded = la recherche conserve encore des entrées pour les jours retirés.

journal.window.home.integrity.issue.search.repeated.rebuild = la recherche a dû se reconstruire plus d’une fois cette semaine.

journal.window.home.integrity.issue.zero.byte = { $quantity ->
    [one] { $count } fichier d’origine est vide sur le disque.
    [many] { $count } de fichiers d’origine sont vides sur le disque.
   *[other] { $count } fichiers d’origine sont vides sur le disque.
}

journal.window.home.integrity.not.checked.yet = aucune vérification de l’intégrité n’a encore eu lieu.

journal.window.home.integrity.unavailable = impossible de lire la dernière vérification de l’intégrité.

journal.window.home.languages.unsupported.body = { $language } nous tient à cœur, et nous travaillons à le prendre entièrement en charge. les boutons et menus ici ne changent pas avec le réglage de langue de ton journal ; ils suivent la langue de ton ordinateur quand tu ouvres cette vue depuis l’app journal ou, sur linux, en lançant "solstone journal open". la transcription de la parole en { $language } n’est pas encore prête, donc ces transcriptions ne seront pas lisibles.

journal.window.home.languages.unsupported.heading = solstone est maintenant en { $language }

journal.window.home.languages.unsupported.tell = nous aimerions savoir ce qui fonctionne ou non pour toi. dis-le-nous quand tu veux avec "faire un signalement" dans l’assistance.

journal.window.home.link.label.all.connections = toutes les connexions →

journal.window.home.link.label.cancel.on.the.thinking.page = annuler sur la page de réflexion →

journal.window.home.link.label.check.journal.status = vérifier l’état du journal →

journal.window.home.link.label.check.system.health = vérifier l’état du système →

journal.window.home.link.label.health = état du système →

journal.window.home.link.label.name.voices.in.speakers = nommer les voix dans les intervenants →

journal.window.home.link.label.other.agents.and.pairing.codes = autres agents et codes d’association →

journal.window.home.link.label.pair.a.device = associer un appareil →

journal.window.home.link.label.try.again.on.the.thinking.page = réessayer sur la page de réflexion →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
        [one] couvre { $processed_segments } sur { $batch_segments } entrée et { $processed_activities } sur { $batch_activities } { $activity_quantity ->
            [one] activité
            [many] d’activités
           *[other] activités
        } de cette mise à jour.
        [many] couvre { $processed_segments } sur { $batch_segments } d’entrées et { $processed_activities } sur { $batch_activities } { $activity_quantity ->
            [one] activité
            [many] d’activités
           *[other] activités
        } de cette mise à jour.
       *[other] couvre { $processed_segments } sur { $batch_segments } entrées et { $processed_activities } sur { $batch_activities } { $activity_quantity ->
            [one] activité
            [many] d’activités
           *[other] activités
        } de cette mise à jour.
    }

journal.window.home.narrative.coverage.clock = c’est le moment où ton journal les a traitées, pas celui où elles ont eu lieu.

journal.window.home.narrative.coverage.overlap = les entrées peuvent se chevaucher ; ce résumé ne couvre pas toute la journée.

journal.window.home.narrative.coverage.started = inclut les entrées traitées depuis { $start_time }.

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

journal.window.home.needs.voice.damaged = impossible de lire ta voix enregistrée. retire-la dans les intervenants, puis réapprends-la au journal.

journal.window.home.needs.voice.declined.template = ta voix n’est pas encore configurée. ton journal la cherche à nouveau après{ $slot1 }{ $date }, ou tu peux la lui apprendre.

journal.window.home.needs.voice.needs.more.audio = ta voix n’est pas encore configurée. ton journal la cherche chaque jour, ou tu peux la lui apprendre maintenant.

journal.window.home.needs.voice.next.look.date = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = ta voix n’est pas encore configurée. pour l’instant, tes propos sont surtout brefs ou mêlés à d’autres voix, donc la lui apprendre aide le plus.

journal.window.home.needs.voice.unusable = impossible de configurer ta voix à partir de ce qui est là. apprends-la au journal dans les intervenants.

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
    [one] le traitement des documents n’a pas abouti.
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
    [one] le traitement des documents n’a pas pu démarrer.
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

journal.window.home.originals.copy.card.loading = chargement des originaux…

journal.window.home.originals.copy.card.subhead = originaux audio et vidéo marqués pour suppression et éléments laissés par une suppression inachevée. rien de ce qui est marqué ici n’est supprimé sans ton accord.

journal.window.home.originals.copy.card.support = demander de l’aide à l’assistance

journal.window.home.originals.copy.card.too.large = les détails de suppression de cet élément sont trop volumineux pour être examinés ici.

journal.window.home.originals.copy.card.unavailable = impossible de charger la liste.

journal.window.home.originals.copy.confirm.cancel = annuler

journal.window.home.originals.copy.confirm.go.trash = mettre à la corbeille

journal.window.home.originals.copy.confirm.recover.body = cela termine toutes les suppressions interrompues. les originaux encore présents reviennent dans leur segment. les autres restent supprimés, et ceux que tes paramètres de conservation ont marqués sont dans la corbeille.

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

journal.window.home.originals.copy.done.unknown = la suppression s’est arrêtée avant que le résultat puisse être confirmé. impossible de savoir ce qui a été supprimé ou non.

journal.window.home.originals.copy.failed.badge = inachevé

journal.window.home.originals.copy.failed.body = une suppression que tu as lancée s’est interrompue. la terminer remet en place les originaux pas encore supprimés. les autres restent supprimés.

journal.window.home.originals.copy.failed.finish = terminer la suppression

journal.window.home.originals.copy.operation.completed = suppression terminée.

journal.window.home.originals.copy.operation.held = la suppression n’est pas entièrement terminée.

journal.window.home.originals.copy.operation.record.unavailable = le relevé de suppression est indisponible.

journal.window.home.originals.copy.operation.refused = la suppression n’a pas démarré.

journal.window.home.originals.copy.operation.running = suppression en cours.

journal.window.home.originals.copy.operation.stop = arrêter la suppression

journal.window.home.originals.copy.operation.stop.pending = demande d’arrêt en cours.

journal.window.home.originals.copy.operation.stopping = arrêt demandé. en attente de la fin du travail.

journal.window.home.originals.copy.operation.submitting = envoi de ta demande de suppression.

journal.window.home.originals.copy.operation.unavailable = impossible de vérifier le résultat actuel.

journal.window.home.originals.copy.operation.unknown = impossible de savoir ce qui a été supprimé et ce qui ne l’a pas été.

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
    [one] effacement prévu { $erase_day }. la place qu’il occupe sera alors libérée. tu peux l’effacer plus tôt depuis la corbeille.
    [many] effacement prévu { $erase_day }. la place qu’ils occupent sera alors libérée. tu peux les effacer plus tôt depuis la corbeille.
   *[other] effacement prévu { $erase_day }. la place qu’ils occupent sera alors libérée. tu peux les effacer plus tôt depuis la corbeille.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    [one] la place qu’il occupe sera libérée quand il sera effacé de la corbeille.
    [many] la place qu’ils occupent sera libérée quand ils seront effacés de la corbeille.
   *[other] la place qu’ils occupent sera libérée quand ils seront effacés de la corbeille.
}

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
    [one] si tu le supprimes, rien d’autre n’est supprimé.
    [many] si tu les supprimes, rien d’autre n’est supprimé.
   *[other] si tu les supprimes, rien d’autre n’est supprimé.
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

journal.window.home.status.backup.attention = la sauvegarde chiffrée est à vérifier.

journal.window.home.status.backup.auth.failed = impossible d’ouvrir la destination de ta sauvegarde avec la clé de sauvegarde. vérifie la sauvegarde sur la page d’état.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · rien d’ajouté pour l’instant

journal.window.home.status.device.quiet = { $device } · calme depuis { $age }

journal.window.home.status.device.turned.away = { $device } · envois refusés

journal.window.home.status.devices.awaiting.count = { $quantity ->
    [one] { $count } appareil sans ajout pour l’instant
    [many] { $count } d’appareils sans ajout pour l’instant
   *[other] { $count } appareils sans ajout pour l’instant
}

journal.window.home.status.devices.none = aucun appareil n’est encore associé.

journal.window.home.status.devices.pair = associer un appareil

journal.window.home.status.headline.quiet = tout est calme pour l’instant

journal.window.home.status.headline.ready.empty = ton journal est prêt

journal.window.home.status.headline.uncertain = impossible de tout confirmer pour l’instant

journal.window.home.status.import.action = vérifier et confirmer

journal.window.home.status.import.more.count = { $quantity ->
    [one] { $count } de plus
    [many] { $count } de plus
   *[other] { $count } de plus
}

journal.window.home.status.import.ready = { $source } · à examiner

journal.window.home.status.import.swept.note = ton journal retire la copie en attente une heure après son arrivée.

journal.window.home.status.import.waiting.note = à examiner avant de commencer.

journal.window.home.status.search.attention = la recherche est à vérifier.

journal.window.home.status.service.restarting = { $service } s’arrête et redémarre sans cesse.

journal.window.home.status.service.stopped = { $service } s’est arrêté et n’a pas redémarré de lui-même.

journal.window.home.status.transcripts.today = voir aujourd’hui dans souvenirs

journal.window.home.text.backup.status.is.unavailable = l’état de la sauvegarde est indisponible.

journal.window.home.text.no.time.measured = aucune durée mesurée

journal.window.home.text.originals.the.list.couldn.t.be = originaux · impossible de charger la liste.

journal.window.home.text.queued.work.status.is.unavailable = l’état des tâches en file d’attente est indisponible.

journal.window.home.text.service.status.is.unavailable = l’état du service est indisponible.

journal.window.home.text.the.backup.key.couldn.t.open = clé de sauvegarde : impossible d’ouvrir ta destination. vérifie la sauvegarde dans l’état du système.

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

journal.window.home.today.experiences.note = les expériences d’aujourd’hui sont regroupées une fois la journée terminée.

journal.window.home.today.facets.measured.count = { $quantity ->
    [one] temps par facette · mesuré pour { $measured_count } sur { $activity_count } activité
    [many] temps par facette · mesuré pour { $measured_count } sur { $activity_count } d’activités
   *[other] temps par facette · mesuré pour { $measured_count } sur { $activity_count } activités
}

journal.window.home.visible.text.add.your.phone = ajouter ton téléphone

journal.window.home.visible.text.and.authenticate = et authentifie-toi.

journal.window.home.visible.text.choose.another.way.when.you.re = choisis une autre option quand tu veux. ton journal garde tout d’ici là.

journal.window.home.visible.text.connect.an.agent = connecter un agent

journal.window.home.visible.text.connections.are.unavailable.right.now = les connexions sont indisponibles pour l’instant.

journal.window.home.visible.text.connections.found.in.your.journal = connexions trouvées dans ton journal

journal.window.home.visible.text.couldn.t.be.written.out = n’a pas pu être transcrit.

journal.window.home.visible.text.downloading.the.local.model = téléchargement du modèle local

journal.window.home.visible.text.downloading.the.speech.model = téléchargement du modèle de reconnaissance vocale

journal.window.home.visible.text.from = du

journal.window.home.visible.text.from.your.devices.and.apps = depuis tes appareils et tes apps

journal.window.home.visible.text.hasn.t.been.written.out.yet = n’a pas encore été transcrit.

journal.window.home.visible.text.it.appears.here.as.text = ça s’affiche ici en texte.

journal.window.home.visible.text.leave.out.of.this.week = exclure de cette semaine

journal.window.home.visible.text.left.out.of.this.week = hors de cette semaine ·

journal.window.home.visible.text.loading.your.week = chargement de ta semaine…

journal.window.home.visible.text.next = suivant

journal.window.home.visible.text.no.direct.connections.yet = aucune connexion directe pour l’instant.

journal.window.home.visible.text.no.named.connections.yet = aucune connexion nommée pour l’instant.

journal.window.home.visible.text.no.speech.was.found.in.the = aucune parole détectée dans le segment du

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = rien de la journée d’hier à résumer.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = rien de la journée d’hier n’a été résumé.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = aucun contenu sonore n’est encore arrivé dans ton journal. active le microphone dans l’app solstone pour essayer.

journal.window.home.visible.text.often.around.events.only = souvent autour de toi, évènements seuls

journal.window.home.visible.text.on.your.calendar.only = uniquement dans ton calendrier

journal.window.home.visible.text.on.your.journal.s.computer.run = sur l’ordinateur de ton journal, lance :

journal.window.home.visible.text.only.this.week.changes.the.memory = seule cette semaine change. le souvenir reste dans ton journal.

journal.window.home.visible.text.opens.where.it.came.from.so = ouvre la source pour que tu puisses vérifier.

journal.window.home.visible.text.previous = précédent

journal.window.home.visible.text.say.a.sentence.out.loud = prononce une phrase à voix haute

journal.window.home.visible.text.some.source.material.was.unavailable = certaines sources étaient indisponibles :

journal.window.home.visible.text.speech.from = les paroles du

journal.window.home.visible.text.the.local.model.didn.t.finish = le téléchargement du modèle local ne s’est pas terminé.

journal.window.home.visible.text.the.segment.from = le segment du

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

journal.window.home.vitals.last.reached.timestamp = a atteint ton journal pour la dernière fois { $last_reached_at }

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

journal.window.home.week.days.heading = jour par jour

journal.window.home.week.days.unreadable = impossible de lire quelque chose{ $slot1 }de{ $slot2 }{ $days }.

journal.window.home.week.days.unready = { $quantity ->
    [one] { $days } n’était pas prêt à temps.
    [many] { $days } n’étaient pas prêts à temps.
   *[other] { $days } n’étaient pas prêts à temps.
}

journal.window.home.week.end = voilà pour la semaine.

journal.window.home.week.intro.empty = rien de cette semaine ne figure sur cette page.

journal.window.home.week.intro.memories = { $quantity ->
    [one] ta semaine, un souvenir d’un jour.
    [many] ta semaine, un souvenir pour chacun des { $count } de jours.
   *[other] ta semaine, un souvenir pour chacun des { $count } jours.
}

journal.window.home.week.leave.out.apply.failed = impossible de l’exclure. rien n’a changé.

journal.window.home.week.leave.out.undo.failed = impossible de rétablir ça. rien n’a changé.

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

journal.window.home.week.navigation.today = aujourd’hui

journal.window.home.week.peek.briefing = du résumé quotidien pour{ $slot1 }{ $day }

journal.window.home.week.peek.moment = ouvrir ce moment →

journal.window.home.week.peek.thinking = l’ouvrir dans la réflexion →

journal.window.home.week.said.heading = tes paroles

journal.window.home.week.said.leave.out.scope = seule cette semaine change. tes paroles restent dans ton journal.

journal.window.home.week.said.open = ouvrir là où tu l’as dit →

journal.window.home.week.said.unreadable = impossible de lire la liste "tes paroles".

journal.window.home.week.source.link = source

journal.window.home.week.title.current = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.week.title.with.year = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = semaine du{ $slot1 }{ $day }{ $slot2 }{ $month },{ $slot3 }impossible à lire.

journal.window.home.week.unreadable.with.year = impossible de lire la semaine du{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }.

journal.window.home.welcome.first.week.framing = la plupart de ce que ton journal garde devient utile au bout d’environ une semaine, quand il a assez de tes journées pour montrer des tendances. pour l’instant, voici ce qui se passe déjà :

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = l’état de la sauvegarde est indisponible pour l’instant.

journal.window.home.window.explanation.choose.where.the.thinking.happens = choisir où se fait la réflexion

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = impossible de remettre ça. rien n’a changé.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = impossible d’exclure ça. rien n’a changé.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = impossible d’actualiser le récit. dernier état connu affiché.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = impossible d’actualiser l’état du service. dernier état connu affiché.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = terminer la configuration du traitement confidentiel

journal.window.home.window.explanation.finish.setting.up.local.thinking = terminer la configuration de la réflexion locale

journal.window.home.window.explanation.finish.setting.up.your.own.model = terminer la configuration de ton propre modèle

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = l’état des tâches en attente est indisponible pour l’instant.

journal.window.home.window.explanation.reload.to.try.again = recharge pour réessayer.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = l’état du service est indisponible pour l’instant.

journal.window.home.window.explanation.this.is.where.your.day.comes = c’est ici que ta journée prend forme : ce qui s’est passé, mis par écrit, et les personnes et choses concernées. les sections apparaissent à mesure que ce que tu partages avec l’app solstone arrive dans ton journal.

journal.window.home.window.explanation.time.in.each.facet = temps par facette

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = le résumé d’hier s’affichera ici une fois le traitement confidentiel configuré.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = le résumé d’hier s’affichera ici une fois la réflexion locale configurée.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = le résumé d’hier s’affichera ici dès que tu auras choisi où se fait la réflexion.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = le résumé d’hier s’affichera ici une fois ton propre modèle configuré.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = le résumé d’hier s’affiche ici le lendemain matin de l’arrivée de quelque chose dans ton journal.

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

journal.window.loading.more = chargement de plus…

journal.window.loading.network = chargement des appareils…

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

journal.window.more.coverage.start = depuis le { $date }

journal.window.more.entities.count = { $quantity ->
    [one] { $count } entité conservée
    [many] { $count } d’entités conservées
   *[other] { $count } entités conservées
}

journal.window.more.field.label.filter.views = filtrer les vues

journal.window.more.field.placeholder.type.to.filter.views = saisis du texte pour filtrer les vues

journal.window.more.group.runs = fonctionnement du journal

journal.window.more.group.shape = ce que tu affines

journal.window.more.imports.count = { $quantity ->
    [one] 1 importation
    [many] { $count } d’importations
   *[other] { $count } importations
}

journal.window.more.items.count = { $quantity ->
        [one] { $count } élément
        [many] { $count } d’éléments
       *[other] { $count } éléments
    }

journal.window.more.page.heading.more = plus

journal.window.more.pin.status.action.pin = { $view ->
        [agents] épingler les agents dans la barre latérale
        [activities] épingler les activités dans la barre latérale
        [backup] épingler la sauvegarde dans la barre latérale
        [body] épingler le corps dans la barre latérale
        [curation] épingler les suggestions dans la barre latérale
        [entities] épingler les entités dans la barre latérale
        [health] épingler l’état dans la barre latérale
        [home] épingler aujourd’hui dans la barre latérale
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
        [home] désépingler aujourd’hui de la barre latérale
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

journal.window.more.text.not.set.up.yet = pas encore configurée

journal.window.more.text.nothing.to.review = rien à vérifier

journal.window.more.text.nothing.yet = rien pour l’instant

journal.window.more.tooltip.always.in.the.side.rail = toujours dans la barre latérale

journal.window.more.visible.text.couldn.t.save.that.try.again = impossible d’enregistrer. réessaie.

journal.window.more.visible.text.every.view.your.journal.has.what = toutes les vues de ton journal, ce qu’elles affichent et d’où vient leur contenu.

journal.window.more.visible.text.no.views.match.that = aucune vue ne correspond.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = corriger et organiser ce qu’il garde

journal.window.more.window.explanation.set.it.up.and.keep.it = le configurer et le maintenir en fonctionnement

journal.window.more.window.explanation.what.your.journal.keeps = ce que ton journal garde

journal.window.more.window.explanation.your.days.as.your.journal.holds = tes journées, telles que ton journal les garde

journal.window.pin.offer.action.pin = { $view ->
        [body] épingler la vue corps
        [map] épingler la carte
        [speakers] épingler les intervenants
       *[other] épingler { $view_name }
    }

journal.window.pin.offer.body.text = ton journal contient maintenant des entrées dans la vue corps.

journal.window.pin.offer.experiences.text = ton journal contient maintenant des expériences.

journal.window.pin.offer.import.apple.text = l’exportation de tes données Apple Health a ajouté des entrées dans la vue corps.

journal.window.pin.offer.import.strava.text = l’exportation de tes données Strava a ajouté des entrées dans la vue corps.

journal.window.pin.offer.items.text = ton journal contient maintenant des éléments à parcourir par type.

journal.window.pin.offer.map.location.text = ton journal contient maintenant de la localisation sur la carte.

journal.window.pin.offer.map.text = ton journal contient maintenant des lieux sur la carte.

journal.window.pin.offer.not.now = pas maintenant

journal.window.pin.offer.open.body = ouvrir la vue corps

journal.window.pin.offer.pinned = { $view ->
        [body] la vue corps est épinglée.
        [map] la carte est épinglée.
        [speakers] les intervenants sont épinglés.
       *[other] épinglage effectué : { $view_name }.
    }

journal.window.pin.offer.speakers.named.text = ton journal contient maintenant des voix dans la page des intervenants.

journal.window.pin.offer.speakers.text = ton journal a maintenant des voix sans nom dans les intervenants.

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

journal.window.search.agent.entity.attached = issu des personnes et projets de ton journal

journal.window.search.agent.entity.detected = issu des personnes et projets de ton journal

journal.window.search.agent.event = évènement

journal.window.search.agent.event.transcript = transcription d’évènement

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

journal.window.search.agent.observation = issu des personnes et projets de ton journal

journal.window.search.agent.possible.names = noms possibles

journal.window.search.agent.protected.video = vidéo protégée

journal.window.search.agent.pulse = pouls

journal.window.search.agent.reflection = réflexion

journal.window.search.agent.screen = écran

journal.window.search.agent.screen.text = texte à l’écran

journal.window.search.agent.screenshot.transcript = transcription de capture d’écran

journal.window.search.agent.sense = analyse du segment

journal.window.search.agent.session.review = revue de session

journal.window.search.agent.story = récit

journal.window.search.agent.topics = sujets

journal.window.search.banner.absent = ton journal n’a pas encore créé son index de recherche.

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
    [one] ton journal n’a pas encore créé son index de recherche (1 entrée en attente).
    [many] ton journal n’a pas encore créé son index de recherche ({ $waiting } d’entrées en attente).
   *[other] ton journal n’a pas encore créé son index de recherche ({ $waiting } entrées en attente).
}

journal.window.search.banner.behind = la recherche n’est pas encore à jour avec ton journal. certains résultats peuvent ne pas être à jour.

journal.window.search.banner.behind.changes = { $changes_quantity ->
    [one] la recherche est en train de rattraper 1 modification. certains résultats ne sont peut-être pas encore à jour.
    [many] la recherche est en train de rattraper { $changes } de modifications. certains résultats ne sont peut-être pas encore à jour.
   *[other] la recherche est en train de rattraper { $changes } modifications. certains résultats ne sont peut-être pas encore à jour.
}

journal.window.search.banner.build.action = créer l’index de recherche

journal.window.search.banner.failing = l’index de recherche rencontre un problème. les résultats peuvent être incomplets ou indisponibles.

journal.window.search.banner.open.status = ouvrir l’état

journal.window.search.banner.rebuilding = création de l’index de recherche…

journal.window.search.banner.rebuilding.progress = création de l’index de recherche… (entrées indexées : { $indexed } sur { $discovered })

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
    [one] création de l’index de recherche… (1 entrée en attente)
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
        [one] { $shown_count } meilleur résultat sur { $match_count } résultat pour ce jour.
        [many] { $shown_count } de meilleurs résultats sur { $match_count } résultat pour ce jour.
        *[other] { $shown_count } meilleurs résultats sur { $match_count } résultat pour ce jour.
    }
    [many] { $shown_quantity ->
        [one] { $shown_count } meilleur résultat sur { $match_count } de résultats pour ce jour.
        [many] { $shown_count } de meilleurs résultats sur { $match_count } de résultats pour ce jour.
        *[other] { $shown_count } meilleurs résultats sur { $match_count } de résultats pour ce jour.
    }
    *[other] { $shown_quantity ->
        [one] { $shown_count } meilleur résultat sur { $match_count } résultats pour ce jour.
        [many] { $shown_count } de meilleurs résultats sur { $match_count } résultats pour ce jour.
        *[other] { $shown_count } meilleurs résultats sur { $match_count } résultats pour ce jour.
    }
}

journal.window.search.date.from = du

journal.window.search.date.invalid = choisis une date de fin au moins égale à la date de début.

journal.window.search.date.range = plage de dates

journal.window.search.date.through = jusqu’au

journal.window.search.entry.as.indexed = à la dernière indexation

journal.window.search.entry.close = fermer l’entrée

journal.window.search.entry.loading = chargement de l’entrée…

journal.window.search.entry.open = lire l’entrée trouvée

journal.window.search.entry.reindexed = ce fichier a été réindexé après ta recherche. son contenu peut différer du résultat

journal.window.search.entry.stored.record = l’élément conservé

journal.window.search.glow.label = lueur
journal.window.search.glow.modality.front = caméra avant
journal.window.search.glow.modality.rear = caméra arrière
journal.window.search.glow.modality.typed = texte saisi
journal.window.search.glow.open = ouvrir la lueur
journal.window.search.heading = rechercher dans ton journal

journal.window.search.hit.names = noms

journal.window.search.link.agents = ouvrir dans les agents

journal.window.search.link.day = ouvrir ce jour →

journal.window.search.link.entity = ouvrir l’entité

journal.window.search.link.map = ouvrir sur la carte

journal.window.search.link.transcript = ouvrir dans souvenirs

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

journal.window.search.response.agent.name = le nom de l’agent ne peut pas être vide ni contenir un chemin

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

journal.window.search.response.read.suffix = retire le suffixe { $slot1 } du résultat de recherche avant de lire un chemin

journal.window.search.response.search.failed = impossible de lancer la recherche dans ton journal pour l’instant.

journal.window.search.response.segment.invalid = clé de segment non valide

journal.window.search.status.details = détails

journal.window.search.status.empty.query = saisis un mot ou une expression à rechercher dans ton journal.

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

journal.window.search.status.progress.all.days = recherche toujours en cours…{ $slot1 }{ $seconds }{ $slot2 }s. un seul jour va en général bien plus vite.

journal.window.search.status.relaxed = aucun résultat ne correspond exactement à ta recherche. voici des résultats plus larges.

journal.window.search.status.retry = réessayer

journal.window.search.status.search.failed.other = impossible de chercher dans ton journal.{ $slot1 }{ $detail }

journal.window.shared.api.authentication.required = Authentification requise

journal.window.shared.api.malformed.response = Réponse du serveur mal formée

journal.window.shared.api.request.failed = ça n’a pas fonctionné. réessaie dans un instant.

journal.window.shared.api.request.failed.http = Échec de la requête (HTTP{ $slot1 }{ $http_status })

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = impossible de terminer cette demande.

journal.window.shared.app.disclosure.label.show.details = afficher les détails

journal.window.shared.app.label.try.now = Essayer maintenant

journal.window.shared.app.notice.background.task = tâche en arrière-plan ·{ $slot1 }{ $app_name }

journal.window.shared.app.notification.segments = { $count }{ $slot1 }segments

journal.window.shared.app.notification.title = Notification

journal.window.shared.app.request.failed = ça n’a pas fonctionné. réessaie dans un instant.

journal.window.shared.write.unconfirmed = impossible de confirmer un de tes changements. il est peut-être déjà fait, alors vérifie avant de réessayer.

journal.window.shared.write.not.sent = un de tes changements n’a pas été enregistré. réessaie.

journal.window.shared.write.again.question = un changement précédent ici est peut-être déjà passé, ou peut encore passer. faire quand même le nouveau changement ?

journal.window.shared.write.again.action = faire le nouveau changement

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

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = il sera ensuite retiré de tes sauvegardes.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = il sera retiré de tes sauvegardes quand tu reprendras la sauvegarde.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = ils seront ensuite retirés de tes sauvegardes.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = ils seront retirés de tes sauvegardes quand tu reprendras la sauvegarde.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = restaurer ton journal depuis une sauvegarde ne le récupérera plus. tes sauvegardes restent en place avec tout le reste.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = restaurer ton journal depuis une sauvegarde ne les récupérera plus. tes sauvegardes restent en place avec tout le reste.

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = ton journal n’a pas pu vérifier tes sauvegardes à l’instant ; il les laisse donc telles quelles. pour le retirer aussi de tes sauvegardes, attends et efface-le plus tard.

journal.window.shared.console.link.message.count = { $quantity ->
    [one] message système ({ $count })
    [many] messages système ({ $count })
   *[other] messages système ({ $count })
}

journal.window.shared.console.link.unread.count = { $quantity ->
    [one] message système, { $count } non lu
    [many] messages système, { $count } non lus
   *[other] messages système, { $count } non lus
}

journal.window.shared.console.snapshot.message.count = { $quantity ->
    [one] instantané de { $count } message système
    [many] instantané de { $count } de messages système
   *[other] instantané de { $count } messages système
}

journal.window.shared.date.format.day.time = { $day }{ $slot1 }à { $time }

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

journal.window.shared.day.grid.range.cleared = période effacée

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
    [one] enregistrement avec audio : { $count }
    [many] enregistrements avec audio : { $count }
   *[other] enregistrements avec audio : { $count }
}

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
    [one] propos fourni pour apprendre ta voix : { $count }
    [many] propos fournis pour apprendre ta voix : { $count }
   *[other] propos fournis pour apprendre ta voix : { $count }
}

journal.window.shared.gate.drawer.median.length = durée médiane

journal.window.shared.gate.drawer.open.label = pourquoi pas encore ?

journal.window.shared.gate.drawer.statement.median.required.seconds = durée médiane des propos : { $observed } s, minimum requis : { $minimum } s

journal.window.shared.gate.drawer.statement.median.seconds = durée médiane des propos : { $observed } s

journal.window.shared.gate.drawer.statement.median.unavailable = durée médiane des propos indisponible

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = durée médiane des propos indisponible, minimum requis : { $minimum } s

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
    [one] { $observed } propos plus long pour l’instant. minimum requis : { $minimum_quantity ->
        [one] { $minimum }
        [many] { $minimum }
        *[other] { $minimum }
    }
    [many] { $observed } de propos plus longs pour l’instant. minimum requis : { $minimum_quantity ->
        [one] { $minimum }
        [many] { $minimum }
        *[other] { $minimum }
    }
    *[other] { $observed } propos plus longs pour l’instant. minimum requis : { $minimum_quantity ->
        [one] { $minimum }
        [many] { $minimum }
        *[other] { $minimum }
    }
}

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
    [one] { $observed } propos plus long pour l’instant
    [many] { $observed } de propos plus longs pour l’instant
   *[other] { $observed } propos plus longs pour l’instant
}

journal.window.shared.gate.drawer.threshold = minimum requis : { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = choisis des propos plus longs quand tu apprends ta voix au journal.

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = choisis des propos où tu es la seule personne à parler.

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = apprends encore au journal quelques-uns de tes propos plus longs.

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = les caractéristiques de la voix sont encore trop dispersées

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = tu as assez appris ta voix au journal pour l’enregistrer.

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.entity.type.person = personne

journal.window.shared.entity.type.company = entreprise

journal.window.shared.entity.type.project = projet

journal.window.shared.entity.type.tool = outil

journal.window.shared.entity.type.place = lieu

journal.window.shared.entity.type.other = autre

journal.window.shared.import.item.kind.conversation = conversation

journal.window.shared.import.item.kind.document = document

journal.window.shared.import.item.kind.message = message

journal.window.shared.import.item.kind.messages = messages

journal.window.shared.import.item.kind.note = note

journal.window.shared.import.item.kind.photo = photo

journal.window.shared.import.item.kind.screenshot = capture d’écran

journal.window.shared.import.item.kind.social = réseaux sociaux

journal.window.shared.import.item.kind.transcript = transcription

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.email = e-mail

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.facebook = Facebook

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.imported = importation

journal.window.shared.import.item.source.linkedin = LinkedIn

journal.window.shared.import.item.source.mem = Mem

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = aucun texte disponible

journal.window.shared.mount.workspace.button.label.try.again = réessayer

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = impossible de charger cette section

journal.window.shared.move.opening.view = ouverture de la vue { $view }…

journal.window.shared.move.opening.place = ouverture en cours : { $place }…

journal.window.shared.move.failed.view = impossible d’ouvrir la vue { $view }

journal.window.shared.move.failed.place = impossible d’ouvrir { $place }

journal.window.shared.move.reload.question = ton journal a été mis à jour, alors ouvrir ceci recharge la page. tout ce qui n’est pas enregistré ici sera perdu. ouvrir quand même ?

journal.window.shared.move.reload.action = ouvrir

journal.window.shared.change.not.saved = ça n’a pas abouti. refais-le quand ton journal sera connecté.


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

journal.window.shared.status.pane.capture.device.attention = { $device } à vérifier

journal.window.shared.status.pane.capture.last.reached.day = ses ajouts n’arrivent plus dans ton journal depuis { $since_day }.

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
    [one] et { $count } autre appareil à vérifier
    [many] et { $count } d’autres appareils à vérifier
   *[other] et { $count } autres appareils à vérifier
}

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
    [one] { $count } envoi refusé.
    [many] { $count } d’envois refusés.
   *[other] { $count } envois refusés.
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

journal.window.shared.status.pane.status.text.a.device.needs.attention = un appareil à vérifier

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = mets à jour ou redémarre l’app sur cet appareil. un envoi valide fera disparaître cet avis.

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

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = des appareils alimentent ton journal

journal.window.shared.status.pane.visible.text.hide.details = masquer les détails

journal.window.shared.status.pane.visible.text.just.now = à l’instant

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = l’app solstone ne fonctionne encore sur aucun appareil. configure un appareil pour démarrer ton journal.

journal.window.shared.status.pane.visible.text.no.messages.yet = aucun message pour l’instant

journal.window.shared.status.pane.visible.text.no.notifications.held.back = aucune notification mise de côté

journal.window.shared.status.pane.visible.text.no.notifications.yet = aucune notification pour l’instant

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = rien n’est mis de côté, rien de nouveau

journal.window.shared.status.pane.visible.text.show.details = afficher les détails

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = moins d’une minute

journal.window.shared.status.pane.visible.text.unknown = inconnu

journal.window.shared.status.pane.visible.text.view.device.health = voir l’état des appareils →

journal.window.shared.status.pane.visible.text.view.device.status = voir l’état des appareils →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = un appareil n’a rien ajouté à ton journal récemment.

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = un appareil à vérifier

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = installé depuis un paquet. les mises à jour passent par le système.

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = s’installe sur une connexion qui n’est pas limitée

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = une fois par jour, ton journal et l’app solstone vérifient s’il y a une nouvelle version et l’installent en arrière-plan. ton journal ne redémarre jamais de lui-même.

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = une fois par jour, ton journal vérifie s’il y a une nouvelle version et l’installe en arrière-plan. il ne redémarre jamais de lui-même.

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = mettre à jour ton journal automatiquement ?

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = ses ajouts n’arrivent pas dans ton journal.

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = un appareil n’a rien ajouté récemment

journal.window.shared.websocket.label.a.device.needs.attention = un appareil à vérifier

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

journal.window.shared.websocket.modal.action.try.now = essayer maintenant

journal.window.shared.websocket.modal.action.trying = tentative en cours…

journal.window.shared.websocket.modal.helper.long = les tentatives continuent. vérifie que ton journal est en cours d’exécution et que ton réseau fonctionne.

journal.window.shared.websocket.modal.offline.helper = une nouvelle tentative aura lieu automatiquement quand tu seras à nouveau en ligne.

journal.window.shared.websocket.modal.offline.status = cet appareil est hors ligne

journal.window.shared.websocket.modal.sr.lost = connexion perdue. reconnexion à ton journal en cours.

journal.window.shared.websocket.modal.sr.offline = cet appareil est hors ligne. une nouvelle tentative aura lieu quand tu seras à nouveau en ligne.

journal.window.shared.websocket.modal.sr.reconnected = connexion à ton journal rétablie.

journal.window.shared.websocket.modal.sr.still.trying = tentatives de reconnexion à ton journal toujours en cours.

journal.window.shared.websocket.modal.status.trying = essai en cours · tentative { $attempt }

journal.window.shared.websocket.modal.status.waiting = { $quantity ->
        [one] nouvel essai dans { $seconds } s · { $attempts } tentative jusqu’ici
        [many] nouvel essai dans { $seconds } s · { $attempts } de tentatives jusqu’ici
       *[other] nouvel essai dans { $seconds } s · { $attempts } tentatives jusqu’ici
    }

journal.window.shared.websocket.modal.title = reconnexion à ton journal

journal.window.shared.websocket.reconnect.failed.history = échec de la dernière tentative de reconnexion. tentatives récentes : { $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = échec de la dernière tentative de reconnexion. aucune tentative de reconnexion n’a encore été enregistrée.

journal.window.shared.websocket.title.connection.lost = connexion perdue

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

journal.window.shell.guard.authorization.revoked = impossible d’utiliser cet appareil associé, car il a été révoqué.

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

journal.window.shell.presentation.banner = présentation · Maj+P pour quitter

journal.window.shell.rail.group.keeps = ton journal

journal.window.shell.rail.group.runs = fonctionnement

journal.window.shell.rail.group.shape = à affiner

journal.window.shell.redirect.instruction = La redirection vers { $destination_link } est automatique. Sinon, clique sur le lien.

journal.window.shell.redirect.title = Redirection en cours...

journal.window.shell.settings.read.failed = impossible de lire tes paramètres.

journal.window.shell.skip.to.workspace = aller à l’espace de travail

journal.window.shell.state = état :

journal.window.shell.status = état

journal.window.shell.status.details = détails de l’état du journal

journal.window.shell.status.silent.devices = { $count }{ $slot1 }appareils n’ont rien ajouté récemment

journal.window.shell.technical.details = détails techniques

journal.window.shell.title = journal

journal.window.shell.update.link = comment mettre à jour ton journal

journal.window.shell.uptime = durée de fonctionnement :

journal.window.shell.version = version

journal.window.shell.version.unknown = version inconnue

journal.window.shell.views = vues

journal.window.status.report.failed = échec du rapport d’état

journal.window.status.report.unavailable = rapport d’état indisponible

journal.window.tiles.err.assetcorrupt = un fichier enregistré pour cette tuile ne correspondait pas à sa somme de contrôle.

journal.window.tiles.err.assettoolarge = un fichier de cette tuile est trop volumineux pour être ajouté.

journal.window.tiles.err.blobsizemismatch = un fichier de cette tuile avait une taille différente de celle indiquée et n’a pas été ajouté.

journal.window.tiles.err.cidmismatch = cette tuile ne correspondait pas à sa somme de contrôle et n’a pas été ajoutée.

journal.window.tiles.err.didresolutionfailed = ton journal n’a pas pu trouver l’éditeur de cette adresse de tuile.

journal.window.tiles.err.duplicatetile = cette tuile est déjà dans ton journal.

journal.window.tiles.err.invalidaturi = ce n’est pas une adresse de tuile publique valide.

journal.window.tiles.err.invalidcar = ce n’est pas un fichier .tile valide.

journal.window.tiles.err.invaliddrisl = les métadonnées de cette tuile n’ont pas pu être lues.

journal.window.tiles.err.invalidpath = cette tuile indique un chemin de fichier non valide et n’a pas été ajoutée.

journal.window.tiles.err.invalidrootmime = la page de démarrage de cette tuile n’est pas en HTML, elle n’a donc pas été ajoutée.

journal.window.tiles.err.invalidstate = cette action n’est pas disponible pour cette tuile pour le moment.

journal.window.tiles.err.libraryquotaexceeded = tu as atteint la limite de tuiles dans ton journal. retire une tuile avant d’en ajouter une autre.

journal.window.tiles.err.makermismatch = un agent ne peut suggérer de mises à jour que pour une tuile qu’il a lui-même suggérée.

journal.window.tiles.err.manifestcidmismatch = l’en-tête de cette tuile ne correspondait pas à sa somme de contrôle et elle n’a pas été ajoutée.

journal.window.tiles.err.missingresource = il manque un fichier indiqué dans cette tuile, elle n’a donc pas été ajoutée.

journal.window.tiles.err.missingroot = il manque la page de démarrage de cette tuile, elle n’a donc pas été ajoutée.

journal.window.tiles.err.packagetoolarge = cette tuile est trop volumineuse pour être ajoutée.

journal.window.tiles.err.payloadtoolarge = ce message est trop volumineux pour une vue de tuile.

journal.window.tiles.err.pdsfetchfailed = ton journal n’a pas pu télécharger cette tuile pour le moment. réessaie plus tard.

journal.window.tiles.err.registrycorrupt = ton journal n’a pas pu lire sa liste de tuiles. le fichier n’a pas été modifié.

journal.window.tiles.err.reservedpath = cette tuile utilise un chemin de fichier réservé et n’a pas été ajoutée.

journal.window.tiles.err.sessionlimit = trop de tuiles sont ouvertes dans ton journal. ferme une tuile inutilisée ou réessaie plus tard.

journal.window.tiles.err.sessionnotfound = cette vue de tuile est terminée. rouvre la tuile pour continuer.

journal.window.tiles.err.ssrfblocked = ton journal a refusé cette adresse, car elle ne mène pas à une adresse HTTPS publique standard.

journal.window.tiles.err.storeunavailable = ton journal n’a pas pu lire ou enregistrer les données de cette tuile.

journal.window.tiles.err.tilenotfound = cette tuile est introuvable dans ton journal.

journal.window.tiles.err.toomanyresources = cette tuile contient trop de fichiers pour être ajoutée.

journal.window.tiles.err.unreferencedblock = cette tuile contient des données supplémentaires non répertoriées et n’a pas été ajoutée.

journal.window.tiles.err.unsupportedheader = cette tuile inclut un en-tête de fichier non pris en charge et n’a pas été ajoutée.

journal.window.tiles.err.wasmhint = cette tuile semble utiliser WebAssembly, ce qui n’est pas pris en charge dans la vue de tuile.

journal.window.view.activities.date.count = { $quantity ->
        [one] 1 activité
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
    [one] 1 mesure
    [many] { $count } de mesures
   *[other] { $count } mesures
}

journal.window.view.body.date.none = aucune mesure

journal.window.view.body.date.one = mesure

journal.window.view.body.date.other = mesures

journal.window.view.body.description = sommeil, entraînements et mesures cardiaques

journal.window.view.body.label = corps

journal.window.view.body.source = à partir de tes sources connectées et de tes importations

journal.window.view.curation.description = les modifications proposées par ton journal, à accepter ou à ignorer

journal.window.view.curation.label = suggestions

journal.window.view.curation.source = proposées par ton journal pendant son traitement

journal.window.view.entities.description = les personnes, entreprises, projets, outils et lieux que ton journal garde, à modifier, fusionner ou masquer

journal.window.view.entities.label = entités

journal.window.view.entities.source = les noms que ton journal a trouvés dans ce qu’il garde

journal.window.view.experiences.date.count = { $quantity ->
    [one] 1 expérience
    [many] { $count } d’expériences
   *[other] { $count } expériences
}

journal.window.view.experiences.description = des épisodes marquants et des moments marquants, regroupés à partir de tes activités

journal.window.view.experiences.label = expériences

journal.window.view.experiences.source = regroupées par ton journal à partir de tes activités, ou commencées par toi

journal.window.view.export.description = prépare une archive ZIP de ton journal à conserver ou à déplacer vers un autre ordinateur

journal.window.view.export.label = exportation

journal.window.view.export.source = tout ce qui se trouve actuellement dans ce journal

journal.window.view.health.description = si ton journal suit le rythme : traitements, appareils, erreurs

journal.window.view.health.label = état du système

journal.window.view.health.source = les vérifications de ton journal

journal.window.view.home.description = les résumés d’aujourd’hui et d’hier, et ce que ton journal attend de toi

journal.window.view.home.label = aujourd’hui

journal.window.view.home.source = rédigé par ton journal à partir de tout ce qu’il contient

journal.window.view.import.description = importe des conversations, calendriers, notes, audio et entraînements

journal.window.view.import.label = importation

journal.window.view.import.source = les fichiers que tu importes

journal.window.view.items.description = documents, notes, transcriptions, photos et captures d’écran dans tout ton journal

journal.window.view.items.label = éléments

journal.window.view.items.source = depuis tes dossiers, importations et appareils

journal.window.view.map.date.count = { $quantity ->
    [one] 1 relevé
    [many] { $count } de relevés
   *[other] { $count } relevés
}

journal.window.view.map.date.none = aucune localisation

journal.window.view.map.date.one = relevé

journal.window.view.map.date.other = relevés

journal.window.view.map.description = où tu étais, jour après jour, et les lieux que tu nommes

journal.window.view.map.label = carte

journal.window.view.map.source = depuis l’app solstone sur ton téléphone, une fois la localisation activée sur celui-ci

journal.window.view.more.label = plus

journal.window.view.network.description = association d’un téléphone ou d’un ordinateur, et comment tes appareils joignent ton journal

journal.window.view.network.label = réseau

journal.window.view.network.source = tes appareils

journal.window.view.notifications.description = lis les réflexions hebdomadaires, les avis d’accès et les avertissements enregistrés dans ton journal.

journal.window.view.notifications.label = notifications

journal.window.view.notifications.source = depuis ton journal, y compris quand les alertes sont désactivées

journal.window.view.search.description = trouve des mots et des expressions partout dans ton journal

journal.window.view.search.label = recherche

journal.window.view.search.source = tout ce que ton journal garde

journal.window.view.settings.description = ton profil, tes clés, la transcription, le stockage et les facettes

journal.window.view.settings.label = paramètres

journal.window.view.sources.description = la dernière fois où chaque appareil a ajouté quelque chose à ton journal.

journal.window.view.sources.label = sources

journal.window.view.sources.source = tes appareils associés

journal.window.view.speakers.date.count = { $quantity ->
        [one] 1 segment
        [many] { $count } de segments
       *[other] { $count } segments
    }

journal.window.view.speakers.date.none = aucun segment

journal.window.view.speakers.date.one = segment

journal.window.view.speakers.date.other = segments

journal.window.view.speakers.description = voix dans ton audio : apprends la tienne au journal, nomme les autres, corrige qui a dit quoi

journal.window.view.speakers.label = intervenants

journal.window.view.speakers.source = les voix dans l’audio que tu as partagé

journal.window.view.stats.description = combien ton journal contient, et combien de traitements il a effectués

journal.window.view.stats.label = statistiques

journal.window.view.stats.source = les décomptes de ton journal

journal.window.view.status.label = état

journal.window.view.support.description = faire un signalement, ou suivre celui que tu as fait

journal.window.view.support.label = assistance

journal.window.view.thinking.description = où se fait la réflexion, et toutes ses exécutions

journal.window.view.thinking.label = réflexion

journal.window.view.thinking.source = sur l’ordinateur de ton journal, via le traitement confidentiel exploité par { $slot1 }, ou avec ton propre modèle

journal.window.view.transcripts.date.count = { $quantity ->
        [one] 1 segment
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

journal.window.year.copy.days.lede.location = chaque carré représente un jour, coloré selon son nombre de données de localisation.

journal.window.year.copy.days.lede.activities = chaque carré représente un jour, coloré selon son nombre d’activités.

journal.window.year.copy.days.lede.experiences = chaque carré représente un jour, coloré selon son nombre d’expériences.

journal.window.year.copy.empty.action.see.your.sources = voir tes sources

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = l’année s’affiche ici dès que ton journal a un jour avec des activités, des lieux ou des noms.

journal.window.year.copy.empty.nothing.here.yet = rien pour l’instant.

journal.window.year.copy.error.this.didn.t.load = impossible de charger ce contenu.

journal.window.year.copy.find.find.a.place.or.a.name = trouver un lieu ou un nom

journal.window.year.copy.layer.label.what.to.count = que compter

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = les noms ne sont pas affichés : ton journal n’a pas pu vérifier lesquels exclure.

journal.window.year.copy.other.names.other.names = autres noms

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = choisis une ligne, ou une semaine sur cette ligne, pour voir les jours.

journal.window.year.copy.places.places = lieux sur ta carte

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = les lieux ne sont pas affichés : impossible de lire les noms de lieux fournis avec ton journal.

journal.window.year.copy.retry.try.again = réessayer

journal.window.year.copy.step.label.other.years = autres années

journal.window.year.copy.switch.label.how.to.see.this.year = comment afficher cette année

journal.window.year.copy.threads.lede.each.row.is.a.place.or = chaque ligne est un lieu ou un nom trouvé par ton journal, avec le plus de jours en premier. chaque barre est une semaine, colorée selon le nombre de jours où ce lieu ou ce nom apparaît.

journal.window.year.copy.threads.threads = frises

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

journal.window.year.source.or.date.unit.label.no.location = aucune localisation

journal.window.year.source.or.date.unit.label.record = relevé

journal.window.year.source.or.date.unit.label.records = relevés

journal.window.year.thread.cell.week.days = { $days_quantity ->
    [one] { $thread_name }, semaine du { $week_start } : { $days_count } jour
    [many] { $thread_name }, semaine du { $week_start } : { $days_count } de jours
   *[other] { $thread_name }, semaine du { $week_start } : { $days_count } jours
}

journal.window.year.thread.days.in.year = { $days_quantity ->
    [one] 1 jour en { $year }, { $first_day }.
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

journal.window.year.threads.show.more = afficher plus (encore { $remaining })

journal.window.year.type.labels.company.companies = entreprises

journal.window.year.type.labels.organization.organizations = organisations

journal.window.year.type.labels.person.people = personnes

journal.window.year.type.labels.place.named.places = lieux qui apparaissent dans ton journal

journal.window.year.type.labels.project.projects = projets

journal.window.year.type.labels.tool.tools = outils

journal.window.year.view.empty = rien à afficher ici pour { $year }.

journal.window.year.year.invalid = impossible d’utiliser cette année.

journal.window.year.year.invalid.detail = Année non valide, format YYYY attendu

journal.window.more.tiles.state.counts = { $quantity ->
    [one] { $count } tuile
    [many] { $count } de tuiles
    *[other] { $count } tuiles
}

journal.window.more.tiles.state.empty = rien pour l’instant

journal.window.more.tiles.state.suggested = { $quantity ->
    [one] { $count } en attente
    [many] { $count } en attente
    *[other] { $count } en attente
}

journal.window.more.tiles.state.updates = { $quantity ->
    [one] { $count } mise à jour
    [many] { $count } de mises à jour
    *[other] { $count } mises à jour
}

journal.window.tiles.action.add = ajouter une tuile

journal.window.tiles.action.cancel = annuler

journal.window.tiles.action.check.update = chercher une mise à jour

journal.window.tiles.action.checking.update = vérification en cours…

journal.window.tiles.action.close = fermer

journal.window.tiles.action.copied = copié

journal.window.tiles.action.copy.prompt = copier le prompt

journal.window.tiles.action.more.aria = autres actions pour { $name }

journal.window.tiles.action.open = ouvrir

journal.window.tiles.action.pin = épingler sur l’accueil

journal.window.tiles.action.pin.aria = épingler { $name } sur l’accueil dans l’app solstone

journal.window.tiles.action.pinned = épinglée sur l’accueil

journal.window.tiles.action.remove = retirer

journal.window.tiles.action.retry = réessayer

journal.window.tiles.action.unpin.aria = désépingler { $name } de l’accueil dans l’app solstone

journal.window.tiles.action.update.file = mettre à jour depuis un fichier

journal.window.tiles.add.address.helper = colle une adresse complète de tuile publique, comme at://handle/ing.dasl.masl/... ton journal récupère ce paquet exact une seule fois.

journal.window.tiles.add.address.invalid = saisis une adresse complète de tuile publique, comme at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.label = adresse de tuile publique

journal.window.tiles.add.address.placeholder = at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.submit = récupérer et ajouter

journal.window.tiles.add.address.submitting = récupération en cours…

journal.window.tiles.add.duplicate.jump = afficher la tuile existante

journal.window.tiles.add.error.heading = impossible d’ajouter cette tuile.

journal.window.tiles.add.file.button = choisir un fichier .tile

journal.window.tiles.add.file.drop = ou dépose un fichier .tile ici.


journal.window.tiles.add.file.missing = choisis d’abord un fichier .tile.

journal.window.tiles.add.file.selected = sélectionné : { $filename } ({ $size })

journal.window.tiles.add.file.submit = ajouter une tuile

journal.window.tiles.add.file.submitting = ajout en cours…

journal.window.tiles.add.file.too.large = ce fichier dépasse la limite de 6 Mo. choisis un fichier .tile plus petit.


journal.window.tiles.add.heading = ajouter une tuile

journal.window.tiles.add.intro = les tuiles s’exécutent en lecture seule dans l’app solstone. rien ne s’exécute tant que tu ne l’ouvres pas.

journal.window.tiles.add.pin.checkbox = épingler aussi sur l’accueil dans l’app solstone

journal.window.tiles.add.receipt = ajout de { $name }.

journal.window.tiles.add.receipt.pinned = tuile { $name } ajoutée et épinglée sur l’accueil dans l’app solstone.

journal.window.tiles.add.tab.address = adresse publique

journal.window.tiles.add.tab.file = fichier .tile

journal.window.tiles.add.tabs.aria = comment ajouter une tuile

journal.window.tiles.added.count = { $quantity ->
    [one] { $count } tuile
    [many] { $count } de tuiles
    *[other] { $count } tuiles
}

journal.window.tiles.added.heading = dans ton journal

journal.window.tiles.detail.address = adresse publique : { $uri }

journal.window.tiles.detail.readonly = lecture seule. ouverte dans l’app solstone, cette tuile peut lire ton journal et ne peut rien y ajouter, ni le modifier, ni le supprimer. elle conserve un petit espace pour ses propres paramètres.

journal.window.tiles.detail.version = version { $cid }

journal.window.tiles.empty.body = demande à un agent connecté de créer une vue pour ton journal, ajoute un fichier .tile depuis ton appareil, ou colle une adresse de tuile publique.

journal.window.tiles.empty.heading = pas encore de tuiles

journal.window.tiles.heading = tuiles

journal.window.tiles.lede = ouvre une tuile de ton journal, ou épingle-la sur l’accueil dans l’app solstone.

journal.window.tiles.load.error.fallback = impossible de joindre ton journal pour l’instant. réessaie dans un moment.

journal.window.tiles.load.error.heading = impossible de charger tes tuiles

journal.window.tiles.loading = chargement des tuiles…

journal.window.tiles.origin.agent = faite par { $agent }

journal.window.tiles.origin.atproto.handle = de @{ $handle }

journal.window.tiles.origin.atproto.nohandle = une tuile publique

journal.window.tiles.origin.file = ajoutée depuis un fichier

journal.window.tiles.origin.file.named = ajoutée depuis { $filename }

journal.window.tiles.placeholder.browser.open.mac = ouvrir dans l’app solstone

journal.window.tiles.placeholder.offline.body = ton journal n’est pas joignable pour l’instant. reconnecte-toi pour ouvrir cette tuile.

journal.window.tiles.placeholder.remove = retirer la tuile

journal.window.tiles.placeholder.unavailable.body = impossible d’ouvrir la vue de la tuile dans l’app solstone à l’instant. réessaie, ou continue à gérer cette tuile ici.

journal.window.tiles.placeholder.unavailable.heading = impossible d’ouvrir { $name } pour l’instant.

journal.window.tiles.placeholder.unsupported.body = cet appareil ou cette version de l’app n’a pas encore la vue verrouillée des tuiles. tu peux encore épingler, mettre à jour ou retirer { $name } ici.

journal.window.tiles.placeholder.unsupported.heading = cet appareil ou cette version de l’app ne peut pas encore ouvrir les tuiles.

journal.window.tiles.readonly.banner = ce journal est en lecture seule pour l’instant. tu peux parcourir ta liste de tuiles ; ouvrir, ajouter, épingler, mettre à jour ou retirer des tuiles est désactivé.

journal.window.tiles.receipt.opened = ouverture de { $name } dans l’app solstone.

journal.window.tiles.receipt.pinned = épinglage de { $name } sur l’accueil dans l’app solstone.

journal.window.tiles.receipt.unpinned = tuile { $name } désépinglée de l’accueil.

journal.window.tiles.receipt.up.to.date = { $name } est déjà à jour.

journal.window.tiles.receipt.update.found = une version plus récente de { $name } a été trouvée. rien n’a encore changé.

journal.window.tiles.remove.body = tes souvenirs restent intacts. retirer { $name } l’enlève de l’accueil dans l’app solstone et efface ses paramètres enregistrés.

journal.window.tiles.remove.confirm = retirer la tuile

journal.window.tiles.remove.heading = retirer cette tuile ?

journal.window.tiles.remove.keep = garder la tuile

journal.window.tiles.remove.receipt = retrait de { $name }. tes souvenirs n’ont pas été touchés.

journal.window.tiles.standard.note = les tuiles reposent sur Web Tiles, un standard ouvert.

journal.window.tiles.starter.heading = demande une tuile à ton agent

journal.window.tiles.starter.prompt.people = "crée-moi une tuile qui montre à qui j’ai le plus parlé ce mois-ci."

journal.window.tiles.starter.prompt.places = "crée-moi une tuile qui liste les endroits que j’ai visités cette semaine."

journal.window.tiles.starter.prompt.sleep = "crée-moi une tuile qui montre mon sommeil et mes pas côte à côte sur les 14 derniers jours."

journal.window.tiles.suggested.action.add = ajouter

journal.window.tiles.suggested.action.add.pin = ajouter et épingler

journal.window.tiles.suggested.action.dismiss = ignorer

journal.window.tiles.suggested.count = { $quantity ->
    [one] { $count } en attente
    [many] { $count } en attente
    *[other] { $count } en attente
}

journal.window.tiles.suggested.heading = suggérées par tes agents

journal.window.tiles.suggested.meta = suggérée par { $agent } · pas encore ajoutée

journal.window.tiles.suggested.note = rien ne s’exécute tant que tu ne l’ajoutes pas et ne l’ouvres pas. les agents ne peuvent pas ajouter ni épingler des tuiles tout seuls.

journal.window.tiles.suggested.receipt.added = ajout de { $name }.

journal.window.tiles.suggested.receipt.added.pinned = tuile { $name } ajoutée et épinglée sur l’accueil dans l’app solstone.

journal.window.tiles.suggested.receipt.dismissed = suggestion de tuile ignorée. ton journal n’a pas été touché.

journal.window.tiles.update.action.apply = mettre à jour

journal.window.tiles.update.action.dismiss = ignorer

journal.window.tiles.update.banner = une version plus récente est disponible. rien ne change tant que tu ne la mets pas à jour. tes paramètres enregistrés sont conservés.

journal.window.tiles.update.file.loaded = une version plus récente de { $name } est chargée. choisis "mettre à jour" quand tu veux.

journal.window.tiles.update.meta.agent = envoyée par { $agent } · version { $cid }

journal.window.tiles.update.meta.atproto = nouvelle version publique · { $cid }

journal.window.tiles.update.meta.file = nouvelle version depuis un fichier · { $cid }

journal.window.tiles.update.receipt.applied = mise à jour de { $name }. tes paramètres enregistrés ont été conservés.

journal.window.tiles.update.receipt.dismissed = version plus récente de { $name } ignorée.

journal.window.tiles.update.wasm.hint = cette version plus récente semble utiliser WebAssembly, qui n’est pas pris en charge dans la vue des tuiles de l’app solstone.

journal.window.tiles.wasm.hint = semble utiliser WebAssembly, qui n’est pas pris en charge dans la vue des tuiles de l’app solstone.

journal.window.view.tiles.description = voir, ajouter et gérer les tuiles de ton journal

journal.window.view.tiles.label = tuiles

journal.window.view.tiles.source = repose sur Web Tiles, un standard ouvert
journal.window.chrome.portal.english.notice = les étapes du contrat dans le portail des services sont en anglais. si tu as des questions, pose-les sur support.solstone.app.


journal.window.home.languages.pilot.local.heading = la transcription vocale en { $language } est prête à être essayée sur l’ordinateur de ton journal

journal.window.home.languages.pilot.local.body.model.only = tu peux maintenant essayer la transcription vocale en { $language } en pilote local sur l’ordinateur de ton journal. si ce n’est pas encore installé et que les téléchargements automatiques sont autorisés, l’ordinateur de ton journal télécharge environ { $model_size } de fichiers de modèle vocal ainsi que l’auxiliaire vocal local pour les enregistrements nouveaux ou en attente réglés sur { $language }. le traitement confidentiel ne transcrit pas en { $language }.

journal.window.home.languages.pilot.local.body.total = tu peux maintenant essayer la transcription vocale en { $language } en pilote local sur l’ordinateur de ton journal. si ce n’est pas encore installé et que les téléchargements automatiques sont autorisés, l’ordinateur de ton journal télécharge environ { $total_size } de fichiers vocaux pour les enregistrements nouveaux ou en attente réglés sur { $language }. le traitement confidentiel ne transcrit pas en { $language }.
journal.window.home.languages.pilot.local.body.zero.extra = tu peux maintenant essayer la transcription vocale en { $language } en pilote local sur l’ordinateur de ton journal. { $language } utilise des fichiers vocaux déjà présents sur place, sans téléchargement supplémentaire. le traitement confidentiel ne transcrit pas en { $language }.
journal.window.home.languages.pilot.local.body.no.estimate = tu peux maintenant essayer la transcription vocale en { $language } en pilote local sur l’ordinateur de ton journal. vérifie dans les réglages de transcription si l’ordinateur de ton journal doit télécharger des fichiers vocaux. le traitement confidentiel ne transcrit pas en { $language }.

journal.window.home.languages.pilot.local.action = ouvrir les paramètres de transcription

journal.window.home.languages.pilot.local.tell = nous aimerions savoir ce qui fonctionne ou non pour toi. dis-le-nous quand tu veux avec "faire un signalement" dans l’assistance.

journal.window.home.languages.pilot.hosted.unavailable.heading = la transcription vocale en { $language } n’est pas sur le traitement confidentiel

journal.window.home.languages.pilot.hosted.unavailable.body = un pilote local en { $language } est disponible sur l’ordinateur de ton journal. l’audio réglé sur { $language } attend dans ton journal et n’est pas envoyé à l’extérieur. passe la transcription audio sur l’ordinateur de ton journal dans la réflexion pour essayer le pilote local.

journal.window.home.languages.pilot.hosted.unavailable.action = ouvrir la réflexion

journal.window.home.languages.pilot.hosted.unavailable.tell = nous aimerions savoir ce qui fonctionne ou non pour toi. dis-le-nous quand tu veux avec "faire un signalement" dans l’assistance.

journal.window.health.speech.packs.row.title = fichiers vocaux en { $language }

journal.window.health.speech.packs.state.downloading = téléchargement des fichiers vocaux en { $language }

journal.window.health.speech.packs.state.downloading.received.only = téléchargement des fichiers vocaux en { $language } ({ $received } téléchargés)

journal.window.health.speech.packs.state.verifying = vérification des fichiers vocaux en { $language }

journal.window.health.speech.packs.state.offline = en attente d’une nouvelle tentative de téléchargement pour { $language }

journal.window.health.speech.packs.state.metered = téléchargement pour { $language } en pause sur réseau limité

journal.window.health.speech.packs.state.manual = fichiers vocaux en { $language } non installés

journal.window.health.speech.packs.state.suppressed = fichiers vocaux en { $language } désactivés pour ce journal

journal.window.health.speech.packs.state.low.disk = espace disque insuffisant pour les fichiers vocaux en { $language }

journal.window.health.speech.packs.state.failed = la configuration vocale en { $language } n’a pas abouti

journal.window.health.speech.packs.state.update.failed = les fichiers vocaux en { $language } fonctionnent (la mise à jour n’a pas abouti)

journal.window.health.speech.packs.state.update.metered = les fichiers vocaux en { $language } fonctionnent (mise à jour en pause sur réseau limité)

journal.window.health.speech.packs.state.hosted.unavailable = le traitement confidentiel ne transcrit pas en { $language }

journal.window.health.speech.packs.state.target.unsupported = l’ordinateur de ton journal ne peut pas exécuter la transcription locale en { $language }

journal.window.health.speech.packs.state.unsupported.language = la transcription en { $language } n’est pas disponible

journal.window.health.speech.packs.state.unknown = impossible de vérifier les fichiers vocaux en { $language }

journal.window.health.speech.packs.state.unknown.generic = impossible de vérifier les fichiers vocaux

journal.window.health.speech.packs.explanation.offline = l’ordinateur de ton journal n’a pas pu joindre updates.solstone.app. { $saved } enregistrés jusqu’ici ; il réessaiera automatiquement.

journal.window.health.speech.packs.explanation.offline.zero.saved = l’ordinateur de ton journal n’a pas pu joindre updates.solstone.app. il réessaiera automatiquement.

journal.window.health.speech.packs.explanation.metered = les téléchargements automatiques se mettent en pause sur une connexion limitée. l’ordinateur de ton journal téléchargera les fichiers vocaux en { $language } sur un réseau non limité pour les enregistrements nouveaux ou en attente réglés sur { $language }, ou tu peux lancer le téléchargement dans les paramètres de transcription.

journal.window.health.speech.packs.explanation.manual = les téléchargements automatiques de packs vocaux sont désactivés pour ce journal. installe { $language } dans les paramètres de transcription.

journal.window.health.speech.packs.explanation.suppressed = { $language } a été retiré ou annulé pour ce journal. installe-le dans les paramètres de transcription, ou change la langue des enregistrements en attente dans la vue souvenirs.

journal.window.health.speech.packs.explanation.low.disk = environ { $required } libres sont nécessaires sur l’ordinateur de ton journal ({ $free } libres actuellement). libère de l’espace dessus, puis réessaie dans les paramètres de transcription.

journal.window.health.speech.packs.explanation.failed = ouvre les paramètres de transcription pour réessayer.

journal.window.health.speech.packs.explanation.update.failed = les fichiers vocaux en { $language } déjà installés continuent de transcrire comme d’habitude. ouvre les paramètres de transcription pour réessayer la mise à jour.

journal.window.health.speech.packs.explanation.update.metered = les fichiers vocaux en { $language } déjà installés continuent de transcrire comme d’habitude. ouvre les paramètres de transcription pour télécharger la mise à jour sur la connexion limitée, ou attends un réseau non limité.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = l’audio en attente reste dans ton journal et n’est pas envoyé à l’extérieur. passe la transcription audio sur l’ordinateur de ton journal dans la réflexion pour essayer le pilote local en { $language }.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = l’audio en attente reste dans ton journal et n’est pas envoyé à l’extérieur.

journal.window.health.speech.packs.explanation.unsupported.language = la transcription en { $language } n’est pas disponible dans cette version. les enregistrements en attente restent dans ton journal.

journal.window.health.speech.packs.explanation.unknown = impossible de lire l’état local pour { $language } pour le moment.

journal.window.health.speech.packs.explanation.unknown.generic = impossible de lire l’état local des fichiers vocaux pour le moment.

journal.window.health.speech.packs.waiting = { $count ->
    [one] { $count } enregistrement en attente
    [many] { $count } d’enregistrements en attente
   *[other] { $count } enregistrements en attente
}

journal.window.health.speech.packs.open.transcripts = voir dans souvenirs

journal.window.health.speech.packs.open.settings = ouvrir les paramètres de transcription

journal.window.health.speech.packs.open.thinking = ouvrir la réflexion
journal.window.health.ocr.packs.explanation.failed = ouvre les paramètres du profil pour réessayer.
journal.window.health.ocr.packs.explanation.low.disk = l’ordinateur de ton journal a besoin d’environ { $required } libres ({ $free } libres actuellement). libère de l’espace dessus, puis réessaie dans les paramètres du profil.
journal.window.health.ocr.packs.explanation.low.disk.unknown.free = impossible de vérifier l’espace disponible sur l’ordinateur de ton journal ; environ { $required } libres sont nécessaires. vérifie l’espace disponible dessus, puis réessaie dans les paramètres du profil.
journal.window.health.ocr.packs.explanation.offline = l’ordinateur de ton journal n’a pas pu joindre updates.solstone.app. { $saved } enregistrés jusqu’ici ; il réessaiera automatiquement.
journal.window.health.ocr.packs.explanation.offline.manual = { $saved } enregistrés jusqu’ici. ouvre les paramètres du profil pour réessayer une fois l’ordinateur de ton journal de nouveau en ligne.
journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = ouvre les paramètres du profil pour réessayer une fois l’ordinateur de ton journal de nouveau en ligne.
journal.window.health.ocr.packs.explanation.offline.zero.saved = l’ordinateur de ton journal n’a pas pu joindre updates.solstone.app. il réessaiera automatiquement.
journal.window.health.ocr.packs.explanation.unknown = impossible de lire l’état local pour { $language } pour le moment.
journal.window.health.ocr.packs.explanation.waiting.metered = les téléchargements automatiques se mettent en pause quand l’ordinateur de ton journal est sur une connexion limitée. connecte-le à un réseau non limité et lance le téléchargement dans les paramètres du profil, ou choisis "télécharger quand même" là-bas.
journal.window.health.ocr.packs.open.settings = ouvrir les paramètres du profil
journal.window.health.ocr.packs.row.title = fichiers de texte d’écran et de PDF en { $language }
journal.window.health.ocr.packs.state.downloading = téléchargement des fichiers de texte d’écran et de PDF en { $language }
journal.window.health.ocr.packs.state.downloading.received.only = téléchargement des fichiers de texte d’écran et de PDF en { $language } ({ $received } téléchargés)
journal.window.health.ocr.packs.state.failed = le téléchargement du texte d’écran et du texte PDF en { $language } n’a pas pu se terminer
journal.window.health.ocr.packs.state.low.disk = pas assez d’espace disponible pour les fichiers de texte d’écran et de PDF en { $language }
journal.window.health.ocr.packs.state.offline = en attente d’une nouvelle tentative de téléchargement du texte en { $language }
journal.window.health.ocr.packs.state.offline.manual = impossible de joindre updates.solstone.app pour les fichiers texte en { $language }
journal.window.health.ocr.packs.state.unknown = impossible de vérifier les fichiers de texte d’écran et de PDF en { $language }
journal.window.health.ocr.packs.state.verifying = vérification des fichiers de texte d’écran et de PDF en { $language }
journal.window.health.ocr.packs.state.waiting.metered = téléchargement du texte en { $language } en pause sur réseau limité
journal.window.home.originals.back.today = retour à aujourd’hui
journal.window.home.originals.card.items.total = { $quantity ->
    [one] { $total_count } élément en attente
    [many] { $total_count } d’éléments en attente
   *[other] { $total_count } éléments en attente
}
journal.window.home.originals.page.title = originaux à examiner
journal.window.loading.memories = chargement des souvenirs…
journal.window.loading.threads = chargement des fils…
journal.window.view.atmosphere.description = fais de ton journal ton serveur de données personnelles Atmosphere, ou connecte un compte existant.
journal.window.view.atmosphere.label = Atmosphere
journal.window.view.atmosphere.source = ton journal et les annuaires publics Atmosphere
journal.window.view.memories.description = photos, conversations et lieux d’une journée dans ton journal
journal.window.view.memories.label = souvenirs
journal.window.view.memories.source = depuis tes appareils et importations
journal.window.tiles.offers.dismissed = suggestion ignorée.
journal.window.tiles.offers.heading = tuiles à essayer
journal.window.tiles.offers.note = choisis une tuile à ajouter à ton journal. elle ne s’exécute que quand tu l’ouvres.
journal.window.tiles.offers.public = ton journal télécharge cette tuile publique quand tu l’ajoutes.
journal.window.tiles.offers.unavailable = impossible de charger les tuiles à essayer.

journal.window.home.visible.text.say.something.next = . dis quelque chose, et ça apparaîtra dans le suivant.
journal.window.items.error.more = impossible de charger plus d’éléments. réessaie.
journal.window.search.glow.modality.tapped = saisi par appui
journal.window.shared.app.label.disable = désactiver
journal.window.shared.import.item.source.apple.journal = Apple Journal
journal.window.shared.import.item.source.apple.notes = Apple Notes
journal.window.shared.import.item.source.day.one = Day One
journal.window.shared.import.item.source.daylio = Daylio
journal.window.shared.import.item.source.google.keep = Google Keep
journal.window.shared.import.item.source.old.blogs = anciens blogs
journal.window.shared.status.pane.post.failed = impossible d’effectuer cette action. réessaie.
journal.window.shared.status.pane.security.device.update.generic = il manque un correctif de sécurité à l’app solstone sur { $device_name }.
journal.window.shared.status.pane.security.journal.update.generic = il manque un correctif de sécurité à ton journal.
journal.window.shared.status.pane.security.unnamed.device.update.generic = il manque un correctif de sécurité à l’app solstone sur l’un de tes appareils.
journal.window.year.days.scroll.earlier = faire défiler à gauche pour les mois précédents

journal.setup.recovery.check = vérifier l’état de la restauration
journal.setup.recovery.checking = vérification de l’état de la restauration en cours…
journal.setup.recovery.continue = poursuivre la restauration
journal.setup.recovery.credentials.incomplete = saisis les deux identifiants de stockage.
journal.setup.recovery.credentials.update = mettre à jour les identifiants de stockage
journal.setup.recovery.details = détails de la restauration
journal.setup.recovery.key.hide = masquer la clé
journal.setup.recovery.key.label = clé de récupération
journal.setup.recovery.key.required = saisis ta clé de récupération.
journal.setup.recovery.key.show = afficher la clé
journal.setup.recovery.region = région (facultatif)
journal.setup.recovery.restoring = restauration de ton journal en cours...
journal.setup.recovery.result.unread = impossible de lire le résultat de la restauration. vérifie l’état de la restauration.
journal.setup.recovery.secret.hide = masquer le secret
journal.setup.recovery.secret.show = afficher le secret
journal.setup.recovery.stop = arrêter la restauration
journal.setup.recovery.stop.unread = impossible de lire le résultat de l’arrêt. vérifie l’état de la restauration.
journal.setup.recovery.unavailable = impossible d’utiliser l’état enregistré de la restauration, ton journal n’est donc pas prêt. demande de l’aide et laisse ta sauvegarde telle quelle d’ici là : elle contient peut-être la seule copie de ton journal.
journal.setup.recovery.unfinished = la restauration n’est pas terminée. saisis ta clé de récupération pour continuer.
journal.setup.restore.application.key.id = identifiant de clé d’application
journal.setup.restore.back = démarrer plutôt un nouveau journal
journal.setup.restore.choose = choisir une sauvegarde
journal.setup.restore.door = restaurer à partir d’une sauvegarde
journal.setup.restore.explanation = ton journal démarre avec la sauvegarde que tu choisis.
journal.setup.restore.find = rechercher les sauvegardes
journal.setup.restore.finding = recherche de tes sauvegardes en cours...
journal.setup.restore.heading = restauration de ton journal
journal.setup.restore.latest = · la plus récente
journal.setup.restore.none = il n’y a aucune sauvegarde de journal à cette destination.
journal.setup.restore.older = afficher les sauvegardes plus anciennes
journal.setup.restore.reason.integrity.failed = la sauvegarde a échoué au contrôle d’intégrité et est peut-être endommagée ; ton journal n’est donc pas prêt à l’emploi. démarre plutôt un nouveau journal ou obtiens de l’aide sur { $support }.
journal.setup.restore.reason.integrity.unverified = ton journal a été copié, mais la vérification effectuée ensuite n’a pas pu confirmer que la sauvegarde est intacte ; ton journal n’est donc pas encore prêt à être utilisé. réessaie ou crée plutôt un nouveau journal.
journal.setup.restore.reason.space = espace insuffisant pour cette restauration, rien n’a changé. libère de l’espace, puis réessaie.
journal.setup.restore.reason.stopped = la restauration s’est interrompue. ton journal n’est pas prêt à être utilisé. réessaie ou démarre plutôt un nouveau journal.
journal.setup.restore.start = restaurer ton journal
journal.setup.restore.starting = démarrage de la restauration en cours...
journal.setup.thinking.requirements = prérequis
journal.window.search.transactions.only = transactions uniquement

journal.setup.recovery.unfinished.storage = la restauration n’est pas terminée. saisis ta clé de récupération et les deux identifiants de stockage pour continuer.

journal.window.body.empty.choice.apple = importer un export Apple Health

journal.window.body.empty.choice.garmin = connecter Garmin

journal.window.body.empty.choice.oura = connecter Oura

journal.window.body.empty.choice.strava = importer un téléchargement Strava

journal.window.body.empty.computer = Apple Health, Oura et Garmin nécessitent un journal exécuté sur un ordinateur.

journal.window.body.empty.lead = rien pour l’instant. importe tes entraînements et autres données du corps :

journal.window.home.narrative.coverage.day = { $activity_quantity ->
    [one] rédigé à partir de { $count } activité aujourd’hui.
    [many] rédigé à partir de { $count } d’activités aujourd’hui.
   *[other] rédigé à partir de { $count } activités aujourd’hui.
    }

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
    [one] rédigé à partir de { $count } activité aujourd’hui et de ce que ton journal a traité depuis { $start_time }.
    [many] rédigé à partir de { $count } d’activités aujourd’hui et de ce que ton journal a traité depuis { $start_time }.
   *[other] rédigé à partir de { $count } activités aujourd’hui et de ce que ton journal a traité depuis { $start_time }.
    }

journal.window.home.originals.group.delete.heading = { $group_name } : supprimer les originaux ?

journal.window.home.originals.group.delete.permanent = { $quantity ->
    [one] { $original_count } original ({ $size }) est supprimé maintenant, sans passer par la corbeille.
    [many] { $original_count } d’originaux ({ $size }) sont supprimés maintenant, sans passer par la corbeille.
   *[other] { $original_count } originaux ({ $size }) sont supprimés maintenant, sans passer par la corbeille.
    }

journal.window.home.originals.group.delete.rest = le texte, les notes et tout le reste restent.

journal.window.home.originals.group.delete.trash = { $quantity ->
    [one] { $original_count } original ({ $size }) est déplacé dans la corbeille.
    [many] { $original_count } d’originaux ({ $size }) sont déplacés dans la corbeille.
   *[other] { $original_count } originaux ({ $size }) sont déplacés dans la corbeille.
    }

journal.window.home.originals.group.heading = par mois et par appareil

journal.window.home.originals.group.keep.backup = ceux que ta sauvegarde a copiés reviendront dans cette liste après ta prochaine sauvegarde.

journal.window.home.originals.group.keep.count = { $quantity ->
    [one] { $original_count } original ({ $size }) reste à sa place.
    [many] { $original_count } d’originaux ({ $size }) restent à leur place.
   *[other] { $original_count } originaux ({ $size }) restent à leur place.
    }

journal.window.home.originals.group.keep.heading = { $group_name } : conserver les originaux pour l’instant ?

journal.window.home.originals.group.keep.retention = ceux que tes paramètres de conservation ont marqués reviendront dans cette liste à sa prochaine reconstruction, qui a lieu chaque jour.

journal.window.home.originals.group.left.count = { $quantity ->
    [one] il reste { $original_count } original.
    [many] il reste { $original_count } d’originaux.
   *[other] il reste { $original_count } originaux.
    }

journal.window.home.originals.group.left.none = il ne reste plus rien à décider ici.

journal.window.home.originals.group.left.out = { $quantity ->
    [one] { $recording_count } enregistrement ne fait pas partie de ceci. examine-le séparément.
    [many] { $recording_count } d’enregistrements ne font pas partie de ceci. examine-les un par un.
   *[other] { $recording_count } enregistrements ne font pas partie de ceci. examine-les un par un.
    }

journal.window.home.originals.group.nothing.done = rien n’a été supprimé ni retiré de la liste.

journal.window.home.originals.group.one.by.one = un par un

journal.window.home.originals.group.open = afficher seulement ceux-ci

journal.window.home.originals.group.progress.delete = { $quantity ->
    [one] suppression : { $done_count } sur { $original_count } original pour l’instant.
    [many] suppression : { $done_count } sur { $original_count } d’originaux pour l’instant.
   *[other] suppression : { $done_count } sur { $original_count } originaux pour l’instant.
    }

journal.window.home.originals.group.progress.keep = { $quantity ->
    [one] conservation : { $done_count } sur { $original_count } original pour l’instant.
    [many] conservation : { $done_count } sur { $original_count } d’originaux pour l’instant.
   *[other] conservation : { $done_count } sur { $original_count } originaux pour l’instant.
    }

journal.window.home.originals.group.show.all = afficher tous les originaux

journal.window.home.originals.group.show.more = afficher { $group_count } de plus

journal.window.home.originals.group.stay.open = garde cette page affichée jusqu’à la fin. le travail s’arrête si tu la quittes ou si elle n’est plus affichée.

journal.window.home.originals.group.stop = arrêter

journal.window.home.originals.group.stopped.changed = cela s’est arrêté, car l’un de ces éléments a changé depuis ta réponse.

journal.window.home.originals.group.stopped.days = cela s’est arrêté, car le nombre de jours pendant lesquels les originaux attendent dans la corbeille a changé depuis ta réponse.

journal.window.home.originals.group.stopped.hidden = cela s’est arrêté, car cette page n’était plus affichée.

journal.window.home.originals.group.stopped.left = { $group_name } : cela s’est arrêté quand tu as quitté cette page. les originaux déjà en cours ont peut-être été terminés. la liste ci-dessous montre ce qu’il reste.

journal.window.home.originals.group.stopped.look = examine celui-ci séparément :

journal.window.home.originals.group.stopped.notkept = cela s’est arrêté, car certains de ces éléments n’ont pas pu être retirés de la liste.

journal.window.home.originals.group.stopped.owner = tu l’as arrêté.

journal.window.home.originals.group.stopped.partial = cela s’est arrêté, car l’une de ces suppressions ne s’est pas déroulée comme prévu.

journal.window.home.originals.group.stopped.refused = impossible de passer au lot d’originaux suivant. quelque chose d’autre utilise peut-être ces originaux, comme une sauvegarde ou ton journal ouvert dans une autre fenêtre.

journal.window.home.originals.group.stopped.unknown = cela s’est arrêté, car on ne sait pas ce qui est arrivé aux derniers.

journal.window.home.originals.group.stopped.unread = cela s’est arrêté, car les suivants n’ont pas pu être lus.

journal.window.home.originals.group.stopping = arrêt en cours. en attente de la fin des éléments déjà lancés.

journal.window.home.originals.group.unfinished = { $quantity ->
    [one] la suppression de { $recording_count } enregistrement ne s’est pas terminée. tu peux la terminer depuis la liste ci-dessous.
    [many] la suppression de { $recording_count } d’enregistrements ne s’est pas terminée. tu peux la terminer depuis la liste ci-dessous.
   *[other] la suppression de { $recording_count } enregistrements ne s’est pas terminée. tu peux la terminer depuis la liste ci-dessous.
    }

journal.window.home.originals.group.unread = impossible de lire ces originaux. rien n’a été supprimé.

journal.window.home.originals.group.wait = une suppression est en cours. tu pourras en supprimer ou en conserver d’autres quand elle sera terminée.

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
    [one] { $original_count } original a été supprimé ou mis à la corbeille. impossible de lire la corbeille pour savoir ce qu’il en est.
    [many] { $original_count } d’originaux ont été supprimés ou mis à la corbeille. impossible de lire la corbeille pour savoir ce qu’il en est.
   *[other] { $original_count } originaux ont été supprimés ou mis à la corbeille. impossible de lire la corbeille pour savoir ce qu’il en est.
    }

journal.window.home.originals.row.says.described = description : { $words }

journal.window.home.originals.row.says.heard = entendu : "{ $words }"

journal.window.home.originals.row.says.not.read = pas encore lu, il n’y a donc aucun mot à afficher.

journal.window.home.originals.row.says.nothing.heard = aucune parole détectée.

journal.window.home.originals.row.says.nothing.shown = aucun mot trouvé à l’écran.

journal.window.home.originals.row.says.private = tu as choisi d’exclure ceci, il n’y a donc aucun mot à afficher.

journal.window.home.originals.row.says.shown = à l’écran : "{ $words }"

journal.window.home.originals.row.says.unreadable = impossible de lire les mots.

journal.window.home.week.days.no.memory = aucun souvenir ici pour { $days }.

journal.window.home.week.days.nothing.shared = rien dans ton journal pour { $days }.

journal.window.shared.list.next = { $items }, { $next }

journal.window.shared.list.and = { $leading } et { $last }

journal.window.tiles.lede.browser = les tuiles s’ouvrent dans l’app solstone. tu peux les ajouter, les épingler et les retirer ici.

journal.window.year.thread.group.came.up.once = apparaissent un seul jour

journal.window.year.thread.group.seen.once = vu une seule fois

journal.setup.restore.reason.configuration.unconfirmed = ton journal a été restauré, mais ses paramètres de sauvegarde n’ont pas pu être confirmés. ouvre ton journal et vérifie que la sauvegarde chiffrée est activée.

journal.window.body.workout.trash.recovers.until.when = { $when ->
    [today] s’efface aujourd’hui sauf si tu le récupères.
    [tomorrow] s’efface demain sauf si tu le récupères.
   *[date] s’efface le { $erase_day } sauf si tu le récupères.
    }

journal.window.shared.day.grid.range.first = la plage de dates commence le { $start_day }. choisis le dernier jour.

journal.window.shared.day.grid.range.last = termine la plage de dates commencée le { $start_day }

journal.window.shared.day.grid.range.shown = affichage du { $first_day } au { $last_day }

journal.window.shared.diagnostic.console.context = contexte

journal.window.shared.diagnostic.console.reference = référence

journal.window.shared.diagnostic.console.time = heure

journal.window.shared.gate.drawer.not.measured = n/d

journal.window.shared.gate.drawer.seconds = { $seconds } s

journal.window.shared.gate.drawer.statements = propos

journal.window.shared.status.pane.visible.text.update.status.unknown = impossible de savoir s’il y a une mise à jour

journal.window.shell.connection.details = détails de connexion

journal.window.home.originals.copy.done.declined.gone = l’élément que tu as choisi n’est plus dans la liste. il a peut-être déjà été supprimé ou conservé.

journal.window.home.originals.copy.done.declined.gone.some = certains des éléments que tu as choisis ne sont plus dans la liste ; rien n’a donc été modifié. choisis à nouveau parmi ceux qui restent.

journal.window.search.response.segment.several.folders = plusieurs segments correspondent à { $segment } : { $folders }. lis un fichier dans l’un d’eux par son { $slot1 }.

journal.window.search.response.segment.several.streams = plusieurs segments correspondent à { $segment } : { $folders }. choisis-en un avec { $slot1 } ({ $streams }), ou lis un fichier dans l’un d’eux par son { $slot2 }.

journal.window.search.response.stream.misplaced = { $slot1 } nécessite { $slot2 } et ne peut pas être combiné avec { $slot3 }

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many = ton journal n’a pas pu vérifier tes sauvegardes à l’instant ; il les laisse donc telles quelles. pour retirer ces éléments aussi de tes sauvegardes, attends et efface-les plus tard.

journal.window.view.activities.keywords = activités, jour, journée, calendrier, agenda, facettes, fait, réunions

journal.window.view.agents.keywords = agents, claude, chatgpt, mcp, connecter, connexion, solstone.me, ia, assistant, accès, confidentialité, vie privée

journal.window.view.atmosphere.keywords = Atmosphere, Bluesky, PDS, AT Protocol, handle, identifiant, pseudo, solstone.me, Spaces

journal.window.view.backup.keywords = sauvegarde, restaurer, restauration, clé, chiffrée, copie, récupération, cloud, stockage

journal.window.view.body.keywords = corps, santé, sommeil, entraînement, sport, strava, oura, apple, cœur, fréquence cardiaque, pas, poids, forme

journal.window.view.curation.keywords = suggestions, tri, examen, vérifier, doublons, fusion, fusionner, sélection

journal.window.view.entities.keywords = entités, personnes, gens, noms, entreprises, sociétés, projets, outils, contacts, lieux

journal.window.view.experiences.keywords = expériences, épisodes, histoires, temps forts, moments, jours, journées, activités

journal.window.view.export.keywords = exportation, export, exporter, zip, télécharger, déplacer, portable, copie

journal.window.view.health.keywords = état, état du système, santé, erreurs, traitement, fonctionne, problème, panne, lent, mise à jour, version

journal.window.view.home.keywords = aujourd’hui, accueil, hier, résumé, résumé du matin, semaine

journal.window.view.import.keywords = importation, import, importer, téléverser, chatgpt, claude, gemini, calendrier, notes, strava, fichier, ajouter

journal.window.view.items.keywords = éléments, documents, notes, pdf, photos, captures d’écran, transcriptions, dossiers, importations, fichiers, images

journal.window.view.map.keywords = carte, localisation, lieu, lieux, endroit, où, gps, voyage, voyages, déplacements

journal.window.view.memories.date.holds = contient des entrées

journal.window.view.memories.keywords = souvenirs, transcriptions, jour, journée, chronologie, photos, conversations, lieux, audio, écran, enregistrement, dit, entendu, écouter

journal.window.view.network.keywords = réseau, appareils, associer, association, téléphone, ordinateur, privé, lien, qr, wifi, wi-fi, internet, connexion, tablette

journal.window.view.notifications.keywords = notifications, alertes, avis, historique

journal.window.view.search.keywords = recherche, rechercher, trouver, chercher, retrouver

journal.window.view.settings.keywords = paramètres, réglages, profil, facettes, clés, stockage, conservation, transcription, mot de passe, connexion, langue, fuseau horaire, confidentialité, vie privée, supprimer, corbeille, logs

journal.window.view.sources.keywords = sources, appareils, audio, écran, ajouté, micro, microphone, caméra, appareil photo, e-mail, navigateur, téléphone, confidentialité

journal.window.view.speakers.keywords = intervenants, voix, qui, dit, locuteur, personne qui parle

journal.window.view.stats.keywords = statistiques, utilisation, jetons, tokens, disque, heures, chiffres, nombres, stockage

journal.window.view.support.keywords = assistance, aide, signaler, bug, problème, contact, question

journal.window.view.thinking.keywords = réflexion, modèle, ia, traitement, local, claude, gemini, gpt, exécutions, chatgpt, clé api, confidentialité

journal.window.view.tiles.keywords = tuiles, web tiles, vues, apps, applications, dasl

journal.window.view.year.keywords = année, années, calendrier, lieux, personnes, gens, noms, semaines

journal.window.shared.app.timeout.stalled = la réponse a commencé, puis plus rien n’est arrivé pendant { $seconds } secondes.
journal.window.shared.app.timeout.waiting = aucune réponse n’est revenue au bout de { $seconds } secondes.
journal.window.shared.app.window.explanation.checking.the.trash.for.originals = recherche d’originaux dans la corbeille…
journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for = impossible de vérifier si la corbeille contient des originaux ; tu ne peux donc pas encore effacer ceci.
journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes = ce qui est retiré de tes sauvegardes inclut aussi les copies des originaux endommagés datant d’avant leur mise à la corbeille. ces copies peuvent inclure la dernière copie intacte.
journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash = les originaux endommagés restent dans la corbeille jusqu’à leur date d’effacement. une fois leur segment effacé, tu ne peux plus les récupérer.

journal.window.home.today.nothing.written.yet = aucune synthèse d’aujourd’hui pour l’instant. ton journal ajoute du contenu ici au fil de la journée.

journal.window.home.today.summary.not.written.yet = le résumé d’aujourd’hui n’est pas encore rédigé.

journal.window.shared.date.format.source.agent = ton agent

journal.window.shared.date.format.source.computer = ton ordinateur

journal.window.shared.date.format.source.device = ton appareil

journal.window.shared.date.format.source.ipad = ton ipad

journal.window.shared.date.format.source.iphone = ton iphone

journal.window.shared.date.format.source.mac = ton mac

journal.window.shared.date.format.source.named = { $source } ({ $name })

journal.window.shared.date.format.source.obsidian.notes = notes Obsidian

journal.window.shared.date.format.source.tablet = ta tablette

journal.window.shared.date.format.source.with.kind = { $source } · { $kind }

journal.window.activity.type.meeting = réunion

journal.window.activity.type.coding = programmation

journal.window.activity.type.browsing = navigation web

journal.window.activity.type.email = e-mail

journal.window.activity.type.messaging = messagerie

journal.window.activity.type.ai.conversation = conversation IA

journal.window.activity.type.writing = écriture

journal.window.activity.type.reading = lecture

journal.window.activity.type.video = vidéo

journal.window.activity.type.media = médias

journal.window.activity.type.gaming = jeux

journal.window.activity.type.social = réseaux sociaux

journal.window.activity.type.planning = planification

journal.window.activity.type.productivity = productivité

journal.window.activity.type.terminal = terminal

journal.window.activity.type.design = design

journal.window.activity.type.music = musique

journal.window.activity.type.idle = inactif

journal.window.activity.type.workout = entraînement

journal.window.activity.type.sleep = sommeil

journal.window.activity.type.mindfulness = pleine conscience

journal.window.activity.type.nap = sieste

journal.window.body.label.night = nuit

journal.window.body.label.nap = sieste

journal.window.body.label.session = séance

journal.window.body.label.long.sleep = long sommeil

journal.window.body.label.late.nap = sieste tardive

journal.window.body.label.workout = entraînement

journal.window.body.stage.asleep.core = sommeil léger (Core)

journal.window.body.stage.asleep.deep = sommeil profond

journal.window.body.stage.asleep.light = sommeil léger

journal.window.body.stage.asleep.rem = sommeil paradoxal (REM)

journal.window.body.stage.asleep.unspecified = sommeil non précisé

journal.window.body.stage.asleep = endormi

journal.window.body.stage.awake = éveillé

journal.window.body.stage.in.bed = au lit

journal.window.body.metric.heart.rate = fréquence cardiaque

journal.window.body.metric.resting.heart.rate = fréquence cardiaque au repos

journal.window.body.metric.walking.heart.rate.average = fréquence cardiaque moyenne en marchant

journal.window.body.metric.hrv.sdnn = variabilité de la fréquence cardiaque SDNN

journal.window.body.metric.hrv = VFC

journal.window.body.metric.overnight.hrv = VFC nocturne

journal.window.body.metric.blood.glucose = glycémie

journal.window.body.metric.oxygen.saturation = saturation en oxygène

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = SpO2 quotidienne

journal.window.body.metric.respiratory.rate = fréquence respiratoire

journal.window.body.metric.blood.pressure.systolic = pression artérielle systolique

journal.window.body.metric.blood.pressure.diastolic = pression artérielle diastolique

journal.window.body.metric.body.temperature = température corporelle

journal.window.body.metric.basal.body.temperature = température basale

journal.window.body.metric.body.mass = masse corporelle

journal.window.body.metric.weight = poids

journal.window.body.metric.body.fat.percentage = taux de masse grasse

journal.window.body.metric.vo2.max = VO2 max

journal.window.body.metric.step.count = nombre de pas

journal.window.body.metric.distance.walking.running = distance marche et course

journal.window.body.metric.distance.cycling = distance à vélo

journal.window.body.metric.distance.swimming = distance à la nage

journal.window.body.metric.flights.climbed = étages montés

journal.window.body.metric.headache = mal de tête

journal.window.body.metric.dietary.water = eau consommée

journal.window.body.metric.dietary.caffeine = caféine consommée

journal.window.body.metric.dietary.energy.consumed = énergie alimentaire consommée

journal.window.body.metric.daily.readiness = préparation quotidienne

journal.window.body.metric.daily.sleep = sommeil quotidien

journal.window.body.metric.daily.movement = mouvement quotidien

journal.window.body.metric.daily.stress = stress quotidien

journal.window.body.metric.daily.resilience = résilience quotidienne

journal.window.body.metric.cardiovascular.age = âge cardiovasculaire

journal.window.body.metric.daily.summary = résumé quotidien

journal.window.body.metric.sleep.scores = scores de sommeil

journal.window.body.metric.hydration = hydratation

journal.window.body.metric.fitness.age = âge physique

journal.window.body.metric.menstrual.cycle.summary = résumé du cycle menstruel

journal.window.body.metric.menstrual.cycle.day = jour du cycle menstruel

journal.window.body.metric.nutrition = nutrition

journal.setup.welcome.speech.waits = la transcription de la parole en { $language } n’est pas encore prête, donc tous tes enregistrements attendent là. ils sont transcrits automatiquement dès qu’elle est prête pour ton journal.

journal.window.body.hide.copy.check = vérifier

journal.window.body.hide.copy.no.answer.hide.day = les données du corps pour { $day } sont peut-être déjà masquées.

journal.window.body.hide.copy.no.answer.unhide.day = les données du corps pour { $day } sont peut-être déjà réaffichées.

journal.window.body.hide.data.not.hidden = les données du corps pour { $day } ne sont pas masquées.

journal.window.health.speech.packs.explanation.not.offered.yet = les enregistrements sont conservés et attendent. ils sont transcrits automatiquement dès que la transcription en { $language } est prête pour ton journal.

journal.window.home.languages.waits.body = { $language } nous tient à cœur, et nous travaillons à le prendre entièrement en charge. les boutons et menus ici ne changent pas avec le réglage de langue de ton journal ; ils suivent la langue de ton ordinateur quand tu ouvres cette vue depuis l’app journal ou, sur linux, en lançant "solstone journal open". la transcription de la parole en { $language } n’est pas encore prête, donc les nouveaux enregistrements attendent dans ton journal. ils sont transcrits automatiquement dès qu’elle est prête pour ton journal.

journal.window.home.originals.row.preview = voir ce moment

journal.window.more.dock.pins = la barre inférieure affiche les deux vues épinglées en premier.

journal.window.more.unfinished.heading = reprendre là où tu en étais

journal.window.more.unfinished.position = { $at } sur { $of }

journal.window.shared.change.page.over = cela n’a pas abouti, et cette page ne peut plus enregistrer. copie tout ce que tu veux garder, puis ouvre la page à nouveau.

journal.window.shared.leave.action = quitter

journal.window.shared.leave.page.question = ouvrir ceci recharge la page, et ce que tu n’as pas terminé est perdu. ouvrir quand même ?

journal.window.shared.leave.question = si tu quittes maintenant, ce que tu n’as pas terminé est perdu. quitter quand même ?

journal.window.shared.look.person.empty = ton journal n’a aucun détail sur { $person_name }, ou ce nom a été fusionné ou supprimé.

journal.window.shared.return.label = retour à la vue { $view }

journal.window.shared.return.position = { $position } sur { $total }

journal.window.shared.typed.discard = abandonner ce que tu as saisi

journal.window.shared.typed.unsaved = tu as saisi ceci ici, et ce n’est pas enregistré : { $text }

journal.window.tiles.add.file.limits = jusqu’à 4 Mo de contenu, envoi de 6 Mo.

journal.window.tiles.suggested.action.add.named = ajouter { $name }

journal.window.tiles.suggested.action.add.pin.named = ajouter et épingler { $name }

journal.window.tiles.suggested.action.dismiss.named = ignorer { $name }
