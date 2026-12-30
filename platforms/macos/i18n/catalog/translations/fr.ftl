journal.mac.admin.terminal.failure.title = impossible d’ouvrir le terminal d’administration

journal.mac.admin.terminal.menu.item.title = ouvrir le terminal d’administration

journal.mac.app.journal = journal

journal.mac.backup.setup.hint = la sauvegarde protège ton journal. configure-la depuis ton journal.

journal.mac.connection.invalid.response = l’app journal n’a pas pu lire la réponse de ton journal.

journal.mac.connection.link.failed = l’app journal n’a pas pu ouvrir ton journal dans ton navigateur. réessaie.

journal.mac.connection.refused = l’app journal n’a pas pu se connecter à ton journal sur ce mac.

journal.mac.connection.timed.out = l’app journal a attendu trop longtemps la réponse de ton journal. réessaie.

journal.mac.connection.unavailable = ton journal n’est pas encore prêt pour l’app journal. réessaie dans un instant.

journal.mac.devices.add.device = associer un appareil

journal.mac.devices.cancel = annuler

journal.mac.devices.close = fermer

journal.mac.devices.copied = copié ✓

journal.mac.devices.copy.link = copier le lien

journal.mac.devices.detail.network = { $network } · { $activity }

journal.mac.devices.detail.network.paired = { $network } · { $activity } · associé le { $date }

journal.mac.devices.detail.paired = { $activity } · associé le { $date }

journal.mac.devices.empty.body = associe un appareil pour qu’il rejoigne ton journal.

journal.mac.devices.empty.title = aucun appareil pour l’instant

journal.mac.devices.expires.in = expire dans { $minutes }:{ $seconds }

journal.mac.devices.link.expired.body = ouvre un nouveau lien pour associer un appareil.

journal.mac.devices.link.expired.title = lien expiré

journal.mac.devices.loading = chargement des appareils en cours...

journal.mac.devices.local.network.closed = fermé aux appareils de ton réseau

journal.mac.devices.local.network.closed.note = des appareils peuvent toujours s’associer via ton réseau privé quand il est activé. pour associer un téléphone ou un autre ordinateur via ton propre réseau, ouvre ton journal à ton propre réseau.

journal.mac.devices.local.network.closing.note = ton journal se ferme aux appareils de ton réseau. rouvre-le ici si tu veux que les appareils sur le même réseau s’associent directement.

journal.mac.devices.local.network.failed = impossible d’ouvrir ou de fermer ton journal aux appareils de ton réseau. réessaie.

journal.mac.devices.local.network.not.reachable = les appareils ne peuvent pas joindre ton journal pour l’instant.

journal.mac.devices.local.network.open = ouvert aux appareils de ton réseau

journal.mac.devices.local.network.open.cta = ouvrir aux appareils de ton réseau


journal.mac.devices.model.last.seen = dernière activité { $time }

journal.mac.devices.model.last.seen.just.now = dernière activité à l’instant

journal.mac.devices.model.last.seen.unknown = dernière activité inconnue

journal.mac.devices.model.never.connected = jamais connecté

journal.mac.devices.model.status = état { $status }

journal.mac.devices.not.ready.body = impossible de charger tes appareils pour l’instant. réessaie dans un instant.

journal.mac.devices.not.ready.title = les appareils ne sont pas prêts

journal.mac.devices.not.running.body = démarre le journal, puis réessaie.

journal.mac.devices.not.running.title = le journal n’est pas en cours d’exécution

journal.mac.devices.open.fresh.link = ouvrir un nouveau lien

journal.mac.devices.paired.done = terminé

journal.mac.devices.paired.heading = "{ $label }" peut maintenant joindre ton journal

journal.mac.devices.paired.heading.unnamed = un nouvel appareil peut maintenant joindre ton journal

journal.mac.devices.paired.note = sur cet appareil, vérifie qu’il affiche la même marque, puis réponds-y. tu ne l’as pas associé ?

journal.mac.devices.paired.note.anywhere = sur cet appareil, vérifie qu’il affiche la même marque, puis réponds-y. il peut joindre ton journal de n’importe où. tu ne l’as pas associé ?

journal.mac.devices.paired.remove.failed = impossible de dissocier cet appareil. réessaie ou retire-le dans la section appareils.

journal.mac.devices.paired.removed = appareil dissocié. il ne peut plus joindre ton journal tant qu’il n’est pas de nouveau associé.

journal.mac.devices.paired.unpair = dissocier cet appareil

journal.mac.devices.pairing.code = code d’association

journal.mac.devices.pairing.failed.title = impossible d’ouvrir l’association

journal.mac.devices.pairing.instructions = scanne ce code ou ouvre le lien sur l’appareil que tu veux associer.

journal.mac.devices.pairing.link.label = lien d’association

journal.mac.devices.pairing.local.network.closed.body = ton journal est fermé aux appareils de ton réseau ; un autre appareil ne peut donc pas encore le joindre directement. ouvre ton journal aux appareils de ton réseau pour continuer l’association, ou active ton réseau privé dans ton journal pour associer un appareil de n’importe où.

journal.mac.devices.pairing.local.network.closed.title = fermé aux appareils de ton réseau

journal.mac.devices.pairing.opening = ouverture de l’association en cours...

journal.mac.devices.pairing.title = associer un appareil

journal.mac.devices.pane.title = appareils

journal.mac.devices.peer.journals.header = autres journaux

journal.mac.devices.remove = retirer

journal.mac.devices.revoke.body = { $name } perd l’accès à ton journal. tu pourras l’associer de nouveau plus tard.{ $space1 }{ $detail }

journal.mac.devices.revoke.failed = impossible de retirer cet appareil

journal.mac.devices.revoke.title = retirer { $name } ?

journal.mac.devices.try.again = réessayer

journal.mac.devices.unnamed.device = appareil sans nom

journal.mac.devices.unnamed.journal = journal sans nom

journal.mac.devices.your.devices.header = tes appareils

journal.mac.events.completed = configuration réussie

journal.mac.events.completed.duration = configuration réussie ({ $duration_ms } ms)

journal.mac.events.doctor.check = { $space0 }[{ $label }] { $name } - { $detail }

journal.mac.events.doctor.started = diagnostic lancé

journal.mac.events.doctor.status = diagnostic : { $status }

journal.mac.events.doctor.summary = { $total ->
    [one] diagnostic : { $total } vérification (échecs : { $failed }, avertissements : { $warnings }, ignorées : { $skipped })
    [many] diagnostic : { $total } de vérifications (échecs : { $failed }, avertissements : { $warnings }, ignorées : { $skipped })
   *[other] diagnostic : { $total } vérifications (échecs : { $failed }, avertissements : { $warnings }, ignorées : { $skipped })
}

journal.mac.events.done = étape { $step } terminée ({ $outcome })

journal.mac.events.done.duration = étape { $step } terminée ({ $outcome }, { $duration_ms } ms)

journal.mac.events.fail = échec

journal.mac.events.failed = échec de la configuration

journal.mac.events.failed.step = échec de la configuration à l’étape { $failed_step }

journal.mac.events.malformed = [évènement mal formé] { $raw }

journal.mac.events.ok = ok

journal.mac.events.skip = passer

journal.mac.events.skipped = étape { $step } ignorée

journal.mac.events.skipped.reason = étape { $step } ignorée ({ $reason })

journal.mac.events.started = configuration lancée

journal.mac.events.started.version = configuration lancée (version { $version }, { $mode })

journal.mac.events.step = étape : { $step }

journal.mac.events.step.failed = échec de l’étape { $step } : { $message }

journal.mac.events.step.indexed = étape { $index }/{ $total } : { $step }

journal.mac.events.unknown = inconnu

journal.mac.events.unparseable = [ligne non analysable] { $raw }

journal.mac.events.unrecognized = [évènement non reconnu] { $raw }

journal.mac.events.warn = avertissement

journal.mac.events.warning = { $space0 }avertissement : { $text }

journal.mac.events.warning.fix = { $space0 }avertissement : { $text } (correctif : { $fix_hint })

journal.mac.first.run.model.setup.did.not.finish = la configuration ne s’est pas terminée

journal.mac.first.run.model.setup.reported.completion.twice = la configuration a signalé deux fois qu’elle était terminée

journal.mac.first.run.model.setup.timed.out = le délai de configuration a expiré

journal.mac.health.check.denied = refusée

journal.mac.health.check.granted = accordée

journal.mac.health.check.microphone = microphone

journal.mac.health.check.screen.recording = enregistrement de l’écran

journal.mac.health.check.unknown.checking.permissions = état inconnu, vérification des autorisations en cours

journal.mac.health.microphone.permission.help = ouvre Réglages Système › Confidentialité et sécurité et autorise { $product } dans Microphone

journal.mac.health.screen.permission.help = ouvre Réglages Système › Confidentialité et sécurité et autorise { $product } dans Enregistrement de l’écran et des sons du système

journal.mac.home.browser.explanation = cette app fait tourner ton journal sur ce mac. ton journal lui-même s’ouvre dans ton navigateur.

journal.mac.home.unconfigured = rien ici pour l’instant. la création de ton journal vient ensuite.

journal.mac.info.cfbundle.display.name = journal

journal.mac.info.cfbundle.name = journal

journal.mac.info.nshuman.readable.copyright = © 2026 { $company }. tous droits réservés.

journal.mac.local.endpoint.unavailable = ton journal n’est pas encore prêt pour l’app journal. réessaie dans un instant.

journal.mac.location.cancel = annuler

journal.mac.location.leave.setup.confirm = la configuration s’arrête.

journal.mac.location.new.journal.hosted.share = si tu y restaures la sauvegarde de ce journal, le nouveau journal la reprend, et ce journal-ci cesse d’effectuer des sauvegardes jusqu’à ce que tu les réactives.

journal.mac.location.other.journals = autres journaux sur ce mac

journal.mac.location.same.mark.template = ils ont la même marque. tes appareils joignent celui qui est en cours d’exécution.

journal.mac.location.shared.hosted.template = le journal dans { $path } partage cette sauvegarde chiffrée exploitée par { $company }. un seul journal peut l’utiliser. si ce journal cesse d’effectuer des sauvegardes, réactive-les dans le panneau de sauvegarde.

journal.mac.location.show.in.finder = afficher dans le Finder

journal.mac.location.start.new.journal = démarrer un nouveau journal

journal.mac.location.start.new.journal.confirm.template = ton journal dans { $path } s’arrête et reste sur place, sans modification. tu pourras restaurer une sauvegarde dans la configuration qui s’ouvre ensuite.

journal.mac.location.start.new.journal.confirm.title = démarrer un nouveau journal ?

journal.mac.location.start.new.journal.help = ton journal s’arrête et reste dans son dossier, sans modification. pendant la configuration, tu peux restaurer une sauvegarde. tu peux revenir à ce journal ici.

journal.mac.location.switch.button = basculer

journal.mac.location.switch.confirm.template = ton journal dans { $path } s’arrête et reste sur place, sans modification. tu peux y revenir ici.

journal.mac.location.switch.confirm.title.template = basculer vers le journal dans { $path } ?

journal.mac.location.switch.to.journal = basculer vers ce journal

journal.mac.lock.action = effacer le code PIN du tableau de bord

journal.mac.lock.body = tes souvenirs restent dans ton journal. le tableau de bord s’ouvrira sans code PIN sur chaque appareil.

journal.mac.lock.clear = effacer le code PIN

journal.mac.lock.failed = impossible d’effacer le code PIN du tableau de bord. réessaie.

journal.mac.lock.off = le code PIN du tableau de bord est désactivé.

journal.mac.lock.title = effacer le code PIN du tableau de bord ?

journal.mac.restart.journal.path.unreadable = échec du redémarrage : impossible de lire le chemin du journal

journal.mac.restart.restart.failed.journal.did.not.come.back = échec du redémarrage : le journal n’est pas revenu

journal.mac.restart.restart.failed.journal.did.not.restart = échec du redémarrage : le journal n’a pas redémarré

journal.mac.runtime.bundle.missing = l’environnement d’exécution natif fourni avec le journal est introuvable dans { $path }

journal.mac.runtime.child.admission.failed = impossible de vérifier l’admission du processus enfant du journal

journal.mac.runtime.child.containment.pending = confinement du processus enfant du journal en cours

journal.mac.runtime.child.unconfigured = le processus enfant du journal n’est pas configuré

journal.mac.runtime.couldn.t.get.ready.continuing = impossible de préparer { $library } ; l’exécution continue

journal.mac.runtime.executable.missing = l’exécutable natif { $product } fourni avec l’app est introuvable dans { $path }

journal.mac.runtime.installer.readiness.gate.failed = impossible de préparer le journal sur ce mac

journal.mac.runtime.journal.child.breaker.tripped = ton journal s’est arrêté de manière inattendue plusieurs fois en une minute

journal.mac.runtime.journal.child.containment.unresolved = ton journal s’est arrêté et la fermeture de tous ses processus n’a pas pu être confirmée

journal.mac.runtime.journal.drive.cannot.run = ton journal ne peut pas fonctionner sur ce disque, car il ne permet pas d’enregistrer les fichiers comme ton journal en a besoin. utilise un disque au format mac.

journal.mac.runtime.journal.materialize.failed = impossible de configurer ton journal. réessaie, et si le problème persiste, réinstalle l’app journal depuis solstone.app.

journal.mac.runtime.journal.readiness.timeout = le journal n’a pas été prêt dans le délai prévu

journal.mac.runtime.journal.setup.needed.before.upgrade = la configuration du journal est nécessaire avant de poursuivre la mise à niveau

journal.mac.runtime.journal.spawn.blocked.legacy.service = quelque chose d’autre est configuré pour faire tourner ton journal

journal.mac.runtime.journal.spawn.blocked.ports = les ports du journal sont encore utilisés

journal.mac.runtime.journal.spawn.port.check.failed = impossible de vérifier si les ports du journal sont libres

journal.mac.runtime.journal.spawn.port.held.elsewhere = ton journal ne peut pas démarrer, car une autre app utilise la connexion dont il a besoin sur ce mac. sur un mac partagé, c’est généralement le journal d’un autre compte.

journal.mac.runtime.journal.spawn.service.check.failed = impossible de savoir si quelque chose d’autre fait tourner ton journal

journal.mac.runtime.release.identity.missing = journal.app n’a pas d’identité de version valide

journal.mac.runtime.required.models.failed = échec de { $command } (code de sortie { $exit_code }, motif d’arrêt { $reason })

journal.mac.settings.backup = sauvegarde

journal.mac.settings.copied = copié

journal.mac.settings.copy = copier

journal.mac.settings.couldn.t.copy.select.the.text.and.copy.it = impossible de copier. sélectionne le texte et copie-le.

journal.mac.settings.disk.used = espace disque utilisé

journal.mac.settings.health = état

journal.mac.settings.launch.the.journal.when.you.log.in = lancer le journal à l’ouverture de ta session

journal.mac.settings.location = emplacement

journal.mac.settings.open.backup = ouvrir la sauvegarde

journal.mac.settings.open.your.journal = ouvrir ton journal

journal.mac.settings.restart = redémarrer

journal.mac.settings.run.state = état d’exécution

journal.mac.settings.run.state.link = état d’exécution →

journal.mac.settings.start = démarrer

journal.mac.settings.startup = démarrage

journal.mac.settings.stop = arrêter

journal.mac.settings.the.journal.app.is.available = l’app journal { $version } est disponible.

journal.mac.settings.the.journal.update.check.failed = la vérification des mises à jour du journal a échoué.

journal.mac.settings.update.failed.with.version = la vérification des mises à jour a échoué. l’app journal { $version } avait été trouvée lors d’une vérification précédente.

journal.mac.settings.update.needs.attention = mise à jour à vérifier

journal.mac.settings.view.journal.updates = voir les mises à jour du journal

journal.mac.settings.your.journal.at.a.glance = ton journal en un coup d’œil

journal.mac.settings.your.journal.mark.not.read.yet = ton journal, marque pas encore lue

journal.mac.setup.adopt.failed = impossible d’ouvrir ce journal

journal.mac.setup.adopt.landing.line = rien n’a bougé. ton journal a toujours été ici. tu le reconnais à sa marque.

journal.mac.setup.adopt.opening = ouverture de ce journal en cours

journal.mac.setup.adopt.title = journal trouvé

journal.mac.setup.back = retour

journal.mac.setup.choose.location = choisir

journal.mac.setup.chrome.of = { $done } sur { $total }

journal.mac.setup.continue.button = continuer

journal.mac.setup.continue.in.the.solstone.app = continuer dans l’app { $product }

journal.mac.setup.download.bytes = { $done } / { $total }

journal.mac.setup.finish.in.browser.line = cette fenêtre passe à la suite quand tu as terminé.

journal.mac.setup.finish.in.browser.title = termine la configuration dans ton navigateur

journal.mac.setup.folder.holds.another.journal = ce dossier chevauche celui d’un autre journal sur ce mac. choisis un autre dossier.

journal.mac.setup.go.back.to.the.journal.in = revenir au journal dans { $path }

journal.mac.setup.handoff.competing.setup = l’app { $product } termine déjà une autre configuration. termine-la dans l’app ou ouvre ce journal ici.

journal.mac.setup.handoff.held.pairing = l’app { $product } est déjà connectée à un journal. ouvre l’app { $product } pour changer cette connexion ou ouvre ce journal ici.

journal.mac.setup.handoff.not.delivered = impossible de poursuivre la configuration dans l’app { $product }.

journal.mac.setup.handoff.pending = la configuration n’a pas repris dans l’app { $product }. ouvre l’app pour continuer ou réessaie ici.

journal.mac.setup.journal.folder = dossier du journal

journal.mac.setup.location.field = emplacement

journal.mac.setup.login.item.change.failed = impossible de modifier le démarrage à l’ouverture de session.

journal.mac.setup.login.item.unavailable = le démarrage à l’ouverture de session n’est pas disponible depuis cet emplacement de l’app.

journal.mac.setup.name.location.title = créons ton journal sur ce mac

journal.mac.setup.on.this.mac = sur ce mac

journal.mac.setup.on.this.mac.description = les requêtes au modèle restent sur ce mac. le bouton "continuer" lance le téléchargement.

journal.mac.setup.open.your.journal = ouvrir ton journal

journal.mac.setup.reopen.in.browser.button = ouvrir la page de configuration

journal.mac.setup.restore.from.backup = restaurer à partir d’une sauvegarde

journal.mac.setup.set.up.solstone = configurer { $product }

journal.mac.setup.setup.progress.not.saved = impossible d’enregistrer l’avancement de la configuration.

journal.mac.setup.setup.subtitle = ça peut prendre une minute.

journal.mac.setup.setup.title = configuration de ton journal en cours

journal.mac.setup.start.automatically.help = démarre automatiquement à l’ouverture de ta session sur ce mac.

journal.mac.setup.start.setup = commencer la configuration

journal.mac.setup.step.progress = étape { $step } sur 7

journal.mac.setup.the.solstone.app = l’app { $product }

journal.mac.setup.the.solstone.app.description = fonctionne sur ce mac. ton micro, ton écran et le son de ton ordinateur restent chacun désactivés jusqu’à ce que tu les actives.

journal.mac.setup.thinking = réflexion

journal.mac.setup.thinking.description = aide ton journal à comprendre ce qu’il garde. tu choisis où elle se fait pendant la configuration ou plus tard.

journal.mac.setup.thinking.failed = impossible de terminer cette étape. réessaie.

journal.mac.setup.try.again = réessayer

journal.mac.setup.what.this.sets.up = ce que cette configuration met en place

journal.mac.setup.what.this.sets.up.journal = réside sur ce mac et garde tout ce qui y entre.

journal.mac.setup.where.does.thinking.happen = où se passe la réflexion ?

journal.mac.setup.where.does.thinking.happen.description = ton journal reste sur ce mac quel que soit ton choix. ce choix détermine seulement où se fait la réflexion.

journal.mac.setup.where.your.journal.lives = où se trouve ton journal

journal.mac.setup.where.your.journal.lives.description = tout ce que garde ton journal reste dans ce dossier sur ce mac.

journal.mac.setup.your.journal = ton journal

journal.mac.updates.deferred = la mise à jour de ton journal reprendra quand il sera prêt.

journal.mac.updates.ready.to.install = l’app journal { $version } est téléchargée et prête à être installée.

journal.mac.window.model.backup = sauvegarde

journal.mac.window.model.blocked = bloqué

journal.mac.window.model.devices = appareils

journal.mac.window.model.healthy = en cours d’exécution

journal.mac.window.model.home = accueil

journal.mac.window.model.journal = journal

journal.mac.window.model.location = emplacement

journal.mac.window.model.not.set = non défini

journal.mac.window.model.run.state = état d’exécution

journal.mac.window.model.running = en cours d’exécution

journal.mac.window.model.starting = démarrage en cours…

journal.mac.window.model.startup = démarrage

journal.mac.window.model.stopped = arrêté

journal.mac.window.model.unknown = inconnu

journal.mac.window.model.updates = mises à jour
journal.mac.setup.handoff.choice = pour changer de journal, termine la configuration dans l’app { $product } ou passe cette étape. tu pourras associer l’app plus tard dans la section appareils.
journal.mac.setup.handoff.claimed = la configuration a déjà commencé dans l’app { $product }. ouvre-la pour terminer.
journal.mac.setup.handoff.dismiss = passer la configuration de l’app
journal.mac.setup.handoff.dismiss.failed = impossible de passer la configuration de l’app. quitte et rouvre l’app journal pour vérifier la configuration.
journal.mac.setup.handoff.later = tu pourras associer l’app { $product } plus tard dans la section appareils.
journal.mac.setup.handoff.locked = termine la configuration dans l’app { $product } avant de changer de journal.

journal.mac.admin.terminal.failure.body = impossible d’ouvrir Terminal. réessaie.
journal.mac.admin.terminal.failure.terminal.missing = Terminal est introuvable sur ce mac.
journal.mac.devices.network.home = ce mac
journal.mac.devices.network.local = réseau local
journal.mac.setup.name.error.invalid = saisis ton nom en texte brut.
journal.mac.setup.name.error.required = saisis le nom que tu veux que ton journal utilise.
journal.mac.setup.name.help = ton journal l’utilise dans les résumés et les transcriptions, et pour reconnaître ta voix. tu peux le modifier à tout moment dans les paramètres.
journal.mac.setup.name.label = ton nom
journal.mac.setup.name.placeholder = prénom, ou comment on t’appelle

journal.mac.setup.runner.failed = impossible de terminer la configuration de ton journal. réessaie.

journal.mac.setup.details = détails techniques

journal.mac.setup.directory.failed = impossible de préparer les dossiers nécessaires à l’app journal. vérifie que tu disposes d’espace sur ce mac, puis réessaie.

journal.mac.setup.help = obtenir de l’aide

journal.mac.setup.identity.refused = l’app journal n’a pas pu confirmer qu’elle peut utiliser ce journal. obtiens de l’aide avant de réessayer.

journal.mac.setup.location.invalid = ton journal ne peut pas fonctionner ici. choisis un autre dossier sur un disque au format mac.

journal.mac.setup.skills = skills du journal
