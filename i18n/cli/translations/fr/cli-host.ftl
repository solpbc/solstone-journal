journal.cli.about.os.release.unavailable = à propos : { $release_file } indisponible : { $error }

journal.cli.about.resource.unavailable = impossible de lire les informations à propos du journal. vérifie que ton journal fonctionne, puis réessaie.

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.check.disk.error = impossible de vérifier l’espace libre dans { $path } : { $message }

journal.cli.check.disk.free = { $gb } Go libres dans { $path } (20 Go nécessaires)

journal.cli.check.disk.low = le journal et les modèles locaux ont besoin d’au moins 20 Go libres. { $path } dispose de { $gb } Go

journal.cli.check.disk.overflow = dépassement lors du calcul de l’espace libre

journal.cli.check.feedback = Ce résultat te semble incorrect pour ton ordinateur ? Une correction est la bienvenue — { $url }

journal.cli.check.gpu.absent = aucun GPU utilisable trouvé. Les modèles locaux fournis exigent un GPU matériel

journal.cli.check.gpu.absent.linux = aucun GPU utilisable trouvé. Les modèles locaux fournis exigent un GPU matériel avec au moins 6 Go de mémoire

journal.cli.check.gpu.cuda.integrity = échec d’intégrité de l’environnement d’exécution CUDA

journal.cli.check.gpu.low.linux = le GPU { $gpu } dispose de { $gb } Go. Les modèles locaux fournis exigent au moins 6 Go

journal.cli.check.gpu.low.windows = le GPU { $gpu } dispose de { $gb } Go. Les modèles locaux fournis exigent au moins 6 Go

journal.cli.check.gpu.nvidia = GPU NVIDIA avec { $gb } Go

journal.cli.check.gpu.nvidia.cpu = GPU NVIDIA avec { $gb } Go ; sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.check.gpu.nvidia.low = le GPU NVIDIA dispose de { $gb } Go. Les modèles locaux fournis exigent au moins 6 Go

journal.cli.check.gpu.nvidia.unknown = GPU NVIDIA détecté, mais mémoire illisible. Impossible de savoir si le GPU est prêt

journal.cli.check.gpu.readiness.unknown = impossible de déterminer si le GPU est prêt : { $error }

journal.cli.check.gpu.render.permission = un nœud de rendu GPU existe sous { $path }, mais ce compte ne peut pas l’ouvrir. Ajoute ton compte au groupe render avec "{ $repair }", ferme puis rouvre ta session et relance "{ $command }"

journal.cli.check.gpu.unified = GPU NVIDIA avec { $gb } Go (mémoire unifiée)

journal.cli.check.gpu.unified.cpu = GPU NVIDIA avec { $gb } Go (mémoire unifiée) ; sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.check.gpu.unknown = impossible de lire la mémoire GPU. la réflexion locale exige au moins 6 Go

journal.cli.check.gpu.vulkan = GPU Vulkan { $gpu } avec { $gb } Go

journal.cli.check.gpu.vulkan.cpu = GPU Vulkan { $gpu } avec { $gb } Go ; sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.check.gpu.vulkan.incomplete = aucun GPU NVIDIA trouvé et la vérification Vulkan n’a pas abouti. Impossible de savoir si le GPU est prêt

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = disque

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = mémoire

journal.cli.check.label.platform = plateforme

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [bloqué]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [inconnu]

journal.cli.check.marker.warn = [avertissement]

journal.cli.check.memory.available = mémoire totale suffisante, mais seulement { $gb } Go libres pour l’instant. Ferme quelques apps avant le chargement des modèles locaux

journal.cli.check.memory.eligible = { $gb } Go de mémoire, minimum de 16 Go atteint

journal.cli.check.memory.minimum = Apple Silicon exige au moins 16 Go de mémoire pour les modèles locaux fournis (ce Mac dispose de { $gb } Go)

journal.cli.check.memory.unknown = impossible de vérifier la mémoire disponible

journal.cli.check.overall.blocked = Pas prêt : cet ordinateur ne peut pas encore exécuter les modèles locaux fournis.

journal.cli.check.overall.ready = Configuration prête. Installe maintenant le journal en suivant { $file }

journal.cli.check.overall.warning = Presque prêt (voir les avertissements ci-dessus). tu peux installer le journal : voir { $file }

journal.cli.check.platform.apple = macOS Apple Silicon (arm64)

journal.cli.check.platform.intel = Les Mac Intel ne sont pas pris en charge. Utilise un Mac Apple Silicon, ou exécute le journal sous Linux pris en charge.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } ne peut pas encore exécuter les modèles locaux fournis. plateformes prises en charge : macos apple silicon, linux x86_64/aarch64 et windows x86_64/aarch64.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } Go de mémoire système, c’est peu. Au moins 8 Go sont recommandés

journal.cli.check.ram.total = { $gb } Go de mémoire système

journal.cli.check.ram.unknown = impossible de vérifier la mémoire système

journal.cli.check.title = { $command } — cet ordinateur peut-il exécuter le journal avec les modèles locaux fournis ?

journal.cli.doctor.backlog.backfill.consolidation.failed = échec de la mise à jour des entités de l’historique ancien : { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = corrige la cause de l’erreur ci-dessus, supprime { $path } s’il existe et redémarre ton journal pour réessayer

journal.cli.doctor.backlog.backfill.consolidation.unreadable = impossible de lire l’état de la mise à jour des entités de l’historique ancien : { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
    [one] tranche { $band } : { $recordings } segment prêt / { $recordings_left } restant, { $outputs } { $output_count ->
        [one] résultat quotidien prêt
        [many] de résultats quotidiens prêts
       *[other] résultats quotidiens prêts
    } / { $outputs_left } à traiter, { $activities } { $activity_count ->
        [one] activité restante
        [many] d’activités restantes
       *[other] activités restantes
    }, { $requests } { $request_count ->
        [one] demande du propriétaire
        [many] de demandes du propriétaire
       *[other] demandes du propriétaire
    }, { $permission } en attente d’autorisation, { $prerequisites } en attente des prérequis
    [many] tranche { $band } : { $recordings } de segments prêts / { $recordings_left } restants, { $outputs } { $output_count ->
        [one] résultat quotidien prêt
        [many] de résultats quotidiens prêts
       *[other] résultats quotidiens prêts
    } / { $outputs_left } à traiter, { $activities } { $activity_count ->
        [one] activité restante
        [many] d’activités restantes
       *[other] activités restantes
    }, { $requests } { $request_count ->
        [one] demande du propriétaire
        [many] de demandes du propriétaire
       *[other] demandes du propriétaire
    }, { $permission } en attente d’autorisation, { $prerequisites } en attente des prérequis
   *[other] tranche { $band } : { $recordings } segments prêts / { $recordings_left } restants, { $outputs } { $output_count ->
        [one] résultat quotidien prêt
        [many] de résultats quotidiens prêts
       *[other] résultats quotidiens prêts
    } / { $outputs_left } à traiter, { $activities } { $activity_count ->
        [one] activité restante
        [many] d’activités restantes
       *[other] activités restantes
    }, { $requests } { $request_count ->
        [one] demande du propriétaire
        [many] de demandes du propriétaire
       *[other] demandes du propriétaire
    }, { $permission } en attente d’autorisation, { $prerequisites } en attente des prérequis
}

journal.cli.doctor.backlog.caught = à jour

journal.cli.doctor.backlog.caught.capped = { $day_count ->
    [one] à jour ; { $days } jour traité avec { $unit_count ->
        [one] une unité quotidienne ayant atteint sa limite
        [many] des unités quotidiennes ayant atteint leur limite
       *[other] des unités quotidiennes ayant atteint leur limite
    }
    [many] à jour ; { $days } de jours traités avec { $unit_count ->
        [one] une unité quotidienne ayant atteint sa limite
        [many] des unités quotidiennes ayant atteint leur limite
       *[other] des unités quotidiennes ayant atteint leur limite
    }
   *[other] à jour ; { $days } jours traités avec { $unit_count ->
        [one] une unité quotidienne ayant atteint sa limite
        [many] des unités quotidiennes ayant atteint leur limite
       *[other] des unités quotidiennes ayant atteint leur limite
    }
}

journal.cli.doctor.backlog.change.recorded = { $name } a consigné une modification sur { $location } ; règle-la avant de relancer le traitement de ce jour

journal.cli.doctor.backlog.change.started = { $name } a peut-être commencé une modification sur { $location } sans en confirmer la fin ; règle la modification en cours avant de relancer le traitement

journal.cli.doctor.backlog.checked = travail récent vérifié

journal.cli.doctor.backlog.checked.capped = { $day_count ->
    [one] travail récent vérifié ; { $days } jour traité avec { $unit_count ->
        [one] une unité quotidienne ayant atteint sa limite
        [many] des unités quotidiennes ayant atteint leur limite
       *[other] des unités quotidiennes ayant atteint leur limite
    }
    [many] travail récent vérifié ; { $days } de jours traités avec { $unit_count ->
        [one] une unité quotidienne ayant atteint sa limite
        [many] des unités quotidiennes ayant atteint leur limite
       *[other] des unités quotidiennes ayant atteint leur limite
    }
   *[other] travail récent vérifié ; { $days } jours traités avec { $unit_count ->
        [one] une unité quotidienne ayant atteint sa limite
        [many] des unités quotidiennes ayant atteint leur limite
       *[other] des unités quotidiennes ayant atteint leur limite
    }
}

journal.cli.doctor.backlog.deferred = { $name } s’est arrêté sur { $location } ; une nouvelle tentative est possible après le changement de jour local

journal.cli.doctor.backlog.deferred.reason = { $name } s’est arrêté sur { $location } (motif : { $reason }) ; une nouvelle tentative est possible après le changement de jour local

journal.cli.doctor.backlog.eligible = { $name } s’est arrêté sur { $location } ; nouvel essai possible à la prochaine exécution admissible

journal.cli.doctor.backlog.eligible.reason = { $name } s’est arrêté sur { $location } (motif : { $reason }) ; nouvel essai possible à la prochaine exécution admissible

journal.cli.doctor.backlog.empty.date = aucune

journal.cli.doctor.backlog.exhausted = { $name } s’est arrêté sur { $location } après sa nouvelle tentative automatique ; exécute { $command }

journal.cli.doctor.backlog.exhausted.reason = { $name } s’est arrêté sur { $location } (motif : { $reason }) après sa nouvelle tentative automatique ; exécute { $command }

journal.cli.doctor.backlog.hold.retry = { $day } : { $reason } (retenter { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; mis de côté : { $holds }
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; mis de côté : { $holds }
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; mis de côté : { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; dernière progression connue ; mis de côté : { $holds }
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; dernière progression connue ; mis de côté : { $holds }
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; dernière progression connue ; mis de côté : { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; dernière progression connue
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; dernière progression connue
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen incomplet ; dernière progression connue
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; mis de côté : { $holds }
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; mis de côté : { $holds }
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; mis de côté : { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; dernière progression connue ; mis de côté : { $holds }
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; dernière progression connue ; mis de côté : { $holds }
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; dernière progression connue ; mis de côté : { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
    [one] { $inspected } sur { $total } jour examiné, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; dernière progression connue
    [many] { $inspected } sur { $total } de jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; dernière progression connue
   *[other] { $inspected } sur { $total } jours examinés, du { $oldest } au { $newest }, au { $as_of } ; { $bands } ; examen du journal entier ; dernière progression connue
}

journal.cli.doctor.backlog.pending = en attente : { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
    [one] { $pending } jour en attente, { $stuck } { $stuck_count ->
        [one] jour bloqué
        [many] de jours bloqués
       *[other] jours bloqués
    }
    [many] { $pending } de jours en attente, { $stuck } { $stuck_count ->
        [one] jour bloqué
        [many] de jours bloqués
       *[other] jours bloqués
    }
   *[other] { $pending } jours en attente, { $stuck } { $stuck_count ->
        [one] jour bloqué
        [many] de jours bloqués
       *[other] jours bloqués
    }
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
    [one] { $pending } jour en attente, { $stuck } { $stuck_count ->
        [one] jour bloqué
        [many] de jours bloqués
       *[other] jours bloqués
    } ; le plus ancien en attente : { $day }
    [many] { $pending } de jours en attente, { $stuck } { $stuck_count ->
        [one] jour bloqué
        [many] de jours bloqués
       *[other] jours bloqués
    } ; le plus ancien en attente : { $day }
   *[other] { $pending } jours en attente, { $stuck } { $stuck_count ->
        [one] jour bloqué
        [many] de jours bloqués
       *[other] jours bloqués
    } ; le plus ancien en attente : { $day }
}

journal.cli.doctor.backlog.resolve = { $name } s’est arrêté sur { $location } ; résous le conflit avant de relancer le traitement d’un jour passé

journal.cli.doctor.backlog.resolve.reason = { $name } s’est arrêté sur { $location } (motif : { $reason }) ; résous le conflit avant de relancer le traitement d’un jour passé

journal.cli.doctor.backlog.retry = { $name } s’est arrêté sur { $location } ; exécute { $command }

journal.cli.doctor.backlog.retry.reason = { $name } s’est arrêté sur { $location } (motif : { $reason }) ; exécute { $command }

journal.cli.doctor.backlog.review.started = { $name } a peut-être commencé une modification lors de la vérification d’une entité sur { $location } sans en confirmer la fin ; règle-la avant de relancer le traitement

journal.cli.doctor.backlog.stuck = bloqué : { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
    [one] traitement incomplet pour { $activities } activité sur { $days } { $day_count ->
        [one] jour terminé
        [many] de jours terminés
       *[other] jours terminés
    }
    [many] traitement incomplet pour { $activities } d’activités sur { $days } { $day_count ->
        [one] jour terminé
        [many] de jours terminés
       *[other] jours terminés
    }
   *[other] traitement incomplet pour { $activities } activités sur { $days } { $day_count ->
        [one] jour terminé
        [many] de jours terminés
       *[other] jours terminés
    }
}

journal.cli.doctor.backlog.unknown = inconnu : { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
    [one] impossible de tout déterminer ; { $days } jour inconnu
    [many] impossible de tout déterminer ; { $days } de jours inconnus
   *[other] impossible de tout déterminer ; { $days } jours inconnus
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] lien avec la configuration inconnu ; historique uniquement
    [unknown] lien avec la configuration actuelle indisponible
    [superseded] configuration remplacée ; historique uniquement
    [current] correspond à la configuration sélectionnée
   *[invalid] lien consigné avec la configuration indisponible
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] sauvegarde activée ; dernière tentative consignée : copie réussie le { $date } ; certains fichiers n’ont pas été copiés ; { $history } ; { $association }
    [incomplete] sauvegarde activée ; dernière tentative consignée : copie incomplète le { $date } ; certains fichiers n’ont pas été copiés ; { $history } ; { $association }
   *[failed] sauvegarde activée ; dernière tentative consignée : échec le { $date } ; certains fichiers n’ont pas été copiés ; { $history } ; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] sauvegarde activée ; dernière tentative consignée : copie réussie le { $date } ; dépôt verrouillé ; { $history } ; { $association }
    [incomplete] sauvegarde activée ; dernière tentative consignée : copie incomplète le { $date } ; dépôt verrouillé ; { $history } ; { $association }
   *[failed] sauvegarde activée ; dernière tentative consignée : échec le { $date } ; dépôt verrouillé ; { $history } ; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] sauvegarde activée ; dernière tentative consignée : copie réussie le { $date } ; { $history } ; { $association }
    [incomplete] sauvegarde activée ; dernière tentative consignée : copie incomplète le { $date } ; { $history } ; { $association }
   *[failed] sauvegarde activée ; dernière tentative consignée : échec le { $date } ; { $history } ; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] sauvegarde activée ; dernière tentative consignée : copie réussie le { $date } ; clé de sauvegarde refusée ; { $history } ; { $association }
    [incomplete] sauvegarde activée ; dernière tentative consignée : copie incomplète le { $date } ; clé de sauvegarde refusée ; { $history } ; { $association }
   *[failed] sauvegarde activée ; dernière tentative consignée : échec le { $date } ; clé de sauvegarde refusée ; { $history } ; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] sauvegarde activée ; dernière tentative consignée : copie réussie le { $date } ; délai dépassé ; { $history } ; { $association }
    [incomplete] sauvegarde activée ; dernière tentative consignée : copie incomplète le { $date } ; délai dépassé ; { $history } ; { $association }
   *[failed] sauvegarde activée ; dernière tentative consignée : échec le { $date } ; délai dépassé ; { $history } ; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] sauvegarde activée ; dernière tentative consignée : copie réussie le { $date } ; cause inconnue ; { $history } ; { $association }
    [incomplete] sauvegarde activée ; dernière tentative consignée : copie incomplète le { $date } ; cause inconnue ; { $history } ; { $association }
   *[failed] sauvegarde activée ; dernière tentative consignée : échec le { $date } ; cause inconnue ; { $history } ; { $association }
}

journal.cli.doctor.backup.date.unknown = date inconnue

journal.cli.doctor.backup.details = ouvre la page de sauvegarde ou d’état dans ton journal pour en savoir plus

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
    [one] dernière copie réussie (historique) : instantané { $snapshot } du { $date }, il y a { $seconds } seconde ; copie incomplète, certains fichiers n’ont pas été copiés ; couverture et vérification actuelles inconnues
    [many] dernière copie réussie (historique) : instantané { $snapshot } du { $date }, il y a { $seconds } de secondes ; copie incomplète, certains fichiers n’ont pas été copiés ; couverture et vérification actuelles inconnues
   *[other] dernière copie réussie (historique) : instantané { $snapshot } du { $date }, il y a { $seconds } secondes ; copie incomplète, certains fichiers n’ont pas été copiés ; couverture et vérification actuelles inconnues
}

journal.cli.doctor.backup.history.incomplete.undated = dernière copie réussie (historique) : instantané { $snapshot } du { $date }, âge inconnu ; copie incomplète, certains fichiers n’ont pas été copiés ; couverture et vérification actuelles inconnues

journal.cli.doctor.backup.history.success.dated = { $quantity ->
    [one] dernière copie réussie (historique) : instantané { $snapshot } du { $date }, il y a { $seconds } seconde ; couverture et vérification actuelles inconnues
    [many] dernière copie réussie (historique) : instantané { $snapshot } du { $date }, il y a { $seconds } de secondes ; couverture et vérification actuelles inconnues
   *[other] dernière copie réussie (historique) : instantané { $snapshot } du { $date }, il y a { $seconds } secondes ; couverture et vérification actuelles inconnues
}

journal.cli.doctor.backup.history.success.undated = dernière copie réussie (historique) : instantané { $snapshot } du { $date }, ancienneté inconnue ; couverture et vérification actuelles inconnues

journal.cli.doctor.backup.history.unknown = dernière copie réussie inconnue

journal.cli.doctor.backup.invalid.history = sauvegarde activée ; état consigné indisponible ; { $history }

journal.cli.doctor.backup.paused.history = tu as mis la sauvegarde en pause depuis le { $date } ; { $history }

journal.cli.doctor.backup.snapshot.unknown = inconnu

journal.cli.doctor.backup.status.invalid.pause = état de la sauvegarde indisponible : paramètre de mise en pause invalide

journal.cli.doctor.backup.status.invalid.settings = état de la sauvegarde indisponible : paramètres de sauvegarde invalides

journal.cli.doctor.backup.status.invalid.switch = état de la sauvegarde indisponible : paramètre d’activation invalide

journal.cli.doctor.backup.status.no.attempt = sauvegarde activée ; aucune tentative consignée

journal.cli.doctor.backup.status.off = sauvegarde désactivée

journal.cli.doctor.backup.status.unavailable.journal = état de la sauvegarde indisponible : journal illisible

journal.cli.doctor.backup.status.unavailable.settings = état de la sauvegarde indisponible : paramètres illisibles

journal.cli.doctor.backup.status.unconfigured = sauvegarde non configurée

journal.cli.doctor.brain.age.unknown = inconnu

journal.cli.doctor.brain.no.component = aucun

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = inconnu : état du système de réflexion indisponible

journal.cli.doctor.brain.unknown.reason = inconnu : { $reason }

journal.cli.doctor.capture.health.active = { $rollup } ; l’app { $brand } est à jour sur chaque appareil qui a ajouté des données à ton journal

journal.cli.doctor.capture.health.data.unavailable = { $rollup } ; activité des appareils indisponible

journal.cli.doctor.capture.health.inspect = ouvre { $health_path } pour examiner chaque appareil

journal.cli.doctor.capture.health.no.senders = { $rollup } ; l’app { $brand } n’a encore rien ajouté à ton journal

journal.cli.doctor.capture.health.quiet = { $rollup } ; aucun envoi refusé consigné ; consulte les appareils pour les heures des derniers envois

journal.cli.doctor.capture.health.registry.unavailable = { $rollup } ; liste des appareils indisponible

journal.cli.doctor.capture.recent = le dernier ajout de l’app { $brand } sur { $client } remonte à { $hours } h

journal.cli.doctor.capture.recent.sources = { $quantity ->
    [one] le dernier ajout de l’app { $brand } sur { $client } remonte à { $hours } h ({ $sources } à vérifier)
    [many] le dernier ajout de l’app { $brand } sur { $client } remonte à { $hours } h ({ $sources } à vérifier)
   *[other] le dernier ajout de l’app { $brand } sur { $client } remonte à { $hours } h ({ $sources } à vérifier)
}

journal.cli.doctor.capture.rollup = { $rollup } ; { $devices }

journal.cli.doctor.capture.sources = l’app { $brand } sur { $client } rencontre un problème pour ajouter { $sources }

journal.cli.doctor.capture.trouble = l’app { $brand } sur { $client } rencontre un problème pour ajouter des données

journal.cli.doctor.capture.trouble.sources = { $quantity ->
    [one] l’app { $brand } sur { $client } rencontre un problème pour ajouter des données ({ $sources } à vérifier)
    [many] l’app { $brand } sur { $client } rencontre un problème pour ajouter des données ({ $sources } à vérifier)
   *[other] l’app { $brand } sur { $client } rencontre un problème pour ajouter des données ({ $sources } à vérifier)
}

journal.cli.doctor.check.deferred = groupe de vérifications reporté : { $set }

journal.cli.doctor.client.binding.active = active client records={ $records }; unbound=0; l’association par { $certificate_term } fait foi

journal.cli.doctor.client.delivery.stall.activity.unavailable = activité des appareils indisponible

journal.cli.doctor.client.delivery.stall.inspect = ouvre { $health_path } pour examiner l’envoi refusé

journal.cli.doctor.client.delivery.stall.list.unavailable = liste des appareils indisponible

journal.cli.doctor.client.delivery.stall.no.senders = l’app { $brand } n’a encore rien ajouté à ton journal

journal.cli.doctor.client.delivery.stall.quiet = aucun envoi refusé consigné ; consulte les appareils pour les heures des derniers envois

journal.cli.doctor.client.ingest.health.healthy = aucun échec de réception depuis les appareils

journal.cli.doctor.client.ingest.health.rejection = échec de réception depuis l’appareil { $device } : { $reason }, { $attempts } fois depuis { $since }

journal.cli.doctor.client.ingest.health.repair = mets l’appareil à jour ou redémarre-le, puis vérifie qu’un envoi valide met fin au refus

journal.cli.doctor.client.transport.refusal.healthy = aucun appareil n’a vu ses requêtes refusées ces 7 derniers jours

journal.cli.doctor.client.transport.refusal.repair = la connexion est encombrée, mais elle n’a pas été interrompue. Signale-le si ça se reproduit

journal.cli.doctor.clients.ledger.unavailable = registre des clients autorisés indisponible : { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = écriture impossible dans le répertoire de configuration du service : { $path }

journal.cli.doctor.config.dir.readable.config.will.create = répertoire personnel accessible en écriture ; l’installation créera { $path }

journal.cli.doctor.config.dir.readable.config.writable = écriture possible dans les répertoires personnel et de config du service ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = le répertoire personnel n’existe pas : { $path }

journal.cli.doctor.config.dir.readable.home.unusable = le répertoire personnel ne permet pas la lecture et l’écriture : { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = impossible de trouver le répertoire de base du propriétaire : { $error }

journal.cli.doctor.config.dir.readable.owner.windows = le répertoire de base du propriétaire Windows est lisible uniquement sous Windows

journal.cli.doctor.config.restore = répare { $config_file } ou restaure-le depuis une sauvegarde

journal.cli.doctor.context.failed = le diagnostic n’a pas pu déterminer le contexte : { $error }

journal.cli.doctor.default.stt.ready.backend = le moteur configuré est { $backend } ; vérification de parakeet sans objet

journal.cli.doctor.default.stt.ready.download = le modèle parakeet { $coreml } n’a pas été téléchargé. Récupère-le avec : { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = modèle parakeet prêt dans { $path }

journal.cli.doctor.default.stt.ready.unsupported = parakeet non pris en charge sur cette plateforme

journal.cli.doctor.delivery.rejected = le journal a refusé un envoi de { $client }

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
    [one] le journal a refusé un envoi de { $client } ({ $sources } à vérifier)
    [many] le journal a refusé un envoi de { $client } ({ $sources } à vérifier)
   *[other] le journal a refusé un envoi de { $client } ({ $sources } à vérifier)
}

journal.cli.doctor.device.day.listing.chronicle.error = flux des appareils indisponibles : chronologie illisible : { $error }

journal.cli.doctor.device.day.listing.continuity.error = flux des appareils indisponibles : continuité des flux illisible : { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = flux des appareils indisponibles : continuité des flux illisible : enregistrement de continuité mal formé ou non pris en charge

journal.cli.doctor.device.day.listing.fault = jour { $day }, flux { $stream }, appareil { $device } : { $reason }

journal.cli.doctor.device.day.listing.readable = le journal peut lire les { $days } derniers jours de chaque appareil associé

journal.cli.doctor.device.day.listing.record.line = flux des appareils indisponibles : registre illisible : enregistrement { $record } mal formé, données invalides dans { $path } à la ligne { $line }

journal.cli.doctor.device.day.listing.record.malformed = flux des appareils indisponibles : registre illisible : enregistrement { $record } mal formé, données invalides dans { $path }

journal.cli.doctor.device.day.listing.registry.error = flux des appareils indisponibles : registre illisible : { $error }

journal.cli.doctor.device.day.listing.repair = l’appareil qui synchronise ce jour est informé que le journal ne peut pas le lire ; une app { $brand } antérieure au correctif 2026-09 l’affiche hors ligne ; examine les segments du répertoire du flux nommé et leur { $events_file }

journal.cli.doctor.device.day.listing.streams.unbound = aucun flux d’appareil associé

journal.cli.doctor.device.refusal.count = { $quantity ->
    [one] une requête de l’appareil { $device } a été refusée : { $reason }, { $attempts } fois jusqu’au { $last_seen }
    [many] des requêtes de l’appareil { $device } ont été refusées : { $reason }, { $attempts } fois jusqu’au { $last_seen }
   *[other] des requêtes de l’appareil { $device } ont été refusées : { $reason }, { $attempts } fois jusqu’au { $last_seen }
}

journal.cli.doctor.devices.absent = aucun appareil enregistré

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } de plus

journal.cli.doctor.devices.unavailable = fiches des appareils indisponibles : { $error }

journal.cli.doctor.disk.space.layout.unsupported = la racine d’installation déterminée n’est pas une arborescence d’installation au format prévu

journal.cli.doctor.disk.space.package.install = une installation par paquet est remplacée sur place lors d’une mise à jour, sans deuxième copie

journal.cli.doctor.disk.space.root.unresolved = impossible de déterminer la racine de l’installation à partir du répertoire des binaires : { $path }

journal.cli.doctor.disk.space.size.overflow = dépassement lors du calcul de l’arborescence d’installation dans { $path }

journal.cli.doctor.disk.space.size.unreadable = impossible de mesurer l’arborescence d’installation dans { $path } : { $error }

journal.cli.doctor.disk.space.space.available = { $free_gib } { $gib } libres sur le système de fichiers de { $path } ({ $required_gib } { $gib } pour une deuxième copie de cette installation avec une marge)

journal.cli.doctor.disk.space.space.inspect = impossible de vérifier l’espace libre dans { $path } : { $error }

journal.cli.doctor.disk.space.space.low = seulement { $free_gib } { $gib } libres sur le système de fichiers de { $path } ; { $required_gib } { $gib } pour une deuxième copie de l’installation avec une marge

journal.cli.doctor.disk.space.space.unreadable = impossible de lire l’espace libre dans { $path }

journal.cli.doctor.durability.action.recovered = aucune action nécessaire : les enregistrements récupérés restent à côté des originaux et sont indiqués ici

journal.cli.doctor.durability.action.refused = le journal ne démarrera qu’une fois ce problème réglé ; chaque ligne ci-dessus précise si un redémarrage de l’ordinateur suffit ou s’il faut de l’aide

journal.cli.doctor.durability.action.unreadable = vérifie les chemins sous "examen impossible" ; les enregistrements récupérés restent à côté des originaux et sont indiqués ici

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, terminé
    [escalated] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, arrêté (escalated: true)
    [retired] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, arrêté
    [unacknowledged] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, jamais confirmé
    [spawn] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, échec du lancement
    [unidentified] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, non identifié
    [rejected] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, refusé et récolté
   *[reused] génération { $generation }, admission { $admission } : programme auxiliaire { $identity }, PID réutilisé par un autre compte
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] génération { $generation }, admission { $admission } : service { $identity }, terminé
    [escalated] génération { $generation }, admission { $admission } : service { $identity }, arrêté (escalated: true)
    [retired] génération { $generation }, admission { $admission } : service { $identity }, arrêté
    [unacknowledged] génération { $generation }, admission { $admission } : service { $identity }, jamais confirmé
    [spawn] génération { $generation }, admission { $admission } : service { $identity }, échec du lancement
    [unidentified] génération { $generation }, admission { $admission } : service { $identity }, non identifié
    [rejected] génération { $generation }, admission { $admission } : service { $identity }, refusé et récolté
   *[reused] génération { $generation }, admission { $admission } : service { $identity }, PID réutilisé par un autre compte
}

journal.cli.doctor.durability.clean = aucune récupération consignée à signaler

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
    [one] aucune récupération consignée à signaler ; il reste { $launches } lancement pour la dernière exécution (génération { $generation })
    [many] il reste { $launches } de lancements pour la dernière exécution (génération { $generation }) ; aucune récupération consignée à signaler
   *[other] il reste { $launches } lancements pour la dernière exécution (génération { $generation }) ; aucune récupération consignée à signaler
}

journal.cli.doctor.durability.closed = { $quantity ->
    [one] génération { $generation } clôturée par le démarrage de la génération { $successor } (unix { $time }) : { $total } admission, { $exited } déjà terminés, { $retired } arrêtés par le journal, { $never } jamais admis
    [many] génération { $generation } clôturée par le démarrage de la génération { $successor } (unix { $time }) : { $total } d’admissions, { $exited } déjà terminés, { $retired } arrêtés par le journal, { $never } jamais admis
   *[other] génération { $generation } clôturée par le démarrage de la génération { $successor } (unix { $time }) : { $total } admissions, { $exited } déjà terminés, { $retired } arrêtés par le journal, { $never } jamais admis
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
    [one] génération { $generation } clôturée par le démarrage de la génération { $successor } (unix { $time }) : { $total } admission, { $exited } déjà terminés, { $retired } arrêtés par le journal, { $never } jamais admis ; l’ordinateur avait redémarré depuis
    [many] génération { $generation } clôturée par le démarrage de la génération { $successor } (unix { $time }) : { $total } d’admissions, { $exited } déjà terminés, { $retired } arrêtés par le journal, { $never } jamais admis ; l’ordinateur avait redémarré depuis
   *[other] génération { $generation } clôturée par le démarrage de la génération { $successor } (unix { $time }) : { $total } admissions, { $exited } déjà terminés, { $retired } arrêtés par le journal, { $never } jamais admis ; l’ordinateur avait redémarré depuis
}

journal.cli.doctor.durability.heading.aside = enregistrements de suivi mis de côté ({ $count }) :

journal.cli.doctor.durability.heading.closed = exécutions clôturées par un démarrage ultérieur ({ $count }) :

journal.cli.doctor.durability.heading.refused = démarrages refusés ({ $count }) :

journal.cli.doctor.durability.heading.unreadable = examen impossible ({ $count }) :

journal.cli.doctor.durability.heading.unresolved = exécutions qui ne se sont pas arrêtées proprement ({ $count }) :

journal.cli.doctor.durability.more = ... et { $count } de plus

journal.cli.doctor.durability.outstanding = { $quantity ->
    [one] il reste { $launches } lancement pour la dernière exécution (génération { $generation })
    [many] il reste { $launches } de lancements pour la dernière exécution (génération { $generation })
   *[other] il reste { $launches } lancements pour la dernière exécution (génération { $generation })
}

journal.cli.doctor.durability.refusal.restart = génération { $generation } : la liste des processus qu’un arrêt a lancés est perdue. Le journal refuse de démarrer jusqu’au prochain redémarrage de l’ordinateur

journal.cli.doctor.durability.refusal.support = génération { $generation } : la liste des processus qu’un arrêt a lancés est perdue. Le journal refuse de démarrer. Cela ne s’efface pas tout seul et il faut l’aide de l’assistance

journal.cli.doctor.durability.unresolved = génération { $generation } : { $reason }

journal.cli.doctor.executable.directory = impossible de déterminer le répertoire de l’exécutable : { $path }

journal.cli.doctor.execution.error = échec de la vérification : { $kind }

journal.cli.doctor.execution.error.detail = échec de la vérification : { $kind } : { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
    [one] ce segment manque dans les listes d’activités ; vérifie les déclarations de facettes avec { $doctor_command } et les dernières exécutions de sense avec { $logs_command }
    [many] ces segments manquent dans les listes d’activités ; vérifie les déclarations de facettes avec { $doctor_command } et les dernières exécutions de sense avec { $logs_command }
   *[other] ces segments manquent dans les listes d’activités ; vérifie les déclarations de facettes avec { $doctor_command } et les dernières exécutions de sense avec { $logs_command }
}

journal.cli.doctor.facet.no.active = aucun segment actif parmi les jours les plus récents

journal.cli.doctor.facet.routed = { $active_quantity ->
    [one] { $routed } sur { $active } segment actif depuis { $since } dans une facette
    [many] { $routed } sur { $active } de segments actifs depuis { $since } dans une facette
   *[other] { $routed } sur { $active } segments actifs depuis { $since } dans une facette
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
    [one] { $unrouted } sur { $active } segment actif depuis { $since } { $unrouted_quantity ->
        [one] n’a été classé
        [many] n’ont été classés
       *[other] n’ont été classés
    } dans aucune facette
    [many] { $unrouted } sur { $active } de segments actifs depuis { $since } { $unrouted_quantity ->
        [one] n’a été classé
        [many] n’ont été classés
       *[other] n’ont été classés
    } dans aucune facette
   *[other] { $unrouted } sur { $active } segments actifs depuis { $since } { $unrouted_quantity ->
        [one] n’a été classé
        [many] n’ont été classés
       *[other] n’ont été classés
    } dans aucune facette
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }Exécute les diagnostics { $brand }.{ $line_break }{ $line_break }options :{ $line_break }{ $indent }{ $help_option }{ $help_gap }afficher l’aide et quitter{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }afficher chaque résultat{ $line_break }{ $indent }{ $json_option }{ $json_gap }émettre du JSON, pas du texte{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }un évènement JSON par ligne, pas du texte{ $line_break }{ $indent }{ $port_option }{ $port_gap }port à sonder (défaut : { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }batterie de préparation de la configuration{ $line_break }{ $line_break }Si "{ $command }" est indisponible, compile le doctor natif depuis cette copie de travail :{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = partition { $partition } retenue

journal.cli.doctor.holds.partition.stopped = la partition { $partition } s’exécutait à l’arrêt du journal ; au prochain démarrage, le journal la retient jusqu’à la fin de ses processus

journal.cli.doctor.holds.record.empty = le fichier de l’élément est vide

journal.cli.doctor.holds.record.filename = nom de fichier de partition invalide dans le répertoire de périmètre ; le journal le lit quand même comme élément de tâche

journal.cli.doctor.holds.record.invalid = impossible d’analyser l’élément : { $error }

journal.cli.doctor.holds.record.stray = entrée autre qu’un élément dans le répertoire de périmètre

journal.cli.doctor.holds.record.unreadable = impossible de lire l’élément : { $error }

journal.cli.doctor.holds.remove = retire { $path } : il ne contient rien

journal.cli.doctor.holds.scope.unknown = format de répertoire de périmètre non reconnu ; le journal retient quand même les tâches qui y sont consignées

journal.cli.doctor.holds.scope.unreadable = impossible de lister le contenu du répertoire de périmètre : { $error }

journal.cli.doctor.holds.stray = élément inattendu autre qu’un répertoire dans le chemin des tâches en cours

journal.cli.doctor.holds.unreadable = impossible de lister le répertoire des retenues en cours : { $error }

journal.cli.doctor.index.fix.checking = la recherche vérifie elle-même et reconstruit son index si les dégâts sont confirmés ; exécute { $command } pour en savoir plus

journal.cli.doctor.index.fix.deletions = la recherche continue de retenter ces suppressions ; exécute { $command } pour en savoir plus

journal.cli.doctor.index.fix.errors = exécute { $command } et vérifie les erreurs

journal.cli.doctor.index.fix.failed.files = la recherche retente ces mises à jour à sa vérification quotidienne ; exécute { $command } pour le détail

journal.cli.doctor.index.fix.failed.work = la recherche retente ce travail toutes les heures ; exécute { $command } pour en savoir plus

journal.cli.doctor.index.fix.full = exécute { $command }

journal.cli.doctor.index.fix.rebuild = la recherche reconstruit son index à partir de ton journal une fois les dégâts confirmés ; si le problème persiste, exécute { $command }

journal.cli.doctor.index.fix.reset = exécute { $command }

journal.cli.doctor.index.fix.upgrade = mets { $brand } à jour vers la dernière version

journal.cli.doctor.index.fix.warnings = exécute { $command } et vérifie les avertissements

journal.cli.doctor.journal.absent = aucun journal local

journal.cli.doctor.journal.caught.up.backlog.unavailable = résultat incomplet ; échec de la lecture du travail en attente : { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = résultat incomplet ; échec de la lecture d’une entrée de la chronologie : { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = résultat incomplet ; échec de la lecture de la chronologie : { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = résultat incomplet ; échec de la lecture des configurations quotidiennes : { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = impossible de déterminer la couverture des unités quotidiennes pour le { $day } : { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = résultat incomplet ; impossible de trouver les définitions du traitement quotidien : { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = résultat incomplet ; échec de la vérification des facettes actives pour le { $day } : { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = résultat incomplet ; échec de la lecture des facettes : { $error }

journal.cli.doctor.journal.caught.up.inspect = ouvre l’état pour voir le travail en attente et toute confirmation de dépense ; relance le traitement d’un jour passé, priorisé après aujourd’hui

journal.cli.doctor.journal.caught.up.inventory.fix = ouvre la page d’état pour voir le travail en attente et la prochaine étape

journal.cli.doctor.journal.caught.up.inventory.unavailable = examen du journal entier indisponible : { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = l’examen du journal entier n’a encore donné aucun résultat

journal.cli.doctor.journal.caught.up.outside.backlog = unité quotidienne hors du travail récent en attente le { $day }

journal.cli.doctor.journal.caught.up.repair = relance { $doctor_command } ; consulte les logs de ton journal si le problème persiste

journal.cli.doctor.journal.caught.up.unit.identity = impossible de lire le fichier d’unité quotidienne { $file_name } du { $day } : l’identité de l’élément ne correspond pas à son chemin

journal.cli.doctor.journal.caught.up.unit.invalid = résultat incomplet ; fichier d’unité quotidienne { $file_name } mal formé le { $day } : { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = résultat incomplet ; fichier d’unité quotidienne { $file_name } illisible le { $day } : { $source }

journal.cli.doctor.journal.caught.up.unit.version = impossible de lire le fichier d’unité quotidienne { $file_name } du { $day } : version { $version } de l’élément non prise en charge

journal.cli.doctor.journal.caught.up.units.entry.unavailable = résultat incomplet ; échec de la lecture d’une entrée d’unité quotidienne pour le { $day } : { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = résultat incomplet ; échec de la lecture du répertoire des unités quotidiennes pour le { $day } : { $error }

journal.cli.doctor.journal.dir.writable.move = déplace ou supprime { $path }, puis relance la commande

journal.cli.doctor.journal.dir.writable.not.directory = le chemin du journal existe, mais ne désigne pas un répertoire : { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = répertoire du journal absent ; écriture impossible dans le répertoire de niveau supérieur existant le plus proche : { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = répertoire du journal absent ; écriture possible dans le parent { $path }

journal.cli.doctor.journal.dir.writable.unwritable = écriture impossible dans le répertoire du journal : { $path }

journal.cli.doctor.journal.dir.writable.writable = écriture possible dans le répertoire du journal : { $path }

journal.cli.doctor.journal.sources.readable.healthy = le dernier examen n’a trouvé aucun jour illisible

journal.cli.doctor.journal.sources.readable.inspect.folders = vérifie les répertoires des jours indiqués plus haut. Le journal ne peut traiter que ceux dont le nom correspond à une date du calendrier

journal.cli.doctor.journal.sources.readable.repair.files = répare le fichier indiqué plus haut, puis exécute { $reprocess_command } pour chaque jour de la liste déjà terminé

journal.cli.doctor.journal.sources.readable.reprocess = exécute { $reprocess_command } pour chaque jour de la liste déjà terminé

journal.cli.doctor.journal.sources.readable.stats.invalid = vérification impossible : statistiques illisibles

journal.cli.doctor.journal.sources.readable.stats.missing = vérification impossible : aucune statistique à lire

journal.cli.doctor.journal.sources.readable.stats.predates = vérification impossible : les statistiques sont antérieures à cette version

journal.cli.doctor.launchd.stale.plist.absent = plist de launchd absent

journal.cli.doctor.launchd.stale.plist.arguments.missing = { $plist_argument } manque dans le plist

journal.cli.doctor.launchd.stale.plist.invalid = impossible d’analyser le plist : { $plist_error } : { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = exécute { $uninstall_command } pour supprimer ce fichier plist obsolète, puis ouvre l’app journal

journal.cli.doctor.launchd.stale.plist.repair.manual = inspecte { $path } et laisse-le en place si tu ne sais pas ce qui l’a créé ; { $uninstall_command } ne supprime que les fichiers plist XML ordinaires conformes au format attendu

journal.cli.doctor.launchd.stale.plist.target.exists = la cible du plist de launchd existe ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = le plist désigne un exécutable absent : { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } n’est pas un fichier

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } est absent

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $brand } ne figure pas dans { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } donne { $resolved } pour { $brand }, alors que { $expected } est attendu

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path } figure dans { $path_variable } à l’emplacement { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = avance { $bin_dir } dans { $path_variable } ou exécute { $setup_command } pour changer la cible du script d’encapsulation géré

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } est un lien symbolique vers { $brand } dans { $path_variable } à { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = place { $install_dir } avant { $other_dir } dans ton { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $brand } figure dans { $path_variable } à l’emplacement { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = réinstalle le journal pour restaurer { $executable }

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = ouvre une nouvelle fenêtre de terminal et réessaie ; si { $brand } reste introuvable, réinstalle le journal

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = exécute { $setup_command } pour installer le script d’encapsulation géré de { $brand }

journal.cli.doctor.orphan.pdf.found = { $quantity ->
    [one] { $count } PDF brut d’origine sans transcription lisible : { $paths }
    [many] { $count } de PDF bruts d’origine sans transcription lisible : { $paths }
   *[other] { $count } PDF bruts d’origine sans transcription lisible : { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = répertoire de la chronologie indisponible

journal.cli.doctor.orphan.segment.pdf.clear = tous les PDF bruts d’origine ont une transcription lisible

journal.cli.doctor.orphan.segment.pdf.repair = ajoute un fichier { $transcript_file } lisible à côté du PDF d’origine, puis relance { $doctor_command }

journal.cli.doctor.package.executable.parent = l’exécutable n’a pas de répertoire parent

journal.cli.doctor.package.layout = impossible de trouver les racines du talent livré depuis le répertoire de l’exécutable { $directory }{ $newline }ancêtre parcouru : { $ancestor }{ $newline }candidat site-packages : { $site }{ $newline }copie de travail candidate ({ $pyproject } + { $git_dir }) : { $checkout }{ $newline }ancres share { $bundle }, { $layout }, { $template } : { $install }{ $newline }candidat { $journal_payload } du bundle Apple : { $embedded }

journal.cli.doctor.package.missing = le répertoire { $path } manque dans la racine de l’installation { $root }

journal.cli.doctor.package.none = aucun

journal.cli.doctor.package.target = { $newline }le répertoire cible Cargo { $target } est hors de toute copie de travail : un binaire compilé là ne peut pas trouver la charge utile. Garde { $target_env } dans la copie de travail

journal.cli.doctor.package.unavailable = impossible de trouver les racines des talents livrés depuis le répertoire de l’exécutable { $directory }

journal.cli.doctor.parakeet.coreml.configured = échec de la vérification de parakeet : cache installé { $installed } ne correspond pas à { $configured } dans la configuration

journal.cli.doctor.parakeet.coreml.digest = échec de la vérification de parakeet : empreinte de la ressource { $file } incorrecte : { $expected } attendu, { $found } trouvé

journal.cli.doctor.parakeet.coreml.failed = échec de la vérification de parakeet : { $error }

journal.cli.doctor.parakeet.coreml.missing = échec de la vérification de parakeet : ressource manquante : { $file }

journal.cli.doctor.parakeet.coreml.missing.error = échec de la vérification de parakeet : ressource manquante : { $file } : { $error }

journal.cli.doctor.parakeet.coreml.sentinel = échec de la vérification de parakeet : fichier témoin indisponible dans { $path }

journal.cli.doctor.parakeet.coreml.size = échec de la vérification de parakeet : taille de la ressource { $file } incorrecte : { $expected } attendu, { $found } trouvé

journal.cli.doctor.parakeet.coreml.unreadable = échec de la vérification de parakeet : lecture de { $file } impossible : { $error }

journal.cli.doctor.parakeet.cpp.executable = échec de la vérification de { $parakeet_cpp } : { $name } n’est pas exécutable dans { $path }

journal.cli.doctor.parakeet.cpp.missing = échec de la vérification de { $parakeet_cpp } : { $name } manque dans { $path }

journal.cli.doctor.parakeet.cpp.model = échec de la vérification de { $parakeet_cpp } : modèle absent de { $path }

journal.cli.doctor.parakeet.cpp.pin = { $key } manque dans la version épinglée de { $parakeet_cpp }

journal.cli.doctor.parakeet.cpp.platform = { $parakeet_cpp } n’est pas pris en charge sur { $os }/{ $arch }

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = le moteur configuré diffère de { $backend_name } ; vérification sans objet

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = le binaire { $backend_name } ne démarre pas

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } n’est pas prêt : télécharge le modèle vocal avec { $provider_command }, ou réinstalle le journal s’il manque le programme auxiliaire intégré

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } prêt (programme auxiliaire et modèle conformes au paquet signé, programme auxiliaire joignable)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } prêt (programme auxiliaire intégré présent, modèle installé, programme auxiliaire joignable)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = installe l’environnement d’exécution système { $openmp } qui fournit { $runtime_file }, puis relance { $doctor_command }

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } ne démarre pas : environnement d’exécution { $openmp } indisponible ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } est pris en charge uniquement sous linux et windows

journal.cli.doctor.parakeet.helper.missing = programme auxiliaire { $parakeet } injoignable : ton journal tourne, mais pas le programme auxiliaire

journal.cli.doctor.parakeet.helper.offline = programme auxiliaire { $parakeet } injoignable : ton journal ne tourne pas

journal.cli.doctor.parakeet.helper.phase = programme auxiliaire { $parakeet } injoignable : ton journal indique l’état { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = programme auxiliaire { $parakeet } injoignable : ton journal indique l’état vérification

journal.cli.doctor.parakeet.helper.start = le programme auxiliaire { $parakeet } est injoignable ; démarre ton journal : { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] programme auxiliaire { $parakeet } injoignable : rien n’écoute
    [unknown] programme auxiliaire { $parakeet } injoignable : on ignore si quelque chose écoute
    [runtime] programme auxiliaire { $parakeet } injoignable : aucune réponse
    [timeout] programme auxiliaire { $parakeet } injoignable : délai dépassé
   *[transport] programme auxiliaire { $parakeet } injoignable : connexion perdue
}

journal.cli.doctor.parakeet.helper.unreachable = programme auxiliaire { $parakeet } injoignable : { $error }

journal.cli.doctor.parakeet.reinstall = réinstalle le journal

journal.cli.doctor.path.repair = corrige le propriétaire et les droits d’accès de { $path }

journal.cli.doctor.platform.unsupported = non pris en charge sur { $platform }

journal.cli.doctor.progress.check = { $seconds } s vérification de { $name } en cours

journal.cli.doctor.progress.hash = { $seconds } s vérification de { $member } en cours : { $hashed } sur { $total } { $megabytes }

journal.cli.doctor.search.log.finished = impossible de lire la dernière vérification de recherche terminée : { $error }

journal.cli.doctor.search.log.unavailable = état de l’index de recherche indisponible : { $error }

journal.cli.doctor.search.log.work = impossible de lire la liste des tâches de recherche : { $error }

journal.cli.doctor.sense.dispatch.capped.reason = au moins 99 erreurs de répartition Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif : { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = au moins 99 erreurs de répartition Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif indisponible

journal.cli.doctor.sense.dispatch.clear = aucune erreur de répartition Sense depuis la dernière synchronisation réussie des gestionnaires

journal.cli.doctor.sense.dispatch.count.invalid = état de Sense incomplet : aucun nombre entier non négatif valide pour les erreurs de répartition

journal.cli.doctor.sense.dispatch.count.out.of.range = état de Sense incomplet : le nombre d’erreurs de répartition dépasse la plage prise en charge

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
    [one] { $count } erreur de répartition de Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif : { $reason }
    [many] { $count } d’erreurs de répartition de Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif : { $reason }
   *[other] { $count } erreurs de répartition de Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif : { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
    [one] { $count } erreur de répartition de Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif indisponible
    [many] { $count } d’erreurs de répartition de Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif indisponible
   *[other] { $count } erreurs de répartition de Sense depuis la dernière synchronisation réussie des gestionnaires ; dernier motif indisponible
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] impossible de confirmer l’état de la répartition de Sense : rien n’est à l’écoute
    [unknown] impossible de confirmer l’état de la répartition de Sense : impossible de savoir si quelque chose est à l’écoute
    [runtime] impossible de confirmer l’état de la répartition de Sense : aucune réponse
    [timeout] impossible de confirmer l’état de la répartition de Sense : délai de réponse dépassé
   *[transport] impossible de confirmer l’état de la répartition de Sense : la connexion a été interrompue
}

journal.cli.doctor.service.absent = aucun service de journal local

journal.cli.doctor.service.conflict.warning = résous l’avertissement sur la configuration des superviseurs macOS avant de modifier le service du journal

journal.cli.doctor.service.crash.list = plantages en boucle : { $services }

journal.cli.doctor.service.identity.repair = exécute { $setup_command } pour réinstaller le service

journal.cli.doctor.service.identity.repair.force = exécute { $setup_command } depuis cette installation pour actualiser le service

journal.cli.doctor.service.identity.target.absent = unité de service mal formée : aucune cible exécutable dans { $path }

journal.cli.doctor.service.identity.target.current = la cible du service correspond à l’installation actuelle : { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = la cible du service ne correspond pas : { $raw } donne { $resolved }, alors que { $expected } est attendu

journal.cli.doctor.service.identity.windows.current = la cible du service correspond à l’installation actuelle : { $command }

journal.cli.doctor.service.identity.windows.mismatch = la cible du service ne correspond pas : { $mismatch }

journal.cli.doctor.service.registration.unreadable = impossible de lire l’enregistrement du service du journal : { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
    [one] { $name } ({ $attempts } tentative de redémarrage)
    [many] { $name } ({ $attempts } de tentatives de redémarrage)
   *[other] { $name } ({ $attempts } tentatives de redémarrage)
}

journal.cli.doctor.service.running.logs = exécute { $logs_command }

journal.cli.doctor.service.running.pid.invalid = le PID enfant de la sonde ne tient pas dans un ID de groupe de processus

journal.cli.doctor.service.running.registration.no.reader = aucun lecteur pour l’enregistrement du service

journal.cli.doctor.service.running.restart = exécute { $restart_command } ; si le problème persiste, exécute { $logs_command }

journal.cli.doctor.service.running.running = le service du journal est en cours d’exécution

journal.cli.doctor.service.running.start = exécute { $start_command }

journal.cli.doctor.service.running.stopped = service installé mais à l’arrêt

journal.cli.doctor.service.running.unit.failed = l’unité du service du journal est en échec

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] impossible d’obtenir l’état : rien n’est à l’écoute
    [unknown] impossible d’obtenir l’état : impossible de savoir si quelque chose est à l’écoute
    [runtime] impossible d’obtenir l’état : aucune réponse
    [timeout] impossible d’obtenir l’état : délai de réponse dépassé
   *[transport] impossible d’obtenir l’état : la connexion a été interrompue
}

journal.cli.doctor.skill.state.checkout.required = l’état des skills de routage est disponible seulement depuis une copie de travail source

journal.cli.doctor.skill.state.directories.missing = répertoires des skills de routage indisponibles

journal.cli.doctor.skill.state.install = exécute { $skills_command }

journal.cli.doctor.skill.state.link.foreign = { $skill } pointe ailleurs dans { $path }

journal.cli.doctor.skill.state.link.missing = { $skill } manque dans { $path }

journal.cli.doctor.skill.state.link.stale = lien de skill de routage périmé dans { $path }

journal.cli.doctor.skill.state.links.ready = les skills de routage { $brand }, journal sont installés et à jour

journal.cli.doctor.source.default = par défaut

journal.cli.doctor.sources.days.more = { $days }, et { $more } de plus

journal.cli.doctor.sources.fold.failed = { $quantity ->
    [one] traitement incomplet pour { $count } jour ({ $days })
    [many] traitement incomplet pour { $count } de jours ({ $days })
   *[other] traitement incomplet pour { $count } jours ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = exécute { $command } ; consulte les logs de ton journal si le problème persiste

journal.cli.doctor.sources.statistics.stale = vérification impossible : les statistiques datent de { $hours } heures

journal.cli.doctor.sources.unreadable = { $quantity ->
    [one] impossible d’examiner { $count } jour ({ $days })
    [many] impossible d’examiner { $count } de jours ({ $days })
   *[other] impossible d’examiner { $count } jours ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
    [one] impossible d’examiner { $count } jour ({ $days }) : { $day } : { $cause }
    [many] impossible d’examiner { $count } de jours ({ $days }) : { $day } : { $cause }
   *[other] impossible d’examiner { $count } jours ({ $days }) : { $day } : { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
    [one] impossible d’examiner { $count } jour ({ $days }) : ce jour-là : { $cause }
    [many] impossible d’examiner { $count } de jours ({ $days }) : ce jour-là : { $cause }
   *[other] impossible d’examiner { $count } jours ({ $days }) : ce jour-là : { $cause }
}

journal.cli.doctor.speakers.installation.app = L’installation de { $speakers_name } est incomplète ({ $detail }). Pour la réparer, réinstalle l’app journal.

journal.cli.doctor.speakers.installation.journal = L’installation de { $speakers_name } est incomplète ({ $detail }). Pour la réparer, réinstalle le journal.

journal.cli.doctor.speakers.ready = installation de { $command } prête

journal.cli.doctor.speakers.reinstall.app = réinstalle l’app journal

journal.cli.doctor.speakers.unavailable = installation de { $command } indisponible

journal.cli.doctor.status.error = ERROR

journal.cli.doctor.status.fail = FAIL

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = SKIP

journal.cli.doctor.status.warn = WARN

journal.cli.doctor.storage.inspection.log = confidentialité du stockage : { $error }

journal.cli.doctor.storage.privacy.choice = d’autres comptes sur cet ordinateur pourraient lire ton journal. impossible de rendre son dossier privé sur ce disque. tu peux le garder ici ou le déplacer vers un disque qui garde les dossiers privés. pour le garder ici, choisis cette option sur la page d’état de ton journal.

journal.cli.doctor.summary = { $total_quantity ->
    [one] diagnostic : { $total } vérification, { $failed } en échec, { $warnings } { $warning_quantity ->
        [one] avertissement
        [many] d’avertissements
       *[other] avertissements
    }, { $skipped } ignorées, { $errors } { $error_quantity ->
        [one] erreur
        [many] d’erreurs
       *[other] erreurs
    }
    [many] diagnostic : { $total } de vérifications, { $failed } en échec, { $warnings } { $warning_quantity ->
        [one] avertissement
        [many] d’avertissements
       *[other] avertissements
    }, { $skipped } ignorées, { $errors } { $error_quantity ->
        [one] erreur
        [many] d’erreurs
       *[other] erreurs
    }
   *[other] diagnostic : { $total } vérifications, { $failed } en échec, { $warnings } { $warning_quantity ->
        [one] avertissement
        [many] d’avertissements
       *[other] avertissements
    }, { $skipped } ignorées, { $errors } { $error_quantity ->
        [one] erreur
        [many] d’erreurs
       *[other] erreurs
    }
}

journal.cli.doctor.supervisor.conflict.clear = aucun conflit de superviseur macOS (vérification native limitée aux lanceurs externes ; aucun lanceur concurrent KeepAlive trouvé)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
    [one] retire le lanceur externe qui cible { $app_path } : { $commands } ; relance ensuite { $doctor_command }
    [many] retire les lanceurs externes qui ciblent { $app_path } : { $commands } ; relance ensuite { $doctor_command }
   *[other] retire les lanceurs externes qui ciblent { $app_path } : { $commands } ; relance ensuite { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
    [one] conflit de superviseur macOS : { $count } lanceur externe { $keep_alive } cible { $app_path }
    [many] conflit de superviseur macOS : { $count } de lanceurs externes { $keep_alive } ciblent { $app_path }
   *[other] conflit de superviseur macOS : { $count } lanceurs externes { $keep_alive } ciblent { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
    [one] résous d’abord le conflit de superviseur macOS : retire le lanceur externe qui cible { $app_path } : { $commands } ; relance ensuite { $doctor_command }
    [many] résous d’abord le conflit de superviseur macOS : retire les lanceurs externes qui ciblent { $app_path } : { $commands } ; relance ensuite { $doctor_command }
   *[other] résous d’abord le conflit de superviseur macOS : retire les lanceurs externes qui ciblent { $app_path } : { $commands } ; relance ensuite { $doctor_command }
}

journal.cli.doctor.supervisor.conflict.unsupported = non pris en charge sous windows

journal.cli.doctor.sync.directory.required = le descendant du répertoire à structure plate n’est pas un répertoire : { $path }

journal.cli.doctor.sync.entry.changed = l’élément a changé pendant l’observation : { $reason }

journal.cli.doctor.sync.entry.invalid = élément { $entry } invalide dans le répertoire à structure plate : { $reason }

journal.cli.doctor.sync.entry.replaced = modification ou disparition pendant l’examen

journal.cli.doctor.sync.entry.unsafe = Installation : à vérifier{ $newline }ton journal contient un élément qui ne peut pas être vérifié en toute sécurité.{ $newline }déplace l’élément indiqué dans les détails hors du dossier `{ $sync_folder }` de ton journal, puis réessaie.{ $newline }{ $newline }détails :{ $newline }chemin : { $path }{ $newline }type : { $entry_type }{ $newline }motif : { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = Installation : à vérifier{ $newline }ton journal contient un élément qui ne peut pas être vérifié sans risque.{ $newline }déplace l’élément indiqué dans les détails hors du dossier `{ $sync_folder }` de ton journal, puis réessaie.{ $newline }{ $newline }détails :{ $newline }chemin : { $path }{ $newline }type : { $entry_type }{ $newline }motif : { $reason }{ $newline }octets du nom : { $bytes }

journal.cli.doctor.sync.entry.vanished = un élément du répertoire à structure plate a disparu pendant l’énumération : { $path }

journal.cli.doctor.sync.file.required = l’élément du répertoire à structure plate n’est pas un fichier ordinaire : { $path }

journal.cli.doctor.sync.folder.full = Installation : à vérifier{ $newline }ton journal a trop d’éléments pour un contrôle sûr.{ $newline }examine les éléments du dossier `{ $sync_folder }` de ton journal. ne déplace que ceux dont tu sais qu’ils n’y ont pas leur place, pour en laisser au plus 256, puis réessaie.{ $newline }{ $newline }détails :{ $newline }dossier : { $folder }{ $newline }éléments trouvés : plus de 256{ $newline }maximum vérifié : 256

journal.cli.doctor.sync.folder.unsafe = Installation : à vérifier{ $newline }une partie de ton journal ne peut pas être vérifiée sans risque.{ $newline }vérifie le chemin indiqué dans les détails. il doit mener à un dossier ordinaire dans ton journal, que tu peux ouvrir avant de réessayer.{ $newline }{ $newline }détails :{ $newline }chemin : { $path }{ $newline }motif : { $reason }

journal.cli.doctor.sync.heartbeat = Installation : à vérifier{ $newline }un signal de présence récent d’une autre exécution est présent.{ $newline }attends un instant, puis réessaie.

journal.cli.doctor.sync.identity.changed = l’identité du répertoire à structure plate a changé : { $path }

journal.cli.doctor.sync.io = échec de { $operation } pour { $path } : { $reason }

journal.cli.doctor.sync.kind.blockdevice = périphérique bloc

journal.cli.doctor.sync.kind.characterdevice = périphérique de caractères

journal.cli.doctor.sync.kind.directory = répertoire

journal.cli.doctor.sync.kind.fifo = tube nommé

journal.cli.doctor.sync.kind.other = autre objet du système de fichiers

journal.cli.doctor.sync.kind.regularfile = fichier ordinaire

journal.cli.doctor.sync.kind.socket = socket Unix

journal.cli.doctor.sync.kind.symlink = lien symbolique

journal.cli.doctor.sync.local = cet ordinateur uniquement ({ $host })

journal.cli.doctor.sync.path.invalid = chemin { $path } invalide dans le répertoire à structure plate : { $reason }

journal.cli.doctor.sync.peer.legacy = cet ordinateur uniquement ({ $host }){ $newline }  dernière autre instance à avoir écrit : { $writer } (ancienne machine { $prefix }...)

journal.cli.doctor.sync.peer.unknown = cet ordinateur seul ({ $host }){ $newline }  dernière autre instance à avoir écrit : { $writer } (signal de présence non identifié)

journal.cli.doctor.sync.peer.writer = cet ordinateur seul ({ $host }){ $newline }  dernière autre instance à avoir écrit : { $writer } (instance { $prefix }... exécution { $run })

journal.cli.doctor.sync.reason.disappeared = l’élément a disparu pendant l’observation

journal.cli.doctor.sync.reason.nonregular = fichier non ordinaire ({ $kind })

journal.cli.doctor.sync.reason.oversized = le fichier ordinaire fait { $size } octets pour une limite de { $limit }

journal.cli.doctor.sync.reason.read = impossible de lire le fichier observé

journal.cli.doctor.sync.size = l’élément du répertoire à structure plate dépasse la limite de lecture : { $path } est { $kind }, { $size } octets dépassent { $limit }

journal.cli.doctor.sync.symlink = le descendant du répertoire à structure plate est un lien symbolique : { $path }

journal.cli.doctor.sync.unsupported = Installation : à vérifier{ $newline }le nouvel examen de la synchronisation est indisponible sur cette plateforme.

journal.cli.doctor.sync.unverifiable = Installation : à vérifier{ $newline }impossible de vérifier l’état du démarrage.{ $newline }attends un instant, puis réessaie.

journal.cli.doctor.sync.waiting = Installation : en attente{ $newline }un signal de présence récent d’une autre exécution a été trouvé.{ $newline }l’app { $brand } attend de savoir si cette activité se poursuit. elle vérifiera à nouveau sous peu.

journal.cli.doctor.task.pace.about.cap = une tâche dure plus longtemps que prévu. elle s’arrêtera automatiquement si elle dépasse sa limite. interviens uniquement si le problème persiste

journal.cli.doctor.task.pace.healthy = les tâches avancent dans les temps

journal.cli.doctor.task.pace.status.unavailable = état du superviseur indisponible

journal.cli.doctor.task.queue.holds.absent = aucun enregistrement de partition pour des tâches en cours ou suspendues

journal.cli.doctor.task.queue.holds.clear = tous les enregistrements de partition des tâches sont en ordre

journal.cli.doctor.tasks.duration = { $task } ({ $seconds } s sur une limite de { $limit } s)

journal.cli.doctor.tasks.long = durée prolongée : { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
    [one] { $count } enregistrement que le journal ne retentera pas de lui-même ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }) : { $identities }
    [many] { $count } d’enregistrements que le journal ne retentera pas de lui-même ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }) : { $identities }
   *[other] { $count } enregistrements que le journal ne retentera pas de lui-même ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }) : { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = 0 enregistrement que le journal ne retentera pas de lui-même (handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = échec de la lecture des jours de la chronologie : { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = impossible de lire le répertoire du segment { $path } : { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = impossible de lire l’entrée de segment dans { $path } : { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = le champ handler manque dans l’enregistrement de traitement de { $path }

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = identité de segment invalide dans { $path } : { $error }

journal.cli.doctor.unretryable.transcribe.input.open = impossible d’ouvrir { $path } : { $error }

journal.cli.doctor.unretryable.transcribe.input.read = impossible de lire { $path } : { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = la première ligne de { $path } n’est pas en utf-8 valide : { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = la première ligne de { $path } n’est pas du json valide : { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = la première ligne de { $path } dépasse la limite en octets

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = la première ligne de { $path } ne peut pas être établie ou dépasse la limite en octets

journal.cli.doctor.unretryable.transcribe.input.scan.failed = impossible de compter les enregistrements que le journal ne retentera pas de lui-même ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = échec de l’énumération des segments du { $day } : { $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command } : erreur : argument inattendu

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command } : erreur : { $json_flag } et { $jsonl_flag } sont incompatibles

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command } : erreur : { $port_flag } exige un entier

journal.cli.doctor.vad.contract = l’auxiliaire { $vad } s’est exécuté sans signaler le contrat d’usage à stdin fermé (sortie { $exit_code }) : { $stderr }

journal.cli.doctor.vad.executable = impossible de déterminer l’exécutable actuel pour le programme auxiliaire { $vad } : { $error }

journal.cli.doctor.vad.layout = la recherche de l’auxiliaire { $vad } sort de la charge utile signée de l’app qui tourne

journal.cli.doctor.vad.loader = le programme auxiliaire { $vad } n’a pas pu charger { $library }

journal.cli.doctor.vad.missing = le binaire du programme auxiliaire { $vad } manque : { $path }

journal.cli.doctor.vad.parent = l’exécutable actuel n’a pas de répertoire parent où chercher le programme auxiliaire { $vad }

journal.cli.doctor.vad.probe.log = échec du test du programme auxiliaire { $vad } : { $error }

journal.cli.doctor.vad.ready = le programme auxiliaire { $vad } peut être lancé (contrat d’usage, stdin fermé)

journal.cli.doctor.vad.repair.install = réinstalle le journal, puis relance { $doctor_command }

journal.cli.doctor.vad.repair.install.app = réinstalle l’app journal, puis relance { $doctor_command }

journal.cli.doctor.vad.repair.restart = redémarre le journal, puis relance { $doctor_command } ; si le délai est encore dépassé, réinstalle le journal

journal.cli.doctor.vad.repair.restart.app = redémarre l’app journal, puis relance { $doctor_command } ; si le délai est encore dépassé, réinstalle l’app journal

journal.cli.doctor.vad.spawn = impossible d’exécuter le programme auxiliaire { $vad } : { $cause }

journal.cli.doctor.vad.timeout = le programme auxiliaire { $vad } ne s’est pas terminé sous { $timeout }

journal.cli.doctor.vad.unresolved = impossible de déterminer le chemin du programme auxiliaire { $vad } : { $cause }

journal.cli.doctor.windows.onnx.helper = le programme auxiliaire { $onnx } n’est pas le membre déclaré de la charge utile signée de l’app

journal.cli.doctor.windows.onnx.member = la charge utile signée de l’app { $onnx } refuse { $member } : { $error }

journal.cli.doctor.windows.onnx.platform = la vérification du paquet { $windows } { $onnx } exige un environnement d’exécution { $windows }

journal.cli.doctor.windows.onnx.verification = impossible de vérifier la charge utile signée de l’app { $onnx } : { $error }

journal.cli.doctor.windows.parakeet.executable = impossible de déterminer l’exécutable du journal en cours d’exécution : { $error }

journal.cli.doctor.windows.parakeet.layout = l’exécutable du journal en cours d’exécution n’est pas dans le répertoire bin du paquet : { $path }

journal.cli.doctor.windows.parakeet.member = la charge utile signée de l’app { $parakeet_name } refuse { $member } : { $error }

journal.cli.doctor.windows.parakeet.parent = l’exécutable du journal en cours d’exécution n’a pas de répertoire parent : { $path }

journal.cli.doctor.windows.parakeet.platform = la vérification du paquet Windows { $parakeet_name } exige un environnement d’exécution Windows

journal.cli.doctor.windows.parakeet.root = le répertoire bin n’a pas de racine de paquet : { $path }

journal.cli.doctor.windows.parakeet.verification = impossible de vérifier la charge utile signée de l’app { $parakeet_name } : { $error }

journal.cli.host.arguments.invalid = { $command } : erreur : arguments invalides

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }Compléter les identifiants { $term } manquants dans toutes les déclarations de facettes.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }Écrire sur disque les identifiants ajoutés aux facettes (simulation par défaut){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids } : erreur : { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
    [one] Examen de { $scanned } facette ; { $backfilled_quantity ->
        [one] identifiant ajouté à { $backfilled } facette.
        [many] identifiants ajoutés à { $backfilled } de facettes.
       *[other] identifiants ajoutés à { $backfilled } facettes.
    }
    [many] Examen de { $scanned } de facettes ; { $backfilled_quantity ->
        [one] identifiant ajouté à { $backfilled } facette.
        [many] identifiants ajoutés à { $backfilled } de facettes.
       *[other] identifiants ajoutés à { $backfilled } facettes.
    }
   *[other] Examen de { $scanned } facettes ; { $backfilled_quantity ->
        [one] identifiant ajouté à { $backfilled } facette.
        [many] identifiants ajoutés à { $backfilled } de facettes.
       *[other] identifiants ajoutés à { $backfilled } facettes.
    }
}

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
    [one] Simulation : examen de { $scanned } facette ; { $backfilled_quantity ->
        [one] { $backfilled } facette a besoin d’un identifiant (ajoute { $literal_commit } pour appliquer).
        [many] { $backfilled } de facettes ont besoin d’identifiants (ajoute { $literal_commit } pour appliquer).
       *[other] { $backfilled } facettes ont besoin d’identifiants (ajoute { $literal_commit } pour appliquer).
    }
    [many] Simulation : examen de { $scanned } de facettes ; { $backfilled_quantity ->
        [one] { $backfilled } facette a besoin d’un identifiant (ajoute { $literal_commit } pour appliquer).
        [many] { $backfilled } de facettes ont besoin d’identifiants (ajoute { $literal_commit } pour appliquer).
       *[other] { $backfilled } facettes ont besoin d’identifiants (ajoute { $literal_commit } pour appliquer).
    }
   *[other] Simulation : examen de { $scanned } facettes ; { $backfilled_quantity ->
        [one] { $backfilled } facette a besoin d’un identifiant (ajoute { $literal_commit } pour appliquer).
        [many] { $backfilled } de facettes ont besoin d’identifiants (ajoute { $literal_commit } pour appliquer).
       *[other] { $backfilled } facettes ont besoin d’identifiants (ajoute { $literal_commit } pour appliquer).
    }
}

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }État de préparation des modèles locaux inclus avec le journal.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }produire l’état de préparation en { $term } pour les agents{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: admission de l’identité refusée : { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: propriétaire de l’identité refusé : { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: racine de l’identité refusée : { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: chemin du journal refusé : { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = impossible de lire ton fichier de paramètres dans { $path }. tes paramètres n’ont pas changé. répare le fichier ou restaure { $literal_1 } depuis une sauvegarde, puis réessaie.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: refus : impossible de déplacer le journal entre deux systèmes de fichiers (identifiants { $source_device } et { $target_device }) ; arrête ton journal avec "{ $literal_1 }", copie son dossier vers le nouveau chemin, utilise { $literal_3 }, puis redémarre-le avec "{ $literal_2 }"

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: refus : { $literal_3 } exige une cible inactive ; état actuel : { $current_state }, état de la cible : { $target_state } ; options valides : { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: le journal est déjà configuré sur { $path }

journal.cli.host.config.execute.before.mutation = solstone journal config: refus avant modification : { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: avertissement : { $literal_1 } contourne la confirmation et la vérification de l’activité de la cible

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: refus : la cible du déplacement existe déjà : { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }afficher le chemin configuré du journal et sa source{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }changer le chemin du journal utilisé par cette installation{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: refus : le chemin du journal contient un caractère interprété par le shell : { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: refus : { $path } est le chemin de repli dans l’arborescence du code source, mais il ne s’agit pas d’une copie de travail du code source

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = impossible de redémarrer le service dans le dossier d’origine du journal

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: refus : la source du déplacement n’existe pas : { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: refus : le répertoire parent de la cible n’existe pas : { $directory }

journal.cli.host.config.overlap = solstone journal config: refus : { $target } chevauche le dossier du journal en cours { $current }

journal.cli.host.config.plan.action.action = action :  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = le journal actuel reste intact. pour l’adopter à nouveau plus tard : { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = actuel : { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = simulation : oui ; aucune modification

journal.cli.host.config.plan.filesystem.different.devices = système de fichiers : périphériques différents

journal.cli.host.config.plan.filesystem.same.device = système de fichiers : même périphérique

journal.cli.host.config.plan.move = déplacer

journal.cli.host.config.plan.plan.summary = { $literal_1 } - résumé des opérations prévues

journal.cli.host.config.plan.proceed = continuer

journal.cli.host.config.plan.re.run.with.yes.proceed = relance avec { $literal_1 } pour continuer

journal.cli.host.config.plan.switch = changer

journal.cli.host.config.plan.target.path.state = cible :  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = l’emplacement enregistré du journal est inconnu ou illisible ; les paramètres n’ont pas changé

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = impossible de lire tes paramètres ; ils n’ont pas changé : { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = le déplacement du dossier du journal exige une installation { $literal_1 } gérée

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: refus : impossible de lire { $path } : { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = l’emplacement du journal a changé pendant l’attente de cette commande ; réessaie de changer le dossier

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: refus : état actuel : { $current_state }, état de la cible : { $target_state } ; options valides : { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = le chemin du journal n’est pas en { $literal_1 }

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: impossible d’arrêter le service avant le déplacement ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: impossible d’arrêter le service avant le déplacement

journal.cli.host.config.run.move.move.failed.e = solstone journal config: échec du déplacement : { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = journal déplacé ; script d’encapsulation actualisé ; service redémarré.

journal.cli.host.config.run.move.remains.at.target.could.not = le journal reste dans { $target } ; impossible de terminer l’enregistrement du nouvel emplacement : { $e } ; réessaie : { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = le journal reste dans { $target } ; réessaie : { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = service installé mais à l’arrêt ; journal déplacé ; script d’encapsulation actualisé.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = service non installé ; journal déplacé ; script d’encapsulation actualisé.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = le script d’encapsulation pointe maintenant vers { $target }, mais le démarrage du service a échoué ; redémarre-le manuellement

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: refus : impossible de créer { $path } : { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: refus : impossible d’examiner les scripts d’encapsulation gérés : { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: refus : impossible de verrouiller les scripts d’encapsulation gérés : { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = impossible de terminer l’enregistrement du nouvel emplacement du journal : { $message } ; réessaie : { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = impossible de terminer l’enregistrement du nouvel emplacement du journal : { $e } ; réessaie : { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = impossible d’arrêter le service avant de changer le dossier du journal

journal.cli.host.config.run.switch.now.at.target.could.not = ton journal est maintenant dans { $target } ; impossible d’actualiser son service : { $error } ; réessaie : { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = service installé mais à l’arrêt ; script d’encapsulation actualisé.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = service non installé ; script d’encapsulation actualisé.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: le script d’encapsulation pointe maintenant vers { $target }, mais le redémarrage du service du journal a échoué ({ $error }) ; redémarre-le manuellement

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: le script d’encapsulation pointe maintenant vers { $target }, mais "{ $literal_1 }" s’est terminé avec le code { $code } ; examine le problème et redémarre le service manuellement

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = script d’encapsulation actualisé ; service redémarré.

journal.cli.host.config.run.unsupported.folder.service.action = action non prise en charge pour le service lié au dossier du journal

journal.cli.host.config.service.summary.service.installed.and.running.will = service : installé et en cours d’exécution ; arrêt, déplacement, réécriture du script d’encapsulation et redémarrage prévus

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = service : installé et en cours d’exécution ; réécriture du script d’encapsulation et redémarrage prévus

journal.cli.host.config.service.summary.service.installed.but.not.running = service : installé mais à l’arrêt ; déplacement et réécriture du script d’encapsulation prévus

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = service : installé mais à l’arrêt ; réécriture du script d’encapsulation prévue

journal.cli.host.config.service.summary.service.not.installed.will.move = service : non installé ; déplacement et réécriture du script d’encapsulation prévus

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = service : non installé ; réécriture du script d’encapsulation prévue

journal.cli.host.config.show.next.next = suite : { $next }

journal.cli.host.config.show.source.built.in.default = valeur intégrée par défaut ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = valeur de repli dans l’arborescence du code source

journal.cli.host.config.show.source.user.toml = configuration de l’utilisateur ({ $literal_1 })

journal.cli.host.config.state.active = actif

journal.cli.host.config.state.not.active = inactif

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = mets { $path } de côté, puis exécute "{ $literal_1 }"

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: refus : { $wrapper } n’est pas un script d’encapsulation géré (exécute "{ $literal_1 }" pour installer le script d’abord)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = contract: les octets du schéma du navigateur diffèrent de { $literal_1 }

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = contract: impossible de lire le schéma du navigateur { $path } : { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = contract: schéma { $literal_1 } invalide { $path } : { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = contract: sources de schéma requises manquantes : { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = contract: { $path } : identifiant de format de contrat du journal en double "{ $format_id }"

journal.cli.host.contract.build.bundle.path.format.id.must.be = contract: { $path } : { $literal_1 } doit être une chaîne

journal.cli.host.contract.build.bundle.schema.must.be.json.object = contract: le schéma doit être un objet { $literal_1 } : { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }Construire le paquet de contrats du journal.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }Vérifier si le paquet est à jour sans rien écrire.{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }Racine de la copie de travail des contrats ou du paquet installé.{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }Vérifier le paquet et les fichiers du journal par rapport à leurs schémas.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }Racine de journal supplémentaire à valider (option répétable).{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }Racine de la copie de travail des contrats ou du paquet installé.{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = le paquet de contrats de solstone journal est mal formé

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format } : format supprimé

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format } : champ clé "{ $field }" supprimé

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format } : chemin du producteur "{ $path }" supprimé

journal.cli.host.contract.discover.schema.sources.path.missing.meta = contract: { $path } : { $contract_meta } manque

journal.cli.host.contract.fixture.journal.fixture.missing.path = contract: journal de test absent : { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = schéma { $literal_1 } invalide : { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = contract: arborescence du paquet solstone introuvable : { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }Construire et valider l’ensemble de contrats du journal.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }Construire l’ensemble de contrats.{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }Vérifier l’ensemble et les fichiers du journal.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = contract: { $literal_1 } invalide dans { $path } : { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = contract: { $path } : { $literal_1 } doit être une liste

journal.cli.host.contract.metadata.path.key.fields.must.be = contract: { $path } : { $literal_1 } doit être une liste

journal.cli.host.contract.metadata.path.missing.metadata.key = contract: { $path } : métadonnée de contrat manquante : { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = contract: impossible d’examiner l’exécutable actuel : { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = contract: impossible de trouver le paquet solstone installé ou la copie de travail du code source à partir de { $path }

journal.cli.host.contract.run.build.cannot.create.bundle.directory = contract: impossible de créer le répertoire de l’ensemble : { $error }

journal.cli.host.contract.run.build.cannot.write.path = contract: impossible d’écrire dans { $path } : { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } n’est plus à jour ; exécute "{ $literal_1 }"

journal.cli.host.contract.run.build.wrote.path = écriture de { $path } terminée

journal.cli.host.contract.run.check.bundle.artifact.missing.path = contract: artefact de l’ensemble manquant : { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = contract: aucun fichier couvert par le contrat trouvé sous { $path }

journal.cli.host.contract.run.check.tree.not.found.path.expected = contract: arborescence du journal introuvable : { $path } ({ $expected } attendu)

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = type de fichier de contrat non pris en charge : { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } exige une ligne d’en-tête

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = { $literal_1 } invalide : { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = la ligne doit être un objet { $literal_1 }

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = définition de schéma manquante

journal.cli.host.contract.validate.json.invalid.json = { $literal_1 } invalide : { $error }

journal.cli.host.contract.validated = { $quantity ->
    [one] validation de { $display_count } fichier couvert par le contrat sous { $root }
    [many] validation de { $display_count } de fichiers couverts par le contrat sous { $root }
   *[other] validation de { $display_count } fichiers couverts par le contrat sous { $root }
}

journal.cli.host.contract.walk.four.levels.cannot.read.entry = contract: impossible de lire une entrée du journal : { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = contract: impossible de lire { $path } : { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = contract: impossible de lire une entrée de schéma : { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }Interface web { $term }{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Port d’écoute{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 }, gestionnaire de talent{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = échec du service cortex : { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }Arrêter le service du journal.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }Enregistrer les candidats récurrents à l’examen des facettes.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
    [one] Enregistrement ou mise à jour de { $display_count } candidat de facette.
    [many] Enregistrement ou mise à jour de { $display_count } de candidats de facette.
   *[other] Enregistrement ou mise à jour de { $display_count } candidats de facette.
}

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: erreur : { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: erreur : la racine du journal { $path } n’est pas un répertoire

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }Parcourir les images de l’écran observées et, si demandé, les enregistrer.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }Éléments du chemin : { $path_tokens }{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }Enregistrer l’image sélectionnée ici ({ $extension }, { $extension_12 }, { $extension_13 } ou{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }Remplacer un chemin de sortie existant.{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }Produire du { $term } au lieu d’un tableau ou de texte brut.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
    [one] Callosum : { $clients } client
    [many] Callosum : { $clients } de clients
   *[other] Callosum : { $clients } clients
}

journal.cli.host.health.ced.ready = le moteur et le modèle d’étiquetage des sons ced.cpp sont prêts

journal.cli.host.health.ced.unsupported = installation de ced : plateforme { $os }/{ $arch } non prise en charge ; ressources d’étiquetage des sons ced ignorées

journal.cli.host.health.crash.attempts = { $quantity ->
    [one] { $space_2 }{ $name } { $attempts } tentative de redémarrage
    [many] { $space_2 }{ $name } { $attempts } de tentatives de redémarrage
   *[other] { $space_2 }{ $name } { $attempts } tentatives de redémarrage
}

journal.cli.host.health.crash.reason = { $quantity ->
    [one] { $space_2 }{ $name } { $attempts } tentative de redémarrage{ $space_2 }{ $reason }
    [many] { $space_2 }{ $name } { $attempts } de tentatives de redémarrage{ $space_2 }{ $reason }
   *[other] { $space_2 }{ $name } { $attempts } tentatives de redémarrage{ $space_2 }{ $reason }
}

journal.cli.host.health.crashed = { $line_break }Arrêts inattendus :{ $line_break }

journal.cli.host.health.heartbeat.ok = Signal de présence : ok{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }Signal de présence : PÉRIMÉ ({ $stale })

journal.cli.host.health.held = { $space_2 }retenu { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }Afficher l’état des services gérés par le superviseur.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }activer la sortie de débogage{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }Consulter les logs de fonctionnement des services.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }nombre de lignes à afficher (par défaut : 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }suivre les logs en direct{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }afficher les lignes à partir de { $argument }{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }afficher les lignes d’un service{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }afficher les lignes correspondant à { $argument_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }activer la sortie de débogage{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = Traitement des médias : aucun état reçu

journal.cli.host.health.media.depth.stale = Traitement des médias : { $depth } en attente (état périmé, { $seconds } s depuis le dernier signal)

journal.cli.host.health.media.idle = Traitement des médias : inactif

journal.cli.host.health.media.pending = Traitement des médias : { $depth } en attente

journal.cli.host.health.media.stale = Traitement des médias : état périmé ({ $seconds } s depuis le dernier signal)

journal.cli.host.health.not.running = Connexion impossible : ton journal est à l’arrêt{ $line_break }

journal.cli.host.health.queue = { $space_2 }en file d’attente { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }queue-hold { $reason } { $details }

journal.cli.host.health.rfdetr.assets = La détection d’objets fonctionne en mode dégradé, car les ressources RF-DETR sont indisponibles. Les descriptions de l’écran continuent. Utilise "{ $command }" pour vérifier ou réparer les ressources RF-DETR.

journal.cli.host.health.rfdetr.package = la détection d’objets est indisponible. répare ou réinstalle ton journal.

journal.cli.host.health.rfdetr.ready = le moteur et le modèle de détection d’objets rf-detr.cpp sont prêts

journal.cli.host.health.rfdetr.unsupported = installation de rf-detr : plateforme { $os }/{ $arch } non prise en charge ; ressources de détection d’objets rf-detr ignorées

journal.cli.host.health.runtime = Connexion impossible : environnement d’exécution de l’état du système indisponible : { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $days } j

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $days } j { $hours } h

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $days } j { $hours } h { $minutes } min

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $days } j { $minutes } min

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $hours } h

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $hours } h { $minutes } min

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $minutes } min

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }en service depuis { $seconds } s

journal.cli.host.health.services = Services :{ $line_break }

journal.cli.host.health.socket.encoding = Connexion impossible : le chemin du socket callosum n’est pas en UTF-8 valide{ $line_break }

journal.cli.host.health.socket.inspect = Connexion impossible : le socket callosum ne peut pas être examiné : { $reason }{ $line_break }

journal.cli.host.health.socket.missing = Connexion impossible : socket callosum introuvable dans { $path }{ $line_break }

journal.cli.host.health.socket.type = le chemin ne désigne pas un socket Unix

journal.cli.host.health.status.error = Connexion impossible : erreur d’état du superviseur : { $service } : { $reason }{ $line_break }

journal.cli.host.health.status.invalid = Connexion impossible : le superviseur a envoyé des données d’état invalides dans { $path }

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } s

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } s{ $space_2 }LENT (limite { $limit } s)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } s{ $space_2 }BLOQUÉ (limite { $limit } s)

journal.cli.host.health.tasks = Tâches :{ $line_break }

journal.cli.host.health.tasks.empty = Tâches : aucune{ $line_break }

journal.cli.host.health.timeout = délai de réponse du superviseur dépassé (10 s){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
    [one] délai de réponse du superviseur dépassé (10 s ; { $count } trame mal formée écartée){ $line_break }
    [many] délai de réponse du superviseur dépassé (10 s ; { $count } de trames mal formées écartées){ $line_break }
   *[other] délai de réponse du superviseur dépassé (10 s ; { $count } trames mal formées écartées){ $line_break }
}

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command } : { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }Exécuter la passe de réparation déterministe de l’état du système{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }Tout vérifier, même si la dernière vérification est récente{ $line_break }

journal.cli.host.heartbeat.oplog = impossible de créer le log de fonctionnement du signal de présence : { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = admission au service hébergé { $service } refusée : { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = impossible d’afficher l’indication du jour de l’importation : { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = impossible d’afficher la taille de l’importation : { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = ressources parakeet : téléchargement du modèle { $model } { $literal_4 } ({ $literal_3 }) depuis { $literal_2 }. consulte { $literal_1 }.

journal.cli.host.install.models.help = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }installer et vérifier les modèles { $argument } fournis avec { $term } ({ $argument_8 } local et{ $line_break }ressources { $term_9 }{ $path } incluses). par défaut, la commande vérifie les artefacts{ $line_break }{ $argument_8 } locaux et télécharge ceux qui manquent. { $flag } les télécharge à nouveau.{ $line_break }{ $flag_12 } vérifie uniquement et renvoie un code non nul en cas de problème.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }vérifier les ressources incluses et les artefacts { $argument_8 } locaux sans{ $line_break }{ $spaces_24 }les télécharger.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }ignorer l’état de préparation et télécharger à nouveau{ $path_20 } les{ $line_break }{ $spaces_24 }artefacts { $argument_8 } locaux.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }installer ou vérifier uniquement les modèles inclus requis pour que{ $line_break }{ $spaces_24 }le journal soit prêt ; ne pas télécharger les fournisseurs facultatifs.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }variante du journal à installer ou vérifier. { $literal } suit{ $line_break }{ $spaces_24 }{ $argument_26 } sur { $literal_27 }{ $path_28 }, puis { $literal }détecte.{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = installation de { $literal_1 } : plateforme { $os }/{ $arch } non prise en charge ; ressources de détection d’objets { $literal_1 } ignorées

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = modèle parakeet { $model_name } : { $percent } % ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = modèle parakeet { $model_name } : vérification du téléchargement en cours

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = configuration initiale de parakeet : démarrage du téléchargement

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = configuration initiale de parakeet : téléchargement des fichiers requis { $percent } % ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = préparation du modèle vocal parakeet : { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = échec de la vérification de { $literal_1 } : modèle absent de { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = échec de la vérification de { $literal_1 } : { $name } absent de { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = échec de la vérification de { $literal_1 } : { $name } n’est pas exécutable à { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = chemin du modèle parakeet manquant

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = chemin de parakeet manquant

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = installation de parakeet : plateforme { $os }/{ $arch } non prise en charge ; plateformes prises en charge : { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet : la reconnaissance vocale est incluse dans l’app journal sous windows, il n’y a donc rien à télécharger

journal.cli.host.install.models.ready.line.model.ready.path = modèle prêt : { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = { $literal_1 }={ $literal_2 } invalide ; utilise { $literal_3 } sur { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = { $literal_1 }='{ $value }' invalide ; utilise { $literal_3 } ou { $literal_2 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = variante { $literal_1 } non prise en charge sur { $os }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = variante { $literal_1 } non prise en charge sur { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = variante { $literal_1 } non prise en charge sur { $os }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = variante { $literal_1 } non prise en charge sur { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = variante { $literal_1 } non prise en charge sur { $os }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = variante { $literal_1 } non prise en charge sur { $os }/{ $arch }

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = ressources rf-detr : vérification du moteur { $literal_2 } { $version } fourni ({ $literal_3 }) et des poids { $literal_4 } nano { $literal_5 } ({ $literal_3 }). consulte { $literal_1 }.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = détection d’objets indisponible. répare ou réinstalle ton journal. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = l’installation de la reconnaissance vocale est déjà en cours ; attends qu’elle se termine

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = échec de la vérification des ressources fournies : { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = suivi de l’installation de parakeet : { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = une installation de parakeet est déjà en cours pour une autre cible

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = échec de l’installation de parakeet

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = délai d’attente dépassé pendant le suivi de l’installation de parakeet

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = échec de l’installation de { $provider }

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = ressources du modèle local : téléchargement de l’environnement d’exécution { $literal_4 } ({ $literal_7 } ; la version { $literal_6 } contient aussi des composants d’exécution sous licence { $literal_5 }) et du modèle ({ $literal_3 }) depuis { $literal_2 }. consulte { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = la réflexion locale télécharge le modèle et le projecteur visuel ({ $literal_3 }) depuis { $literal_2 } si nécessaire. l’environnement d’exécution est fourni avec le journal. consulte { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = la réflexion locale télécharge le modèle ({ $literal_3 }) depuis { $literal_2 }. l’environnement d’exécution { $literal_4 } est fourni avec le journal. consulte { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } et son modèle vocal sont fournis avec le journal sous windows. il n’y a donc rien à installer. consulte { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } ne fonctionne pas sur un mac. un mac transcrit plutôt avec son modèle { $literal_2 }.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } est fourni avec le journal. avant qu’il puisse fonctionner, ton journal télécharge le modèle vocal ({ $literal_4 }) depuis { $literal_2 } dans le cache des fournisseurs de ce journal. consulte { $literal_1 }.

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }Installer l’environnement d’exécution d’un fournisseur ou retenter son installation.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }Fournisseur à installer : "{ $literal }" ou "{ $literal_7 }".{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = la transmission de l’empreinte locale a omis target_fingerprint_sha256

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = une installation de { $provider } est déjà en cours pour une autre cible

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = délai d’attente dépassé pendant le suivi de l’installation de { $provider }

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = suivi de l’installation de { $provider } : { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet est déjà installé

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = fournisseur { $provider } non pris en charge ; fournisseurs pris en charge : { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = local est déjà installé

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = impossible de lire l’état enregistré de l’installation de { $provider } : { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = impossible de déterminer l’exécutable actuel : { $error }

journal.cli.host.installation.executable.parent = l’exécutable actuel n’a pas de répertoire parent

journal.cli.host.installation.recovery = impossible de vérifier cette installation.{ $line_break }exécute "{ $setup }" pour la vérifier. si la configuration aboutit, réessaie.{ $line_break }détails : { $detail }

journal.cli.host.installation.root = impossible de déterminer la racine de l’identité d’installation à partir de { $directory }

journal.cli.host.logs.count = nombre invalide : { $detail }

journal.cli.host.logs.follow.descriptor = échec du catalogage de { $path } : le descripteur du log de fonctionnement a changé pendant le suivi

journal.cli.host.logs.follow.empty = Aucun fichier de log trouvé.

journal.cli.host.logs.follow.failed = échec de { $operation } pour { $path }

journal.cli.host.logs.follow.root = échec du catalogage de { $path } : racine du journal indisponible

journal.cli.host.logs.follow.source = échec de { $operation } pour { $path } : { $source }

journal.cli.host.logs.grep.compile = impossible de compiler l’expression régulière

journal.cli.host.logs.grep.invalid = expression régulière invalide à la position d’octet { $offset }

journal.cli.host.logs.grep.unsupported = fonctionnalité d’expression régulière "{ $family }" non prise en charge à la position d’octet { $offset }

journal.cli.host.logs.health.error = logs de l’état du système : { $detail }

journal.cli.host.logs.health.usage = { $command } : erreur : { $detail }

journal.cli.host.logs.service.empty = === logs du service === (aucun fichier de log de fonctionnement)

journal.cli.host.logs.service.error = logs du service : { $detail }

journal.cli.host.logs.service.heading = === logs du service ===

journal.cli.host.logs.service.operation = échec de { $operation } : { $source }

journal.cli.host.logs.service.unsupported = Erreur : plateforme "{ $platform }" non prise en charge

journal.cli.host.logs.since.invalid = Temps invalide : "{ $input }". Utilise par exemple { $examples }

journal.cli.host.logs.since.overflow = entier Python trop grand pour être converti en entier C

journal.cli.host.main.windows.service.admission.failed = échec de l’admission du service windows : { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:{ $literal_json } invalide à la ligne { $line } de { $path } : { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity } : { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } n’est pas compilé dans cette version

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity } : résultat inconnu { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity } : outil inconnu { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }octets :{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }création : { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }Afficher les demandes des connexions et l’issue de chaque requête.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }seulement une connexion par jeton porteur, désignée par son libellé{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }seulement une connexion { $term }, désignée par son identifiant client{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }avec { $flag }, quelle autorisation, quand un identifiant client en a plusieurs{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }seulement les requêtes à cet outil{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }seulement les requêtes avec cette issue{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }à partir de ce jour{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }jusqu’à ce jour inclus{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }au plus N requêtes, de 1 à 1000 (par défaut : 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }produire du { $term_25 }{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
    [one] Aucune correspondance dans { $examined } enregistrement examiné ; il peut y en avoir d’autres plus anciens.
    [many] Aucune correspondance dans { $examined } d’enregistrements examinés ; il peut y en avoir d’autres plus anciens.
   *[other] Aucune correspondance dans { $examined } enregistrements examinés ; il peut y en avoir d’autres plus anciens.
}

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = Aucune activité { $literal_mcp } consignée ne correspond.

journal.cli.host.mcp.activity.origin = { $space_4 }origine :{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = Augmente { $literal_limit } ou resserre { $literal_day_from }/{ $literal_day_to } pour en voir plus.

journal.cli.host.mcp.activity.reason = { $space_4 }motif :{ $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }enregistrement :{ $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }requête : { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }requête : (les arguments dépassaient la limite de l’enregistrement et n’ont pas été stockés)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }requête : (schéma 1 : non consignée)

journal.cli.host.mcp.activity.result = { $count_quantity ->
    [one] { $space_4 }résultat :{ $space_2 }{ $count } résultat, empreinte { $digest }
    [many] { $space_4 }résultat :{ $space_2 }{ $count } de résultats, empreinte { $digest }
   *[other] { $space_4 }résultat :{ $space_2 }{ $count } résultats, empreinte { $digest }
}

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
    [one] { $space_4 }résultat :{ $space_2 }{ $count } résultat, empreinte { $digest }, cibles { $targets }
    [many] { $space_4 }résultat :{ $space_2 }{ $count } de résultats, empreinte { $digest }, cibles { $targets }
   *[other] { $space_4 }résultat :{ $space_2 }{ $count } résultats, empreinte { $digest }, cibles { $targets }
}

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
    [one] { $space_4 }résultat :{ $space_2 }{ $count } résultat, empreinte { $digest }, cibles { $targets }, ...
    [many] { $space_4 }résultat :{ $space_2 }{ $count } de résultats, empreinte { $digest }, cibles { $targets }, ...
   *[other] { $space_4 }résultat :{ $space_2 }{ $count } résultats, empreinte { $digest }, cibles { $targets }, ...
}

journal.cli.host.mcp.activity.schema.connection = (schéma 1 : aucune connexion consignée)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
    [one] Affichage de { $shown } enregistrement après examen de { $examined }. { $counts }
    [many] Affichage de { $shown } d’enregistrements après examen de { $examined }. { $counts }
   *[other] Affichage de { $shown } enregistrements après examen de { $examined }. { $counts }
}

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
    [one] Affichage de { $shown } enregistrement après examen de { $examined } (il peut y en avoir d’autres plus anciens). { $counts }
    [many] Affichage de { $shown } d’enregistrements après examen de { $examined } (il peut y en avoir d’autres plus anciens). { $counts }
   *[other] Affichage de { $shown } enregistrements après examen de { $examined } (il peut y en avoir d’autres plus anciens). { $counts }
}

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
    [one] Impossible d’analyser { $count } enregistrement de la période, exclu du total ci-dessus.
    [many] Impossible d’analyser { $count } d’enregistrements de la période, exclus du total ci-dessus.
   *[other] Impossible d’analyser { $count } enregistrements de la période, exclus du total ci-dessus.
}

journal.cli.host.mcp.connect.clients.footer = quand cela t’est demandé, saisis le code d’association et choisis les autorisations dans ton navigateur.

journal.cli.host.mcp.connect.clients.heading = connecter un agent de programmation sur cet ordinateur :

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }indiquer comment connecter un agent de programmation local et vérifier l’état de préparation { $term } local.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }produire du { $json_term } lisible par machine{ $line_break }

journal.cli.host.mcp.connect.local.config.error = { $term } local : { $url } (impossible de lire la configuration du journal)

journal.cli.host.mcp.connect.local.disabled = { $term } local : { $url } (désactivé dans la vue agents)

journal.cli.host.mcp.connect.local.listening = { $term } local : { $url } (en écoute)

journal.cli.host.mcp.connect.local.not.running = { $term } local : { $url } (pas en cours d’exécution. démarre ton journal avec { $up_cmd } ou ouvre l’app journal.)

journal.cli.host.mcp.connect.local.port.in.use = { $term } local : { $url } (le port { $port } est utilisé par un autre programme)

journal.cli.host.mcp.connect.local.unreachable = { $term } local : { $url } (signalé en cours d’exécution, mais il n’a pas répondu)

journal.cli.host.mcp.connect.not.compiled = { $cmd } n’est pas compilé dans ce build

journal.cli.host.mcp.connect.pairing.closed = période d’association : fermée. ouvre la vue agents de ton journal pour obtenir un code d’association :

journal.cli.host.mcp.connect.pairing.locked = période d’association : verrouillée après trop de tentatives. ouvre la vue agents de ton journal pour obtenir un nouveau code d’association :

journal.cli.host.mcp.connect.pairing.open = période d’association : ouverte (expire à { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = période d’association : le code d’association actuel est destiné à un autre mode de connexion. ouvre la vue agents de ton journal pour obtenir un code d’association local :

journal.cli.host.mcp.connect.pairing.unavailable = période d’association : indisponible (impossible de lire le stockage { $oauth_term })

journal.cli.host.mcp.connect.remote.heading = autres modes de connexion { $term } actifs :

journal.cli.host.mcp.connect.uninitialized = ton journal n’est pas encore configuré sur cet ordinateur. lance d’abord { $setup_cmd }.

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $line_break }sous-commandes :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Lancer le point de terminaison { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }Lancer la connexion pour les agents sur cet ordinateur{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }Afficher l’état du point de terminaison { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }Gérer les jetons porteurs { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }Gérer le code d’association de l’agent{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }Gérer les clients { $term_16 } enregistrés{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }gérer les autorisations des connexions{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }Afficher les demandes des connexions et l’issue de chaque requête{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }Effectuer une lecture { $term } sans ouvrir de port{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $line_break }sous-commandes :{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }indiquer comment connecter un agent de programmation local et vérifier l’état de préparation { $term } local{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }lancer le point de terminaison { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }lancer la connexion pour les agents sur cet ordinateur{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }afficher l’état du point de terminaison { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }gérer les jetons porteurs { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }gérer le code d’association de l’agent{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }gérer les clients { $term_16 } enregistrés{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }gérer les autorisations des connexions{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }afficher les demandes des connexions et l’issue de chaque requête{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }effectuer une lecture { $term } sans ouvrir de port{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }Lancer la connexion pour les agents sur cet ordinateur.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } n’est pas inclus dans cette version

journal.cli.host.mcp.local.door.mcp.local.door.failed = échec de mcp local-door : { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation } : { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }Gérer les clients { $term } enregistrés.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $line_break }sous-commandes :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }Lister les clients { $term } enregistrés{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }Révoquer un client { $term } enregistré{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }Lister les clients { $term } enregistrés.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } n’est pas inclus dans cette version

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke } : aucun client { $literal_oauth } correspondant

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Révoquer un client { $term } enregistré.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }client à révoquer{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = Client { $literal_oauth } { $client_id } révoqué.

journal.cli.host.mcp.pairing.at.expires.at = Expire à { $expires_at }.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = Le code fonctionne uniquement sur ton propre domaine.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = Le code fonctionne uniquement pour un agent sur cet ordinateur.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = Le code fonctionne uniquement pour un agent sur cet ordinateur. Pour connecter un agent autrement, utilise { $literal_door } lan, { $literal_solstone_me } ou hostname.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = Le code fonctionne uniquement pour un agent sur ton réseau.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = Le code fonctionne uniquement via { $literal_solstone_me }.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate } : aucun nom d’hôte n’est configuré pour ce journal. configure-en d’abord un dans l’app des agents.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate } : impossible de lire la configuration de ce journal.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke } : aucun code d’association actif à révoquer

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = Code d’association actif révoqué.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = Enregistre ce code maintenant. Il ne s’affichera plus et ne pourra pas être récupéré :

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }Générer un code d’association pour un agent, valable 10 minutes et utilisable une seule fois. Il s’affiche une seule fois.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }où le code fonctionne (par défaut : { $literal }, un agent sur cet ordinateur){ $line_break }

journal.cli.host.mcp.pairing.generated = Code d’association généré, valable 10 minutes et utilisable une seule fois.

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }Gérer le code d’association de l’agent.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $line_break }sous-commandes :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }Générer un code d’association{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }Révoquer le code d’association actuel{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } n’est pas inclus dans cette version

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Révoquer le code d’association actuel.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.mcp.permission.categories = Catégories : { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }supprimer les autorisations d’une connexion.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }connexion par jeton porteur, désignée par son nom{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }connexion { $term }, désignée par son identifiant client{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }avec { $flag }, précise l’autorisation si le client en a plusieurs{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = Autorisation supprimée pour la connexion { $connection }.

journal.cli.host.mcp.permission.connection = Connexion : { $connection }

journal.cli.host.mcp.permission.evaluation = Évaluation : { $evaluation }

journal.cli.host.mcp.permission.generation = Génération : { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }gérer les autorisations des connexions.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $line_break }sous-commandes :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }afficher les autorisations de toutes les connexions ou d’une seule{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }définir les autorisations d’une connexion{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }supprimer les autorisations d’une connexion{ $line_break }

journal.cli.host.mcp.permission.list.facets = { $connection }{ $tab }génération : { $generation }{ $tab }évaluation : { $evaluation }{ $tab }lecture : facettes ({ $facets })

journal.cli.host.mcp.permission.list.none = { $connection }{ $tab }génération : { $generation }{ $tab }évaluation : { $evaluation }{ $tab }aucune autorisation de lecture

journal.cli.host.mcp.permission.list.whole = { $connection }{ $tab }génération : { $generation }{ $tab }évaluation : { $evaluation }{ $tab }lecture : { $literal_whole_journal }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = Aucune autorisation configurée pour les connexions { $literal_mcp }.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = Aucune autorisation n’était configurée pour la connexion { $connection }.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear } : { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_permission } : la gestion des autorisations n’est pas incluse dans cette version

journal.cli.host.mcp.permission.permission.no.permission.configured = Autorisation : aucune autorisation configurée

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set } : { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set } : choisis une catégorie parmi { $categories }

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set } : choisis un niveau de détail des lieux parmi { $levels }

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set } : { $flag } exige { $category_flag }

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show } : { $error }

journal.cli.host.mcp.permission.places.precision = Détail des lieux : { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = Lecture :{ $space_7 }aucune autorisation de lecture configurée

journal.cli.host.mcp.permission.scope.facets = Portée de lecture : facettes ({ $facets })

journal.cli.host.mcp.permission.scope.whole = Portée de lecture : { $literal_whole_journal }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }niveau de détail de la localisation avec { $flag } : { $values } (par défaut : { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }définir les autorisations d’une connexion.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }connexion par jeton porteur, désignée par son nom{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }connexion { $term }, désignée par son identifiant client{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }avec { $flag }, précise l’autorisation si le client en a plusieurs{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }type de données que la connexion peut lire (répéter pour chaque type){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }pour les lectures du journal, cette facette seulement, désignée par son nom ; répéter pour en ajouter (par défaut : le journal entier){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = Autorisation de lecture { $literal_mcp } définie pour la connexion { $connection } (génération { $generation }).

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }afficher les autorisations de toutes les connexions ou d’une seule.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }connexion par jeton porteur, désignée par son nom{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }connexion { $term }, désignée par son identifiant client{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }avec { $flag }, précise l’autorisation si le client en a plusieurs{ $line_break }

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }Effectuer une lecture { $term_8 } en tant que connexion, sans ouvrir de port.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }connexion par jeton porteur, désignée par son nom{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }connexion { $term_16 }, désignée par son identifiant client{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }avec { $flag_18 }, précise l’autorisation si le client en a plusieurs{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }outil à appeler{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }arguments de l’outil sous forme d’objet { $term }{ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }Lancer le point de terminaison { $term }.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = échec de mcp service : { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } n’est pas inclus dans cette version

journal.cli.host.mcp.status.capability.compiled.in.true = fonctionnalité incluse à la compilation : true

journal.cli.host.mcp.status.capability.disabled = fonctionnalité : désactivée

journal.cli.host.mcp.status.capability.enabled = fonctionnalité : activée

journal.cli.host.mcp.status.capability.error = fonctionnalité : erreur

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }Afficher l’état du point de terminaison { $term }.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.mcp.status.lan.disabled = connexion par le réseau local : désactivée sur le port { $port }

journal.cli.host.mcp.status.lan.enabled = connexion par le réseau local : activée sur le port { $port }

journal.cli.host.mcp.status.local.disabled = connexion locale : désactivée à { $resource }

journal.cli.host.mcp.status.local.enabled = connexion locale : activée à { $resource }

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = État de la fonctionnalité et de la configuration { $literal_mcp } uniquement ; cela n’indique pas si le service tourne.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status } : impossible de lire le registre des jetons porteurs : { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status } : impossible de lire la configuration de la fonctionnalité { $literal_mcp } : { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } n’est pas inclus dans cette version

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status } : la configuration de la fonctionnalité { $literal_mcp } est invalide : { $error }

journal.cli.host.mcp.status.token.count = nombre de jetons : { $count }

journal.cli.host.mcp.status.token.unavailable = nombre de jetons : indisponible

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }Créer un jeton porteur pour une connexion. Le jeton s’affiche une seule fois.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }nom de la connexion à laquelle le jeton est destiné{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = Jeton porteur créé pour le nom { $label }.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = Accorde l’accès avant que l’agent se connecte. Un agent déjà connecté garde son ancienne liste d’outils jusqu’à sa prochaine connexion.

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }Gérer les jetons porteurs { $term }.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $line_break }sous-commandes :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }Créer un jeton porteur pour une connexion{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }Lister les jetons{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }Révoquer un jeton{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }Lister le nom et la date de création de chaque jeton.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Révoquer un jeton porteur d’après son nom.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }nom du jeton à révoquer{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = Jeton porteur révoqué pour le nom { $label }.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = Enregistre ce jeton maintenant. Il ne s’affichera plus et ne pourra pas être récupéré :

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_token } : la gestion des jetons n’est pas incluse dans cette version

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = tant que tu ne lui définis pas d’autorisations, un agent qui utilise ce jeton voit uniquement { $literal_save_memory } et { $literal_recall_memory }. pour appliquer le préréglage everyday pour les lectures du journal, ainsi que la lecture et la proposition de tuiles lorsqu’elles sont disponibles (ajoute { $literal_facet } NAME pour limiter les lectures du journal à cette seule facette ; les tuiles couvrent toujours tout le journal) :

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command } : erreur : { $option } n’est plus pris en charge. Indique la facette dans l’{ $term } de destination, par exemple { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }Naviguer vers un chemin dans le navigateur.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }Chemin d’{ $term } où naviguer.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = Navigation : { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: erreur : socket { $literal_1 } indisponible : { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: erreur : échec de l’encodage de la requête { $literal_1 } : { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }ouvre ton journal dans ton navigateur avec un lien à usage unique.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }page à ouvrir (par défaut : /){ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }afficher le lien à usage unique au lieu d’ouvrir un navigateur{ $line_break }

journal.cli.host.open.mint.could.not.make.link = ton journal n’a pas pu créer de lien : { $error }

journal.cli.host.open.mint.could.not.make.link.try = ton journal n’a pas pu créer de lien. réessaie.

journal.cli.host.open.mint.response.from.could.not.be = impossible de lire la réponse de ton journal. réessaie.

journal.cli.host.open.run.browser.could.not.be.opened = impossible d’ouvrir un navigateur ici. relance cette commande avec { $literal_1 }, puis ouvre le lien affiché dans la minute.

journal.cli.host.open.run.open.it.from.another.computer = pour l’ouvrir depuis un autre ordinateur, redirige d’abord les ports du journal via { $literal_1 } et garde ce terminal ouvert :

journal.cli.host.open.run.open.url.path = ouvre ton journal : { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = ton journal est à l’arrêt pour ce compte sur cet ordinateur, donc il n’y a rien à ouvrir. démarre-le avec { $literal_1 }.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = ton journal en cours d’exécution est antérieur à cette commande. redémarre-le avec { $literal_1 }, puis { $literal_2 }, et réessaie.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = ton journal est à l’arrêt pour ce compte sur cet ordinateur, donc il n’y a rien à ouvrir. ouvre l’app journal pour le démarrer.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = ton journal en cours d’exécution est antérieur à cette commande. quitte l’app journal, rouvre-la et réessaie.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = ton journal est à l’arrêt pour ce compte sur cet ordinateur, donc il n’y a rien à ouvrir. démarre-le depuis l’app journal, puis réessaie.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = ton journal en cours d’exécution est antérieur à cette commande. redémarre-le depuis l’app journal, puis réessaie.

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command } : erreur : l’option { $flag } attend un argument

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command } : erreur : l’option { $flag } attend un argument

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command } : erreur : entier invalide pour { $flag }

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command } : erreur : entier invalide pour { $flag } : "{ $value }"

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command } : erreur : la valeur de { $flag } doit être comprise entre 1 et 65535

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command } : erreur : arguments requis : { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command } : erreur : entier invalide pour { $flag } : "{ $value }"

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command } : erreur : la valeur de { $flag } doit être comprise entre 1 et 65535

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command } : erreur : l’option { $flag } attend un argument

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command } : erreur : les éléments du chemin doivent être en Unicode valide

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command } : erreur : argument attendu après { $name }

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command } : erreur : { $flag } doit être compris entre 1 et 1000

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command } : erreur : { $name } ne peut pas être vide

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command } : erreur : option inconnue { $other } ; options acceptées : { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command } : erreur : argument non reconnu pour { $subcommand } : { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command } : erreur : commande { $term } invalide : { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : client-id doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command } : erreur : un seul argument { $flag } { $argument } attendu

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command } : erreur : arguments requis : { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command } : erreur : commande { $term } oauth invalide : { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command } : erreur : arguments requis : { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command } : erreur : argument facultatif { $syntax } attendu

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command } : erreur : commande { $term } pairing invalide : { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command } : erreur : arguments requis : { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command } : erreur : mode de connexion inconnu, choisis parmi { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command } : erreur : commande { $term } permission invalide : { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command } : erreur : au moins un { $flag } est requis

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command } : erreur : la catégorie ne peut pas être vide

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : la catégorie doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command } : erreur : le nom de facette ne peut pas être vide

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : le nom de facette doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command } : erreur : le niveau de détail des lieux ne peut pas être vide

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : le niveau de détail des lieux doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command } : erreur : { $flag } ne peut être indiqué qu’une fois

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command } : erreur : arguments requis : { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command } : erreur : { $flag } est requis

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.probe.tool.is.required = { $command } : erreur : { $flag } est requis

journal.cli.host.parser.mcp.required.v2 = { $command } : erreur : arguments requis : { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command } : erreur : { $flag } ne peut pas être utilisé avec { $flag_2 }

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command } : erreur : l’horodatage de création ne peut pas être vide

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : l’horodatage de création doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command } : erreur : l’identifiant client oauth ne peut pas être vide

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : l’identifiant client oauth doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command } : erreur : { $flag } ou { $flag_2 } est requis

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command } : erreur : indique soit { $flag }, soit { $flag_2 }, pas les deux

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command } : erreur : le nom du jeton ne peut pas être vide

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : le nom du jeton doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command } : erreur : argument inattendu : { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command } : erreur : arguments requis : { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command } : erreur : commande { $term } token invalide : { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command } : erreur : un seul argument { $flag } { $argument } attendu

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command } : erreur : le nom doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command } : erreur : arguments requis : { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command } : erreur : arguments requis : { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command } : erreur : choix invalide : { $value } (choisis parmi { $literal })

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command } : erreur : arguments requis : { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command } : erreur : arguments non reconnus : { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command } : erreur : l’option { $flag } ne peut pas être répétée

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command } : erreur : l’option { $flag } attend un argument

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command } : erreur : entier invalide pour { $flag }

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command } : erreur : le jour doit comporter huit chiffres ({ $argument }), valeur reçue : { $value }

journal.cli.host.process.admission = échec de l’admission du processus du journal : { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:Erreur de lecture de { $path } : { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation } : aucun code d’association actif

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation } : aucun client { $literal_oauth } correspondant

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = échec du démarrage du superviseur : { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = échec de l’arrêt du superviseur : cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation } : { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation } : un jeton porteur existe déjà pour le nom { $label }

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation } : nom invalide : { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation } : aucun jeton porteur pour le nom { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp } : impossible d’interroger le registre oauth : { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp } : impossible d’interroger le registre des jetons : { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp } : plusieurs autorisations { $literal_oauth } correspondent à { $literal_client_id } { $client_id } ; précise { $literal_created } { $timestamp_arg }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp } : aucun jeton porteur pour le nom { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp } : aucune autorisation { $literal_oauth } ne correspond à { $literal_client_id } { $client_id }

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }Afficher les tâches planifiées{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }Traitement unifié des fichiers d’observation{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }Traiter les fichiers d’un jour précis (format { $argument }) au lieu d’attendre les nouveaux fichiers{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }Nombre maximal de tâches simultanées de description de l’écran avec { $flag } (par défaut : 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }Supprimer les résultats d’écran ou d’audio existants puis relancer le traitement (exige { $flag }){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }Limiter à un segment précis (format { $argument_19 }, exige { $flag }){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }Limiter à un flux précis (exige { $flag }){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }Afficher ce qui serait traité (ou supprimé avec { $flag_14 }), sans rien modifier{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }Activer les logs de débogage{ $line_break }

journal.cli.host.sense.sense.batch.failed = échec du traitement par lot de sense : { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = échec de l’admission de sense liée à la perte du parent : { $error }

journal.cli.host.sense.service.sense.service.failed = échec du service sense : { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = erreur : argument inattendu "{ $text }" ; indique le port sous la forme { $flag } { $port }

journal.cli.host.service.argument.range = erreur : argument inattendu "{ $text }" ; indique un port entre 1 et 65535 sous la forme { $flag } { $argument }

journal.cli.host.service.argument.unexpected = erreur : argument inattendu "{ $text }" ; indique le port sous la forme { $flag } { $argument }

journal.cli.host.service.conflicting.absent.systemd.state = état d’absence contradictoire dans { $systemd }

journal.cli.host.service.could.not.clear.the.service.s.ready.state = impossible de réinitialiser l’état de préparation du service : { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = impossible de trouver l’installation de { $solstone } à partir de { $path }

journal.cli.host.service.could.not.resolve.journal = impossible de localiser le journal

journal.cli.host.service.could.not.resolve.the.solstone.executable = impossible de déterminer l’exécutable de { $solstone } : { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = impossible de vérifier l’installation enregistrée : { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = impossible de vérifier l’installation de { $solstone } : { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = impossible de vérifier le stockage de la configuration de { $solstone } : { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = impossible de confirmer que le service utilise ce journal. exécute "{ $setup }" pour mettre à jour l’emplacement enregistré.

journal.cli.host.service.create.service.directory = création du répertoire du service : { $source }

journal.cli.host.service.create.service.health.directory = création du répertoire d’état du service : { $source }

journal.cli.host.service.duplicate.systemd.property = propriété { $systemd } en double : { $key }

journal.cli.host.service.entry.is.not.a.regular.file = l’entrée n’est pas un fichier ordinaire

journal.cli.host.service.error.details = erreur : { $detail }

journal.cli.host.service.executable.parent = l’exécutable du service n’a pas de répertoire parent

journal.cli.host.service.file.absent = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : { $path } refusé (absent)
    [install] service, installation : { $path } refusé (absent)
    [operate] service, action : { $path } refusé (absent)
    [restart] service, redémarrage : { $path } refusé (absent)
    [route-repair] service, réparation du chemin de lancement : { $path } refusé (absent)
    [status] service, lecture de l’état : { $path } refusé (absent)
    [stop] service, arrêt : { $path } refusé (absent)
   *[uninstall] service, désinstallation : { $path } refusé (absent)
}

journal.cli.host.service.file.foreign = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
    [install] service, installation : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
    [operate] service, action : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
    [restart] service, redémarrage : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
    [route-repair] service, réparation du chemin de lancement : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
    [status] service, lecture de l’état : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
    [stop] service, arrêt : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
   *[uninstall] service, désinstallation : { $path } refusé (non reconnu comme un fichier de service créé par le journal)
}

journal.cli.host.service.file.managed = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : { $path } refusé (fichier géré)
    [install] service, installation : { $path } refusé (fichier géré)
    [operate] service, action : { $path } refusé (fichier géré)
    [restart] service, redémarrage : { $path } refusé (fichier géré)
    [route-repair] service, réparation du chemin de lancement : { $path } refusé (fichier géré)
    [status] service, lecture de l’état : { $path } refusé (fichier géré)
    [stop] service, arrêt : { $path } refusé (fichier géré)
   *[uninstall] service, désinstallation : { $path } refusé (fichier géré)
}

journal.cli.host.service.file.unknown = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
    [install] service, installation : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
    [operate] service, action : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
    [restart] service, redémarrage : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
    [route-repair] service, réparation du chemin de lancement : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
    [status] service, lecture de l’état : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
    [stop] service, arrêt : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
   *[uninstall] service, désinstallation : { $path } refusé (impossible de vérifier le fichier de service : { $cause })
}

journal.cli.host.service.incomplete.systemd.property.set = ensemble de propriétés { $systemd } incomplet

journal.cli.host.service.inspect.launchd.directory = examen du répertoire { $launchd } : { $error }

journal.cli.host.service.inspect.service.directory = examen du répertoire du service : { $error }

journal.cli.host.service.inspect.service.health.directory = examen du répertoire d’état du service : { $error }

journal.cli.host.service.inspect.service.journal.root = examen de la racine du journal du service : { $error }

journal.cli.host.service.inspect.stale.launchd.unit = examen de l’unité { $launchd } périmée : { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = l’installation a changé pendant l’attente du nouveau dossier du journal

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd } a accepté la demande de déchargement, mais le service est toujours présent

journal.cli.host.service.launchd.directory.is.not.a.real.directory = le répertoire { $launchd } n’est pas un répertoire ordinaire

journal.cli.host.service.launchd.observation.was.not.utf = l’observation de { $launchd } n’était pas en UTF-8

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd } a omis les arguments ou les a fournis sous une forme invalide

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd } a omis l’état d’exécution

journal.cli.host.service.malformed.systemd.property = propriété { $systemd } mal formée

journal.cli.host.service.manager.disable.service = échec de la désactivation du service : { $result }

journal.cli.host.service.manager.disable.stale.service = échec de la désactivation du service périmé : { $result }

journal.cli.host.service.manager.enable.service = échec de l’activation du service : { $result }

journal.cli.host.service.manager.load.installed.service = échec du chargement du service installé : { $result }

journal.cli.host.service.manager.load.service = échec du chargement du service : { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = échec du chargement du service après le changement de dossier du journal : { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = échec du rechargement du service après le changement de dossier du journal : { $result }

journal.cli.host.service.manager.reload.systemd = échec du rechargement de systemd : { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = échec du rechargement de systemd pour la réparation du chemin de lancement : { $result }

journal.cli.host.service.manager.request.launchd.unload = échec de la demande de déchargement auprès de launchd : { $result }

journal.cli.host.service.manager.restart.service = échec du redémarrage du service : { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = échec du redémarrage du service pour la réparation du chemin de lancement : { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = échec du démarrage après le changement de dossier du journal : { $result }

journal.cli.host.service.manager.start.service = échec du démarrage du service : { $result }

journal.cli.host.service.manager.stop.service = échec de l’arrêt du service : { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = échec de l’arrêt du service avant le changement de dossier du journal : { $result }

journal.cli.host.service.manager.stop.service.before.restart = échec de l’arrêt du service avant le redémarrage : { $result }

journal.cli.host.service.manager.stop.stale.service = échec de l’arrêt du service périmé : { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = échec du déchargement du service launchd périmé : { $result }

journal.cli.host.service.manager.unload.stale.service = échec du déchargement du service périmé : { $result }

journal.cli.host.service.metadata = métadonnées : { $error }

journal.cli.host.service.open.your.journal = ouvre ton journal : { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = ouvre ton journal : { $open }

journal.cli.host.service.parse.stale.launchd.unit = analyse de l’unité { $launchd } périmée : { $error }

journal.cli.host.service.port.invalid = erreur : port invalide "{ $value }"

journal.cli.host.service.preserved.service.unit = unité de service { $path } conservée

journal.cli.host.service.read = lecture : { $error }

journal.cli.host.service.ready.timeout = le service n’était pas prêt au bout de 120 secondes

journal.cli.host.service.recheck.stale.launchd.unit = nouvelle vérification de l’unité { $launchd } périmée : { $error }

journal.cli.host.service.registration.a.different.unit.answers.to.this.name = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. une unité différente répond à ce nom. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.the.launch.agent.is.not.the.one.journal.manages = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. le LaunchAgent diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.the.launch.agent.s.program.is.not.a.journal = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. le programme du LaunchAgent n’est pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.carries.a.drop.in.journal.did.not = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. l’unité contient un fichier de surcharge que le journal n’a pas écrit. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.file.is.not.the.one.journal.manages = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. le fichier d’unité diffère de celui que le journal gère. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.is.in.an.unexpected.state = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. l’unité est dans un état inattendu. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.the.unit.s.execstart.is.not.a.journal.launcher = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine le changement du dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine le nettoyage du service launchd périmé toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [install] service, installation : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine l’installation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [operate] service, action : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine l’action toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine le démarrage après le changement de dossier du journal toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [status] service, lecture de l’état : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la lecture de l’état toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [stop] service, arrêt : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine l’arrêt toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [uninstall] service, désinstallation : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la désinstallation toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [up] service, mise en route : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la mise en route toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
    [verify-service-stop] service, vérification de l’arrêt du service : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification de l’arrêt du service toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
   *[verify-unload] service, vérification du déchargement : refus. la directive ExecStart de l’unité ne désigne pas un lanceur du journal. le journal ne l’écrasera pas. Si c’est volontaire, termine la vérification du déchargement toi-même. Sous Linux, exécute `{ $restart_command }`, puis vérifie la version en cours d’exécution avec `{ $inspect_command }`
}

journal.cli.host.service.registration.unknown = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : impossible de vérifier l’enregistrement du service : { $cause }
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : impossible de vérifier l’enregistrement du service : { $cause }
    [install] service, installation : impossible de vérifier l’enregistrement du service : { $cause }
    [operate] service, action : impossible de vérifier l’enregistrement du service : { $cause }
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : impossible de vérifier l’enregistrement du service : { $cause }
    [status] service, lecture de l’état : impossible de vérifier l’enregistrement du service : { $cause }
    [stop] service, arrêt : impossible de vérifier l’enregistrement du service : { $cause }
    [uninstall] service, désinstallation : impossible de vérifier l’enregistrement du service : { $cause }
    [up] service, mise en route : impossible de vérifier l’enregistrement du service : { $cause }
    [verify-service-stop] service, vérification de l’arrêt du service : impossible de vérifier l’enregistrement du service : { $cause }
   *[verify-unload] service, vérification du déchargement : impossible de vérifier l’enregistrement du service : { $cause }
}

journal.cli.host.service.remove.service.unit = suppression de l’unité de service : { $error }

journal.cli.host.service.remove.stale.launchd.unit = suppression de l’unité { $launchd } périmée : { $error }

journal.cli.host.service.removed = { $path } supprimé

journal.cli.host.service.removed.stale.launchd.plist = plist { $launchd } périmé supprimé : { $path }

journal.cli.host.service.removed.stale.service.registration = enregistrement périmé du service supprimé

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = le lanceur du service pour la réparation du chemin de lancement n’est pas un fichier ordinaire exécutable

journal.cli.host.service.route.repair.service.launcher.is.unavailable = le lanceur du service pour la réparation du chemin de lancement est indisponible : { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = les arguments de fin de commande de l’unité de service sont invalides pour la réparation du chemin de lancement

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = la directive { $exec_start } de l’unité de service est invalide pour la réparation du chemin de lancement

journal.cli.host.service.route.repair.service.unit.has.no.execstart = la directive { $exec_start } manque dans l’unité de service pour la réparation du chemin de lancement

journal.cli.host.service.route.repair.service.unit.is.not.utf = l’unité de service pour la réparation du chemin de lancement n’est pas en UTF-8

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = exécute "{ $setup }" ou "{ $install }" pour l’installer.

journal.cli.host.service.scan.launchd.directory = examen du répertoire { $launchd } : { $error }

journal.cli.host.service.scan.launchd.entry = examen d’une entrée { $launchd } : { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = le service est devenu actif pendant le changement de dossier du journal

journal.cli.host.service.service.command.output.exceeded.kib = la sortie de la commande de service a dépassé 256 KiB

journal.cli.host.service.service.command.output.failed = échec de la lecture de la sortie de la commande de service : { $error }

journal.cli.host.service.service.command.spawn.failed = échec du lancement de la commande de service : { $error }

journal.cli.host.service.service.command.timed.out = délai d’exécution de la commande de service dépassé

journal.cli.host.service.service.command.wait.failed = échec de l’attente de la commande de service : { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = le chemin du répertoire du service contient un composant non sûr

journal.cli.host.service.service.directory.escaped.home = le répertoire du service sort du répertoire personnel

journal.cli.host.service.service.enabled = service activé

journal.cli.host.service.service.health.path.is.not.a.real.directory = le chemin d’état du service ne désigne pas un répertoire ordinaire

journal.cli.host.service.service.home = répertoire personnel du service : { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = service install: impossible de localiser le journal

journal.cli.host.service.service.install.current.executable.has.no.directory = service install: l’exécutable actuel n’a pas de répertoire

journal.cli.host.service.service.install.invalid.installation.identity.arguments = service install: arguments d’identité d’installation invalides : { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = service install exige des arguments d’identité d’installation

journal.cli.host.service.service.installed = service : installé

journal.cli.host.service.service.journal.root.is.not.a.real.directory = la racine du journal du service ne désigne pas un répertoire ordinaire

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = le lanceur du service n’est pas un fichier ordinaire exécutable

journal.cli.host.service.service.launcher.is.unavailable = le lanceur du service est indisponible : { $error }

journal.cli.host.service.service.loaded.into.launchd = service chargé dans { $launchd }

journal.cli.host.service.service.lock = verrou du service : { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = la gestion des services est prise en charge uniquement sous linux et mac

journal.cli.host.service.service.not.installed = service : non installé

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = service non installé. exécute d’abord "{ $install }".

journal.cli.host.service.service.path.is.not.utf = le chemin du service n’est pas en UTF-8

journal.cli.host.service.service.registration.has.no.matching.managed.file = aucun fichier géré ne correspond à l’enregistrement du service

journal.cli.host.service.service.registration.has.no.valid.port = l’enregistrement du service n’indique aucun port valide

journal.cli.host.service.service.restarted = service redémarré

journal.cli.host.service.service.runtime.state.was.unexpected = { $operation ->
    [change-journal-folder] service, changement du dossier du journal : état d’exécution inattendu
    [clean-stale-launchd-service] service, nettoyage du service launchd périmé : état d’exécution inattendu
    [install] service, installation : état d’exécution inattendu
    [operate] service, action : état d’exécution inattendu
    [start-after-changing-journal-folder] service, démarrage après le changement de dossier du journal : état d’exécution inattendu
    [status] service, lecture de l’état : état d’exécution inattendu
    [stop] service, arrêt : état d’exécution inattendu
    [uninstall] service, désinstallation : état d’exécution inattendu
    [up] service, mise en route : état d’exécution inattendu
    [verify-service-stop] service, vérification de l’arrêt du service : état d’exécution inattendu
   *[verify-unload] service, vérification du déchargement : état d’exécution inattendu
}

journal.cli.host.service.service.started = service démarré

journal.cli.host.service.service.stderr.reader.panicked = panique du lecteur de stderr du service

journal.cli.host.service.service.stderr.unavailable = stderr du service indisponible

journal.cli.host.service.service.stdout.reader.panicked = panique du lecteur de stdout du service

journal.cli.host.service.service.stdout.unavailable = stdout du service indisponible

journal.cli.host.service.service.stopped = service arrêté

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = service arrêté, mais impossible de réinitialiser son état de préparation : { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = l’unité de service a changé avant la publication ; aucune écriture

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = l’unité de service a changé pendant l’opération ; le fichier de remplacement est conservé

journal.cli.host.service.service.unit.has.no.parent = l’unité de service n’a pas de répertoire parent

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = l’unité de service n’a aucun répertoire personnel de confiance parmi ses répertoires de niveau supérieur

journal.cli.host.service.service.unit.publication.failed = échec de la publication de l’unité de service : { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = unité de service publiée, persistance sur disque incertaine : { $other }

journal.cli.host.service.service.was.not.installed = le service n’était pas installé

journal.cli.host.service.sign.in.invalid = erreur : { $flag } attend { $literal } ou { $literal_3 }

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = le plist { $launchd } périmé a changé pendant le nettoyage ; { $path } conservé

journal.cli.host.service.stale.launchd.unit.has.a.foreign.label = l’unité { $launchd } périmée porte un nom externe

journal.cli.host.service.stale.launchd.unit.has.conflicting.program.fields = l’unité { $launchd } périmée contient des champs de programme contradictoires

journal.cli.host.service.stale.launchd.unit.has.no.label = l’unité { $launchd } périmée n’a pas de nom

journal.cli.host.service.stale.launchd.unit.has.no.launcher = l’unité { $launchd } périmée n’a pas de lanceur

journal.cli.host.service.stale.launchd.unit.is.foreign.or.unrecognized = l’unité { $launchd } périmée est externe ou inconnue

journal.cli.host.service.stale.launchd.unit.is.not.a.dictionary = l’unité { $launchd } périmée n’est pas un dictionnaire

journal.cli.host.service.state.running = état : en cours d’exécution ({ $manager })

journal.cli.host.service.state.stopped = état : arrêté

journal.cli.host.service.subcommand.unknown = sous-commande inconnue : { $value } ; sous-commandes disponibles : { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = l’observation de { $systemd } n’était pas en UTF-8

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = le service précédent ne s’est pas arrêté avant son remplacement

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = l’exécutable de { $solstone } n’a pas de répertoire parent

journal.cli.host.service.unit.exceeds.mib = l’unité dépasse 1 MiB

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = le chemin de l’unité n’a aucun répertoire personnel de confiance parmi ses répertoires de niveau supérieur

journal.cli.host.service.unrecognized.systemd.active.substate.pair = combinaison active/substate de { $systemd } inconnue

journal.cli.host.service.unsafe.service.directory = répertoire de service non sûr : { $path }

journal.cli.host.service.usage = Usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(par défaut : 5015 ; { $term } uniquement){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(redémarrage ; { $flag } ne fait rien si le service n’est pas installé){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(démarrage et état ; le service doit être installé){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(arrêt){ $line_break }

journal.cli.host.service.windows.only = cette commande de service est disponible uniquement sous Windows

journal.cli.host.service.wrote = écriture de { $path } terminée

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }adresse d’écoute :{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command } : erreur : choix invalide pour l’argument { $literal } : "{ $value }" (choisis parmi { $literal_3 })

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }Afficher l’adresse d’écoute de convey et l’état de l’{ $term } du tableau de bord{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command } : erreur : choix invalide pour l’argument { $literal } : "{ $value }" (choisis parmi { $literal_3 })

journal.cli.host.settings.error.unrecognized.arguments = { $command } : erreur : arguments non reconnus : { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }Gérer les paramètres locaux du journal{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }Gérer les paramètres de convey{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.settings.open = ouvre-le avec :{ $space_6 }{ $command }

journal.cli.host.settings.port.read = Erreur : { $path } : { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }Afficher l’état sous une forme lisible par une machine.{ $line_break }

journal.cli.host.settings.url = url du tableau de bord :{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal } : erreur : { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } ({ $term } uniquement){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Activer les logs de débogage{ $line_break }

journal.cli.host.spl.service.spl.service.failed = échec du service spl : { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }Suivre l’état du système du journal{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Port de { $term } (0 = choix automatique d’un port libre){ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }Désactiver le traitement quotidien à minuit{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }Ne pas démarrer le serveur { $term_17 } (lance-le manuellement pour{ $line_break }{ $spaces_21 }le déboguer){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }Ne pas démarrer le relais du réseau privé{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }Ne pas démarrer l’app web { $term }{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }Ne pas initialiser ni exécuter le moteur de planification{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }Exiger que le processus parent direct reste actif{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }Utiliser ce chemin comme racine du journal au lieu de{ $line_break }{ $spaces_21 }rechercher son emplacement habituel.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }Port de connexion des appareils associés (par défaut : 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }Activer les logs de débogage{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = une autre tentative de démarrage de { $brand } est en attente après avoir détecté une activité récente du journal.{ $break_line }cette tentative n’a pas continué pendant cette attente.{ $break_line }attends un instant, puis réessaie.

journal.cli.host.supervisor.admission.wait.terminal = un signal de présence récent d’une autre exécution est présent.{ $break_line }l’app solstone n’a pas démarré tant que ce signal était présent.{ $break_line }attends un instant, puis réessaie.

journal.cli.host.supervisor.admission.wait.unverifiable = impossible de vérifier l’état du démarrage.{ $break_line }attends un instant, puis réessaie.

journal.cli.host.supervisor.already.running = ton journal est déjà en cours d’exécution.{ $break_line }{ $break_line }cette tentative s’est arrêtée pour laisser tourner le journal. tu n’as rien à faire.{ $break_line }

journal.cli.host.supervisor.binding.home = répertoire personnel : { $error }

journal.cli.host.supervisor.binding.installation.root = racine de l’installation : { $error }

journal.cli.host.supervisor.binding.journal.token = jeton du journal : { $error }

journal.cli.host.supervisor.binding.owner.storage = stockage du propriétaire : { $error }

journal.cli.host.supervisor.binding.root.token = jeton racine : { $error }

journal.cli.host.supervisor.binding.saved.binding = association enregistrée : { $error }

journal.cli.host.supervisor.binding.unreadable = impossible de charger l’association d’installation enregistrée

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }Suivre l’état du système du journal{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Port de { $term } (0 = choix automatique d’un port libre){ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }Désactiver le traitement quotidien à minuit{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }Ne pas démarrer le serveur { $term_17 } (lance-le manuellement pour{ $line_break }{ $spaces_21 }le déboguer){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }Ne pas démarrer le relais du réseau privé{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }Ne pas démarrer l’app web { $term }{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }Ne pas initialiser ni exécuter le moteur de planification{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }Utiliser ce chemin comme racine du journal au lieu de{ $line_break }{ $spaces_21 }rechercher son emplacement habituel.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }Port de connexion des appareils associés (par défaut : 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }Activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }Activer les logs de débogage{ $line_break }

journal.cli.host.supervisor.journal.program.folder = Une réinstallation ou une désinstallation supprime ce dossier du programme. Choisis un emplacement pour ton journal en dehors de ce dossier. Si ton journal s’y trouve déjà, quitte l’app journal. Si la configuration est terminée, exécute "{ $stop }", puis "{ $uninstall }", et attends que la désinstallation réussisse. Déplace le dossier entier du journal hors du dossier du programme avant de réinstaller ou de désinstaller, puis sélectionne son nouvel emplacement avec "{ $setup }" en remplaçant { $path } par le nouveau chemin.

journal.cli.host.supervisor.journal.token.mismatch = impossible de vérifier cette installation.{ $line_break }exécute "{ $setup }" pour la vérifier. si la configuration aboutit, réessaie.{ $line_break }détails : l’association d’installation enregistrée correspond à un autre journal

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } est la commande de démarrage du serveur (elle accepte un port). Pour gérer le service, utilise : { $service_verb }. Tu voulais dire { $requested } ?

journal.cli.host.supervisor.recovery.closing = cette tentative de démarrage n’a pas pu continuer.{ $line_break }{ $line_break }la dernière exécution est encore en cours d’arrêt. attends un instant, puis réessaie.{ $line_break }{ $line_break }tes souvenirs sont intacts.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = détails : impossible de confirmer l’arrêt d’un programme auxiliaire

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = détails : un programme auxiliaire s’est arrêté avant d’être prêt

journal.cli.host.supervisor.recovery.identity.establishment = détails : impossible d’identifier un programme auxiliaire

journal.cli.host.supervisor.recovery.initial.admission.handshake = détails : un programme auxiliaire n’a pas répondu à temps

journal.cli.host.supervisor.recovery.launch = détails : impossible de démarrer un programme auxiliaire

journal.cli.host.supervisor.recovery.retry = cette tentative de démarrage n’a pas pu continuer.{ $line_break }{ $line_break }attends un instant, puis réessaie.{ $line_break }{ $line_break }tes souvenirs sont intacts.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = environnement d’exécution du superviseur indisponible : { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = capture du service du superviseur indisponible : { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = ton journal ne peut pas démarrer, car un autre compte exécute son journal sur cet ordinateur. un seul journal peut fonctionner à la fois sur un ordinateur. le tien pourra démarrer quand l’autre compte aura arrêté son journal ou fermé sa session.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = ton journal ne peut pas démarrer, car le port { $port } est déjà utilisé sur cet ordinateur, généralement par un journal en cours d’exécution sous un autre compte. un seul journal peut fonctionner à la fois sur cet ordinateur.

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }Gérer la connexion à { $term }, les jetons et le catalogue des modèles.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }Se connecter à { $term } via { $term_9 } dans le navigateur{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }Se déconnecter et révoquer les identifiants { $term } actifs{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }Afficher l’état actuel de l’authentification à { $term }{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }Lister les modèles { $term } disponibles{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }Lister les modèles { $term } disponibles.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Racine du journal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }Produire du { $term_11 } lisible par une machine{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }Se connecter à { $term } via { $term_4 } dans le navigateur.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }Racine du journal{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }Ne pas ouvrir automatiquement le navigateur par défaut{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }Se déconnecter et révoquer les identifiants { $term } actifs.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Racine du journal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }Supprimer le fichier d’identifiants enregistré et l’enregistrement{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }Afficher l’état actuel de l’authentification à { $term }.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Racine du journal{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }Produire du { $term_11 } lisible par une machine{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = le serveur d’authentification { $literal_1 } est temporairement indisponible (429 ou 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = le stockage des identifiants { $literal_1 } est occupé

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = le serveur d’authentification a refusé la requête { $literal_1 }

journal.cli.host.thinking.credential.chatgpt.request.was.code = requête { $literal_1 } refusée : { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = le serveur { $literal_1 } a renvoyé des données mal formées ({ $field } manquant ou invalide)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = le serveur { $literal_1 } a renvoyé des données mal formées

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = octroi de jeton { $literal_1 } reçu du serveur, mais impossible de l’enregistrer sur disque

journal.cli.host.thinking.credential.i.o.during.credential.operation = erreur d’entrée-sortie pendant l’opération sur les identifiants : { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = erreur réseau lors de la communication avec les serveurs d’authentification { $literal_1 }

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path } : stockage des identifiants illisible ou corrompu ; exécute "{ $literal_1 }"

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = ce compte { $literal_1 } n’est pas admissible

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }Choisir le mode de réflexion du journal ou gérer l’authentification { $term }.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }Définir le mode de réflexion ({ $literal }, { $literal_10 } ou { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }Gérer la connexion à { $term } et ses jetons{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = le compte ne correspond pas : exécute "{ $literal_1 }"

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = échec de la connexion à { $literal_1 } : { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = connexion à { $literal_2 } requise : exécute "{ $literal_1 }"

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = connexion à { $literal_1 } réussie.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = déconnexion de { $literal_1 } terminée.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = déconnexion de { $literal_1 } terminée.{ $line_break }Pour la finaliser, dissocie solstone dans les paramètres de ton compte { $literal_1 }.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = utilisation du plan : refusée

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = état : aucune connexion

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = état : connexion active

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }Définir le mode de réflexion utilisé par { $literal }.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }Mode de réflexion à activer.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }fournisseur { $argument } : { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } ou { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }Nom du modèle { $argument } dans le cloud{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }Racine du journal{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }Afficher en mode interactif l’activité des services, des observations, des tâches et du système de réflexion.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }afficher cette aide et quitter{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }activer la sortie détaillée{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }activer la sortie de débogage{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }Démarrer le service installé du journal s’il est à l’arrêt, puis attendre qu’il soit prêt.{ $line_break }{ $line_break }options :{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }afficher cette aide et quitter{ $line_break }

journal.cli.host.usage.commands = Usage:{ $line_break }{ $commands }

journal.cli.host.warm.development = Un binaire MANQUANT EN DÉVELOPPEMENT est un binaire voisin qui n’a été ni compilé ni testé dans l’arborescence de développement. warm indique son nom sans échouer.

journal.cli.host.warm.inventory = Warm vérifie les { $count } binaires natifs déclarés par les feuilles de paquetage maturin { $bindings } de l’hôte.

journal.cli.host.warm.linux.dynamic = Sous Linux, { $solstone_core_speakers_analyze } et { $solstone_core_vad_analyze } chargent dynamiquement { $onnx }, qui est fourni. { $solstone_core_vulkan_probe } charge dynamiquement le chargeur { $vulkan } de l’hôte. Warm vérifie la résolution par le chargeur et le démarrage. Le type de liaison de { $solstone_core_describe } n’est pas vérifié ici ; la validation du paquet wheel interdit seulement la liaison dynamique à { $ffmpeg }.

journal.cli.host.warm.linux.static = Sous Linux, { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol } et { $solstone_core_depict } sont liés statiquement à musl. Warm vérifie qu’ils démarrent et atteignent leur propre code. Aucune résolution par un chargeur dynamique à vérifier.

journal.cli.host.warm.mac = Sous macOS, tout fichier Mach-O est lié à { $library }. La propriété est renseignée, mais diffère de Linux : warm signale les échecs de signature, de quarantaine et de { $dyld }.

journal.cli.host.warm.platforms = Lignes de warm réservées à certaines plateformes : { $rows }. Elles affichent SANS OBJET sur un hôte auquel elles ne s’appliquent pas, sans faire échouer warm.

journal.cli.host.warm.repair.development = { $space_2 }réparation : compile cette crate dans un environnement de développement configuré.

journal.cli.host.warm.repair.execution = { $space_2 }réparation : corrige l’échec d’exécution signalé sur l’hôte, puis réinstalle l’outil hôte qui possède ce binaire si nécessaire.

journal.cli.host.warm.repair.missing = { $space_2 }réparation : réinstalle ou mets à jour l’outil hôte qui possède ce binaire avec la famille d’installateurs qui a créé cet environnement.

journal.cli.host.warm.repair.platform = { $space_2 }réparation : aucune sur cette plateforme.

journal.cli.host.warm.row.development = MANQUANT EN DÉVELOPPEMENT { $binary } : { $path } manque à côté de l’exécutable de développement

journal.cli.host.warm.row.executable = CHARGEMENT IMPOSSIBLE { $binary } : impossible de déterminer l’exécutable actuel : { $error }

journal.cli.host.warm.row.exit = EXÉCUTÉ { $binary } : code de sortie { $code }

journal.cli.host.warm.row.library = CHARGEMENT IMPOSSIBLE { $binary } : impossible de charger la bibliothèque partagée { $library }

journal.cli.host.warm.row.missing = MANQUANT { $binary } : { $path } manque à côté de l’exécutable en cours d’exécution

journal.cli.host.warm.row.no.code = CHARGEMENT IMPOSSIBLE { $binary } : arrêt sans code de sortie

journal.cli.host.warm.row.platform = SANS OBJET { $binary } : binaire réservé à Linux, sans objet sur cette plateforme

journal.cli.host.warm.row.signal = CHARGEMENT IMPOSSIBLE { $binary } : arrêté par le signal { $signal }

journal.cli.host.warm.row.spawn = CHARGEMENT IMPOSSIBLE { $binary } : échec du lancement de { $path } : { $error }

journal.cli.host.warm.summary = { $quantity ->
    [one] Bilan : { $ran } exécutés, { $missing } manquants, { $cannot_load } impossibles à charger, { $gaps } manquant en développement, { $not_applicable } sans objet.
    [many] Bilan : { $ran } exécutés, { $missing } manquants, { $cannot_load } impossibles à charger, { $gaps } de manquants en développement, { $not_applicable } sans objet.
   *[other] Bilan : { $ran } exécutés, { $missing } manquants, { $cannot_load } impossibles à charger, { $gaps } manquants en développement, { $not_applicable } sans objet.
}

journal.cli.host.warm.unresolved = { $space_2 }bibliothèque introuvable : { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = l’installation adoptée n’a pas de chemin de journal

journal.cli.host.windows.service.background.service.is.not.installed = le service d’arrière-plan n’est pas installé

journal.cli.host.windows.service.background.service.stopped = service d’arrière-plan arrêté

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = impossible de modifier le fonctionnement en arrière-plan de ton journal.{ $break_line }exécute "{ $command_solstone_journal_service_status }" pour le vérifier.{ $break_line }détails : { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = impossible de vérifier le fonctionnement en arrière-plan de ton journal.{ $break_line }réessaie dans un instant. si le problème persiste, inclus les détails ci-dessous dans une demande d’assistance.{ $break_line }détails : { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = le délai avant désinstallation est hors limites

journal.cli.host.windows.service.cannot.identify.one.running.service.task = impossible d’identifier une seule tâche planifiée de service en cours d’exécution

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = impossible de déterminer le répertoire des artefacts de la tâche planifiée

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = une désinstallation complète exige une identité d’installation adoptée

journal.cli.host.windows.service.could.not.clear.prior.update.intent = impossible d’effacer l’intention de mise à jour précédente : { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = impossible d’effacer la reprise à l’ouverture de session { $literal_windows } : { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = impossible de consommer l’intention de mise à jour : { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = impossible d’examiner l’exécutable actuel : { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = impossible de charger l’association d’installation : { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = impossible de trouver le répertoire de base du propriétaire : { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = impossible de préparer la reprise à l’ouverture de session { $literal_windows } : { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = impossible de lire l’enregistrement de l’intention de mise à jour : { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = impossible de déterminer la racine de l’identité à partir du répertoire de l’exécutable

journal.cli.host.windows.service.could.not.resolve.root.token = impossible de déterminer le jeton racine : { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = impossible de déterminer la racine de désinstallation

journal.cli.host.windows.service.could.not.retrieve.user.sid = impossible de récupérer le { $literal_sid } du compte : { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = impossible d’écrire l’enregistrement de l’intention de mise à jour : { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = demande d’arrêt du processus de travail direct : { $termination } ; observation du processus de travail direct : { $observed }

journal.cli.host.windows.service.error.invalid.port = erreur : port invalide "{ $port }"

journal.cli.host.windows.service.installation.identity.census.is.unreadable = l’inventaire des identités d’installation est illisible

journal.cli.host.windows.service.installation.provider.location.is.unavailable = l’emplacement du fournisseur d’installation est indisponible

journal.cli.host.windows.service.installed.command.contains.invalid.text = la commande installée contient du texte invalide

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = l’action de la tâche planifiée installée ne correspond pas à l’action relue

journal.cli.host.windows.service.is.registered.expected = { $registered } est enregistré, alors que { $expected } est attendu

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = appartient à une autre installation du journal

journal.cli.host.windows.service.it.is.registered.to.another.account = enregistré pour un autre compte

journal.cli.host.windows.service.it.runs.the.journal.at.expected = exécute le journal dans { $registered }, alors que { $journal } est attendu

journal.cli.host.windows.service.journal = journal : { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = le chemin du journal contient du texte invalide

journal.cli.host.windows.service.native.process.birth.changed = l’heure de création du processus natif a changé

journal.cli.host.windows.service.native.process.birth.is.missing = l’heure de création du processus natif est absente

journal.cli.host.windows.service.native.process.pid.is.invalid = le PID du processus natif est invalide

journal.cli.host.windows.service.native.windows.directory.is.unavailable = le répertoire natif { $literal_windows } est indisponible

journal.cli.host.windows.service.no.reason = windows n’a donné aucun motif.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = le Planificateur de tâches n’a renvoyé aucune instance d’exécution

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason } ; { $observation } ; l’appel RPC au Planificateur de tâches a pu modifier l’état ; une nouvelle vérification est nécessaire

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = le journal sélectionné diffère de celui de l’association d’installation enregistrée

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = arrêt anormal du service ; le nettoyage reste à vérifier

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = l’admission du processus de transfert du service est invalide

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = les champs de garde de l’installation du service diffèrent de l’association enregistrée

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = l’état de préparation du service n’indique aucune identité native exacte

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = l’état de préparation du service n’indique aucune admission du processus de transfert installé

journal.cli.host.windows.service.service.readiness.identity.changed = l’identité de l’état de préparation du service a changé

journal.cli.host.windows.service.service.run.exited.during.admission = l’exécution du service s’est terminée pendant son admission

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = l’instance planifiée du service ne correspond pas au processus de transfert admis

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = délai d’arrêt du service dépassé ; le nettoyage reste à vérifier

journal.cli.host.windows.service.service.task.changed.during.run.admission = la tâche planifiée du service a changé pendant l’admission de l’exécution

journal.cli.host.windows.service.service.task.changed.during.start = la tâche planifiée du service a changé pendant le démarrage

journal.cli.host.windows.service.service.task.changed.during.stop = la tâche planifiée du service a changé pendant l’arrêt

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = la tâche planifiée du service a changé pendant l’enregistrement de son état

journal.cli.host.windows.service.service.task.deletion.was.not.observed = la suppression de la tâche planifiée du service n’a pas été observée

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = la tâche planifiée du service diffère de l’association d’installation actuelle

journal.cli.host.windows.service.service.task.instance.changed.during.stop = l’instance de la tâche planifiée du service a changé pendant l’arrêt

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = l’instance de la tâche planifiée du service a changé pendant la conservation des handles natifs

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = la tâche planifiée du service est absente et le nettoyage de son processus de transfert reste impossible à vérifier

journal.cli.host.windows.service.service.task.is.not.installed = la tâche planifiée du service n’est pas installée

journal.cli.host.windows.service.stop.before.switching = arrête ton journal avant de basculer vers un autre dossier

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = Arrêt : le fonctionnement en arrière-plan de ton journal reprendra à ta prochaine ouverture de session.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = Arrêt : le fonctionnement en arrière-plan de ton journal reste désactivé jusqu’à ce que tu le démarres ou ouvres l’app journal.

journal.cli.host.windows.service.supervisor.readiness.not.ready = État de préparation du superviseur : pas prêt

journal.cli.host.windows.service.supervisor.readiness.ready = État de préparation du superviseur : prêt

journal.cli.host.windows.service.switch.config.unreadable = impossible de lire les paramètres de journal enregistrés : { $error }

journal.cli.host.windows.service.switch.folder.missing = ce dossier de journal n’existe pas

journal.cli.host.windows.service.switch.rollback.failed = impossible de confirmer quel dossier ton journal utilise ({ $error })

journal.cli.host.windows.service.switch.folder.unwritable = windows ne te laisse pas enregistrer de fichiers dans { $path }, donc un journal ne peut pas y fonctionner. tu es toujours sur ton journal dans { $current }. obtiens l’autorisation d’enregistrer des fichiers dans ce dossier, puis réessaie.

journal.cli.host.windows.service.switch.returned.not.started = le journal dans { $target } n’a pas démarré, donc tu es de retour sur celui dans { $previous }, mais il n’a pas démarré non plus. attends une minute, puis démarre ton journal.

journal.cli.host.windows.service.switch.returned.running = le journal dans { $target } n’a pas démarré, donc tu es de retour sur celui dans { $previous }, et il est en cours d’exécution.

journal.cli.host.windows.service.switch.returned.stopped = le journal dans { $target } n’a pas démarré, donc tu es de retour sur celui dans { $previous }. il est toujours arrêté, comme avant le basculement.

journal.cli.host.windows.service.switch.stayed = ton journal est toujours réglé sur { $target }. si tu veux revenir à { $previous }, attends quelques minutes, puis réessaie.

journal.cli.host.windows.service.switch.restart = le journal dans { $target } ne s’est pas encore arrêté. redémarre ton ordinateur avant de changer de dossier.

journal.cli.host.windows.service.switch.check.folder = impossible de confirmer le passage de { $previous } à { $target }. vérifie quel dossier tu veux utiliser, puis essaie de le sélectionner à nouveau. si tu n’y arrives pas, contacte l’assistance.
journal.cli.host.windows.service.switch.changed = les réglages du dossier de ton journal ont changé pendant le passage d’un dossier à l’autre. vérifie quel dossier tu veux utiliser avant de réessayer.

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot est indisponible

journal.cli.host.windows.service.task = Tâche planifiée : { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = délai de contrôle de la tâche planifiée dépassé avant le lancement

journal.cli.host.windows.service.task.control.exchange.failed = échec de l’échange de contrôle de la tâche planifiée : { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = échec de l’échange de contrôle de la tâche planifiée : canal du processus de travail fermé

journal.cli.host.windows.service.task.control.exchange.timed.out = délai de l’échange de contrôle de la tâche planifiée dépassé

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = l’entrée du contrôle de la tâche planifiée dépasse sa limite en octets

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = la sortie du contrôle de la tâche planifiée dépasse sa limite en octets

journal.cli.host.windows.service.task.control.spawn.failed = échec du lancement du contrôle de la tâche planifiée : { $error }

journal.cli.host.windows.service.task.control.stdio.missing = flux d’entrée-sortie standard du contrôle de la tâche planifiée absents

journal.cli.host.windows.service.task.control.worker.exited = le processus de travail du contrôle de la tâche planifiée s’est arrêté

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = l’opération sur la tâche planifiée a produit des éléments de preuve incohérents

journal.cli.host.windows.service.task.operation.returned.invalid.json = l’opération sur la tâche planifiée a renvoyé du { $literal_json } invalide

journal.cli.host.windows.service.task.profile.unconfirmed = impossible de confirmer le profil enregistré de la tâche planifiée du service

journal.cli.host.windows.service.task.request.is.not.a.json.object = la requête de tâche planifiée n’est pas un objet { $literal_json }

journal.cli.host.windows.service.task.xml.readback.missing = relecture manquante du XML de la tâche planifiée

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = la façade solstone.exe installée est indisponible

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = la tâche planifiée enregistrée n’a pas de définition lisible

journal.cli.host.windows.service.update.intent.record.is.invalid = l’enregistrement de l’intention de mise à jour est invalide

journal.cli.host.windows.service.windows.run.key.was.not.opened = la clé Run de { $literal_windows } n’a pas été ouverte

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = l’action du service windows contient du texte qui n’est pas en Unicode

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = l’action du service windows diffère de l’association complète enregistrée

journal.cli.host.windows.service.windows.service.binding.unavailable = association du service windows indisponible

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = la commande de reprise à l’ouverture de session { $literal_windows } dépasse la limite de la clé Run ou contient un chemin invalide

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = échec de l’action { $action } pour la reprise à l’ouverture de session { $literal_windows } (erreur { $literal_windows } { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = la relecture du registre pour la reprise à l’ouverture de session { $literal_windows } a donné une valeur différente

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = ton journal n’a pas signalé qu’il était prêt, donc son démarrage ne peut pas être confirmé. exécute "{ $command_solstone_journal_service } logs" pour savoir pourquoi

journal.cli.host.windows.service.your.journal.is.ready = ton journal est prêt

journal.cli.install.archive.binary = { $binary_name } manque dans l’archive

journal.cli.install.archive.digest = empreinte { $algorithm } incorrecte : { $expected } attendu, { $actual } obtenu

journal.cli.install.archive.download = échec du téléchargement : { $message }

journal.cli.install.archive.host = hôte de téléchargement refusé : { $host }

journal.cli.install.archive.origin = origine du téléchargement indisponible sur { $host } : { $message }

journal.cli.install.archive.path = l’élément de l’archive sort du dossier de destination : { $path }

journal.cli.install.archive.redirect = limite de redirections du téléchargement dépassée : { $limit }

journal.cli.install.archive.scheme = schéma de téléchargement refusé pour { $host } : { $scheme }

journal.cli.install.archive.size = { $quantity ->
    [one] taille du téléchargement incorrecte : { $expected } octet attendu, { $actual } reçu
    [many] taille du téléchargement incorrecte : { $expected } octets attendus, { $actual } reçus
   *[other] taille du téléchargement incorrecte : { $expected } octets attendus, { $actual } reçus
}

journal.cli.install.archive.userinfo = l’autorité de l’URL de téléchargement doit être dépourvue du champ userinfo : { $authority }

journal.cli.install.backend.metal = le moteur doit être "metal" s’il est indiqué

journal.cli.install.backend.unavailable = le moteur local demandé est indisponible sur cette plateforme

journal.cli.install.component.packaged = défaut de construction : ce composant est livré dans le paquet. Réessayer ne résoudra rien

journal.cli.install.component.unfetched = défaut de construction : cette version ne télécharge pas ce composant. Réessayer ne résoudra rien

journal.cli.install.coreml.asset.digest = empreinte de la ressource parakeet { $coreml } incorrecte pour { $file } : { $expected } attendu, { $found } trouvé

journal.cli.install.coreml.asset.incomplete = la ressource du modèle vocal est incomplète

journal.cli.install.coreml.asset.missing = ressource parakeet { $coreml } manquante : { $file } ; installe-la avec : { $install_command }

journal.cli.install.coreml.asset.read = échec de la lecture de { $file } : { $error }

journal.cli.install.coreml.asset.size = taille de la ressource parakeet { $coreml } incorrecte pour { $file } : { $expected } attendu, { $found } trouvé

journal.cli.install.coreml.attempt.changed = la tentative d’installation de la reconnaissance vocale a changé.

journal.cli.install.coreml.cache.directory = le répertoire de cache du fichier témoin parakeet { $coreml } ({ $installed }) diffère du répertoire configuré ({ $configured })

journal.cli.install.coreml.catalog.conflict = les lignes du catalogue { $artifact } indiquent des versions contradictoires

journal.cli.install.coreml.catalog.empty = aucune ligne trouvée dans le catalogue pour { $artifact }

journal.cli.install.coreml.catalog.mismatch = version du catalogue parakeet { $coreml } incorrecte : { $found } trouvé, { $expected } attendu

journal.cli.install.coreml.platform = parakeet { $coreml } est pris en charge uniquement sur { $host } et pas sur { $os_name }/{ $arch }

journal.cli.install.coreml.publication.lock = impossible d’acquérir le verrou de publication : { $error }

journal.cli.install.coreml.publish.restore = { $error } ; échec de la restauration : { $restore }

journal.cli.install.coreml.sentinel.not.ready = fichier témoin de parakeet { $coreml } indisponible : { $path } ; installe-le avec : { $install_command }

journal.cli.install.coreml.sentinel.removed = le fichier témoin en place a été retiré avant la publication

journal.cli.install.cuda.integrity = échec du contrôle d’intégrité de l’environnement d’exécution cuda

journal.cli.install.disk.insufficient = espace insuffisant pour terminer le téléchargement du modèle

journal.cli.install.fingerprint.artifact = { $field } manque

journal.cli.install.fingerprint.backend = moteur manquant

journal.cli.install.fingerprint.missing = empreinte manquante de la tentative

journal.cli.install.fingerprint.runtime = clé manquante de l’artefact d’exécution

journal.cli.install.fit.artifact.local = artefacts du fournisseur local

journal.cli.install.fit.artifact.parakeet = modèle vocal parakeet.cpp

journal.cli.install.fit.artifact.rfdetr = artefacts de rf-detr.cpp

journal.cli.install.fit.check.disk = disque

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = plateforme

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = espace disque insuffisant ({ $requirement } : { $required } Go requis, { $available } Go libres)

journal.cli.install.fit.disk.insufficient.named = espace disque insuffisant ({ $requirement } : { $required } Go requis, { $available } Go libres) : { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = espace disque insuffisant ({ $requirement } : { $required } Go requis, { $available } Go libres) : { $known } ; taille de téléchargement inconnue pour { $unknown }

journal.cli.install.fit.disk.insufficient.unknown = espace disque insuffisant ({ $requirement } : { $required } Go requis, { $available } Go libres) ; taille de téléchargement inconnue pour { $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = archive tar de llama-server pour CUDA

journal.cli.install.fit.disk.item.gguf.model = modèle GGUF

journal.cli.install.fit.disk.item.llama.tarball = archive tar de llama-server

journal.cli.install.fit.disk.item.mlx.model = modèle MLX

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = modèle GGUF de parakeet

journal.cli.install.fit.disk.item.rfdetr.cli = binaire CLI de rf-detr

journal.cli.install.fit.disk.item.rfdetr.model = modèle GGUF de rf-detr

journal.cli.install.fit.disk.ok = { $available } Go libres ({ $required } Go requis : { $requirement })

journal.cli.install.fit.disk.ok.unknown = { $available } Go libres ; { $required } Go requis ({ $requirement }) ; taille de téléchargement inconnue pour { $unknown }

journal.cli.install.fit.disk.overflow = dépassement lors du calcul de l’espace disque libre

journal.cli.install.fit.disk.requirement.bundled = installation des ressources fournies

journal.cli.install.fit.disk.requirement.downloads = téléchargements connus

journal.cli.install.fit.disk.unavailable = impossible de vérifier l’espace disque libre dans { $path } : { $error }

journal.cli.install.fit.disk.unavailable.unknown = impossible de vérifier l’espace disque libre dans { $path } : { $error } ; taille de téléchargement inconnue pour { $unknown }

journal.cli.install.fit.disk.unsupported = la vérification de l’espace disque n’est pas prise en charge sur cette plateforme

journal.cli.install.fit.gpu.cuda.memory.unknown = moteur retenu : { $backend } : { $reason } ; mémoire GPU inconnue

journal.cli.install.fit.gpu.cuda.ok = moteur CUDA sélectionné : { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = moteur CUDA sélectionné : { $reason } ; sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.install.fit.gpu.cuda.ok.unified = moteur CUDA sélectionné : { $reason } ; la mémoire de palier du GPU utilise MemAvailable du système

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = moteur CUDA sélectionné : { $reason } ; la mémoire de palier du GPU utilise MemAvailable du système. Sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.install.fit.gpu.cuda.probe.unavailable = vérification du GPU NVIDIA indisponible ; moteur retenu : { $backend } : { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = le GPU { $name } dispose de { $available } Go. Les modèles locaux fournis exigent au moins 6 Go. Moteur retenu : { $backend } : { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = le GPU { $name } dispose de { $available } Go. Les modèles locaux fournis exigent au moins 6 Go. Moteur retenu : { $backend } : { $reason }. Sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.install.fit.gpu.vulkan.eligible = GPU Vulkan sélectionné : { $name } ; moteur retenu : { $backend } : { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = GPU Vulkan sélectionné : { $name } ; moteur retenu : { $backend } : { $reason }. Sur cet ordinateur, un modèle s’exécute sur ton GPU et la transcription s’exécute sur ton CPU

journal.cli.install.fit.gpu.vulkan.memory.unknown = impossible de lire la mémoire GPU ; moteur retenu : { $backend } : { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = aucun GPU Vulkan matériel sélectionné ; moteur retenu : { $backend } : { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = la vérification du GPU Vulkan n’a pas abouti ; moteur retenu : { $backend } : { $reason }

journal.cli.install.fit.header = compatibilité de { $artifact } : { $overall }

journal.cli.install.fit.platform.embedded.blocked = l’app journal ne fournit pas cet environnement d’exécution local

journal.cli.install.fit.platform.embedded.ok = l’app journal inclut l’environnement d’exécution local

journal.cli.install.fit.platform.llama.blocked = Aucun artefact épinglé de llama-server pour la plateforme { $key }

journal.cli.install.fit.platform.llama.ok = l’artefact épinglé de llama-server est disponible pour { $key }

journal.cli.install.fit.platform.mlx.blocked = MLX exige macos sur Apple silicon ; plateforme actuelle : { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = l’environnement d’exécution MLX est fourni avec le journal

journal.cli.install.fit.platform.parakeet.ok = le modèle vocal épinglé de parakeet.cpp est disponible pour { $key }

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp exige darwin/arm64, linux/x86_64 ou linux/arm64 ; plateforme actuelle : { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = les artefacts épinglés de rf-detr.cpp sont disponibles pour { $key }

journal.cli.install.fit.platform.rfdetr.windows.ok = la charge utile signée du paquet rf-detr.cpp est prise en charge sur { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.blocked = llama-server exige une architecture windows prise en charge ; plateforme actuelle : { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = la charge utile signée du paquet llama-server est prise en charge sur windows/{ $arch }

journal.cli.install.fit.ram.insufficient = mémoire vive insuffisante pour { $model } ({ $required } Go requis, { $available } Go disponibles)

journal.cli.install.fit.ram.ok = les { $available } Go de mémoire disponibles couvrent les { $required } Go requis pour { $model }

journal.cli.install.fit.ram.unknown = impossible de vérifier la mémoire disponible pour { $model }

journal.cli.install.fit.row = [{ $severity }] { $name } : { $detail }

journal.cli.install.fit.severity.blocked = bloqué

journal.cli.install.fit.severity.ok = ok

journal.cli.install.fit.severity.unknown = inconnu

journal.cli.install.fit.severity.warning = avertissement

journal.cli.install.hardware.apple.memory = la réflexion locale nécessite au moins { $minimum } de mémoire

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
    [one] { $vram } locale à l’appareil sous le minimum de { $minimum } : { $available_bytes } octet
    [many] { $vram } locale à l’appareil sous le minimum de { $minimum } : { $available_bytes } d’octets
   *[other] { $vram } locale à l’appareil sous le minimum de { $minimum } : { $available_bytes } octets
}

journal.cli.install.hardware.memory.unknown = la vérification { $vulkan } n’a pas indiqué la mémoire

journal.cli.install.hardware.no.hardware = aucun GPU matériel { $vulkan } trouvé

journal.cli.install.hardware.probe.required = vérification d’un GPU { $vulkan } obligatoire sous Windows

journal.cli.install.lease.held = le verrou d’installation de { $provider } est pris

journal.cli.install.lease.regular = le verrou d’installation n’est pas un fichier ordinaire

journal.cli.install.member.cuda.arch = architecture cuda { $arch } non prise en charge

journal.cli.install.member.cuda.arch.key = clé d’architecture cuda { $artifact_key } non prise en charge

journal.cli.install.member.cuda.missing = composant cuda requis absent : { $name }

journal.cli.install.member.cuda.regular = le composant cuda requis n’est pas un fichier ordinaire : { $name }

journal.cli.install.member.link.broken = lien brisé dans la chaîne de { $name }

journal.cli.install.member.link.cycle = boucle de liens détectée pour { $name }

journal.cli.install.member.link.missing = élément de lien requis absent : { $name }

journal.cli.install.member.link.read = impossible de lire le lien { $name } : { $error }

journal.cli.install.member.link.regular = le lien { $name } ne désigne pas un fichier ordinaire

journal.cli.install.member.link.target = cible du lien { $name } incorrecte : { $target } attendu, { $found } trouvé

journal.cli.install.member.link.type = l’élément de lien requis n’est pas un lien symbolique : { $name }

journal.cli.install.member.link.unreadable = impossible de lire un lien de la chaîne de { $name }

journal.cli.install.member.regular.missing = fichier ordinaire requis absent : { $name }

journal.cli.install.member.regular.type = l’élément requis n’est pas un fichier ordinaire : { $name }

journal.cli.install.metal.platform = l’inférence locale { $metal } n’est pas prise en charge sur { $key }

journal.cli.install.mlx.digest.read = échec de { $function } pour { $file } : { $error }

journal.cli.install.mlx.directory.explicit = le répertoire du modèle { $mlx } indiqué n’existe pas : { $path }

journal.cli.install.mlx.directory.invalid = le chemin du modèle n’est pas un répertoire : { $path }

journal.cli.install.mlx.directory.override = { $env } n’existe pas : { $path }

journal.cli.install.mlx.directory.read = impossible de lire le répertoire du modèle : { $error }

journal.cli.install.mlx.directory.unset = { $env } n’est pas défini ou ne désigne pas un répertoire

journal.cli.install.mlx.entry.read = échec de la lecture de l’entrée : { $error }

journal.cli.install.mlx.file.digest = empreinte sha256 incorrecte pour { $file } : { $expected } attendu, { $actual } obtenu

journal.cli.install.mlx.file.missing = fichier requis manquant : { $file }

journal.cli.install.mlx.file.regular = pas un fichier ordinaire : { $file }

journal.cli.install.mlx.file.size = taille incorrecte pour { $file } : { $expected } attendu, { $actual } obtenu

journal.cli.install.mlx.helper.explicit = le programme auxiliaire { $mlx } indiqué est invalide ou { $library } manque : { $path }

journal.cli.install.mlx.helper.invalid = binaire du programme auxiliaire invalide : { $path }

journal.cli.install.mlx.helper.missing = exécutable { $helper } avec paquet de ressources { $library } introuvable

journal.cli.install.mlx.helper.override = { $env } est invalide ou { $library } manque : { $path }

journal.cli.install.mlx.input.extra = entrée de modèle supplémentaire non vérifiée : { $file }

journal.cli.install.mlx.metadata.read = impossible de lire les métadonnées de { $file } : { $error }

journal.cli.install.mlx.override.failed = échec de la vérification de la valeur de remplacement { $mlx }

journal.cli.install.mlx.pins.empty = liste des versions épinglées vide

journal.cli.install.mlx.pins.missing = aucune version épinglée fournie

journal.cli.install.mlx.platform = { $mlx } exige { $os }

journal.cli.install.mlx.type.read = impossible de déterminer le type de fichier : { $error }

journal.cli.install.pdfium.windows.executable.location = l’exécutable du journal en cours d’exécution n’est pas dans le répertoire bin du paquet : { $path }

journal.cli.install.pdfium.windows.executable.parent = l’exécutable du journal en cours d’exécution n’a pas de répertoire parent : { $path }

journal.cli.install.pdfium.windows.executable.read = impossible de déterminer l’exécutable du journal en cours d’exécution : { $error }

journal.cli.install.pdfium.windows.package.root = le répertoire bin n’a pas de racine de paquet : { $path }

journal.cli.install.pdfium.windows.payload.refuses = la charge utile signée de l’app PDF refuse { $member } : { $error }

journal.cli.install.pdfium.windows.payload.verify = impossible de vérifier la charge utile signée de l’app PDF : { $error }

journal.cli.install.pdfium.windows.runtime = la vérification du paquet PDF pour Windows exige un environnement d’exécution Windows

journal.cli.install.pin.missing = aucune version épinglée pour { $key }

journal.cli.install.registry.artifact.ambiguous = le catalogue contient plusieurs artefacts { $unit } correspondants

journal.cli.install.registry.artifact.missing = le catalogue ne contient aucun artefact { $unit } correspondant

journal.cli.install.registry.platform = aucune correspondance de plateforme dans le catalogue pour { $key }

journal.cli.install.rfdetr.asset.missing = ressource rf-detr manquante : { $label }

journal.cli.install.rfdetr.binary.missing = L’archive extraite ne contenait pas { $binary }

journal.cli.install.rfdetr.bundled.missing = ressource rf-detr fournie manquante : { $filename } ; réinstalle le paquet du journal

journal.cli.install.rfdetr.contract.missing = contrat de livraison rf-detr compilé manquant

journal.cli.install.rfdetr.contract.slot = l’emplacement { $actual } du contrat de livraison rf-detr compilé ne correspond pas à { $expected }

journal.cli.install.rfdetr.member.mismatch = le binaire rf-detr { $actual } dans l’archive ne correspond pas à { $expected }

journal.cli.install.rfdetr.member.outside = le binaire rf-detr était hors de la racine d’extraction : { $error }

journal.cli.install.rfdetr.probe.failed = échec de la vérification du moteur rf-detr : { $result }

journal.cli.install.rfdetr.sha256.mismatch = empreinte sha256 incorrecte pour { $label }

journal.cli.install.rfdetr.sidecar.invalid = fichier annexe rf-detr invalide : { $path } : { $error }

journal.cli.install.rfdetr.sidecar.mismatch = le fichier annexe rf-detr ne correspond pas aux artefacts épinglés

journal.cli.install.rfdetr.sidecar.missing = fichier annexe rf-detr manquant : { $path }

journal.cli.install.rfdetr.size.mismatch = taille incorrecte pour { $label } : { $expected } attendu, { $actual } obtenu

journal.cli.install.rfdetr.windows.detect.failed = échec de rfdetr-cli detect

journal.cli.install.rfdetr.windows.executable.location = l’exécutable du journal en cours d’exécution n’est pas dans le répertoire bin du paquet : { $path }

journal.cli.install.rfdetr.windows.executable.parent = l’exécutable du journal en cours d’exécution n’a pas de répertoire parent

journal.cli.install.rfdetr.windows.executable.read = impossible de déterminer l’exécutable du journal en cours d’exécution : { $error }

journal.cli.install.rfdetr.windows.package.root = le répertoire bin n’a pas de racine de paquet

journal.cli.install.rfdetr.windows.result.limit = le résultat de RF-DETR a dépassé sa limite en octets

journal.cli.install.rfdetr.windows.runtime = la vérification du paquet RF-DETR pour Windows exige un environnement d’exécution Windows

journal.cli.install.rfdetr.windows.verify.failed = échec de la vérification du paquet RF-DETR pour Windows : { $error }

journal.cli.install.runtime.unavailable = l’app journal ne fournit pas cet environnement d’exécution local

journal.cli.install.speech.platform = { $program } n’est pas pris en charge sur { $os_name }/{ $arch }

journal.cli.install.staging.binary.parent = le binaire n’a pas de répertoire parent

journal.cli.install.staging.bundle.occupied = la destination du paquet existe déjà : { $path }

journal.cli.install.staging.target.name = la cible n’a pas de nom de fichier

journal.cli.install.staging.target.parent = la cible n’a pas de répertoire parent

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = conflit d’état de l’installation : autre tentative pendant une installation en cours

journal.cli.install.status.conflict.illegal.install.status.transition = conflit d’état de l’installation : transition d’état interdite

journal.cli.install.status.conflict.install.attempt.id.changed = conflit d’état de l’installation : l’identifiant de la tentative a changé

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = conflit d’état de l’installation : la tentative n’est plus en cours

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = conflit d’état de l’installation : seule une installation en cours peut progresser

journal.cli.install.status.conflict.install.target.fingerprint.changed = conflit d’état de l’installation : l’empreinte de la cible a changé

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = conflit d’état de l’installation : l’identifiant de la tentative interrompue ne correspond pas

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = conflit d’état de l’installation : l’empreinte de la cible interrompue ne correspond pas

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = conflit d’état de l’installation : la nouvelle tentative en cours a réutilisé un identifiant

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = conflit d’état de l’installation : un identifiant de tentative est requis hors de l’état d’inactivité

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = conflit d’état de l’installation : seules les installations en cours peuvent être interrompues

journal.cli.install.status.conflict.stale.install.status.revision = conflit d’état de l’installation : révision de l’état périmée

journal.cli.install.status.interrupted = le téléchargement a été interrompu

journal.cli.install.status.lock = erreur du verrou d’état : { $error }

journal.cli.install.status.malformed.file = état de l’installation mal formé : { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = état de l’installation mal formé : la tentative doit commencer à l’état en cours

journal.cli.install.status.malformed.invalid.provider = état de l’installation mal formé : état invalide pour { $provider }

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = état de l’installation mal formé : owner doit être un objet ou null

journal.cli.install.status.malformed.providers = état de l’installation mal formé : l’état d’installation du fournisseur doit figurer dans : [{ $listed }]

journal.cli.install.status.malformed.state = état de l’installation mal formé : état inconnu : { $state }

journal.cli.install.terminal.write = échec de l’installation native et de l’écriture de son état

journal.cli.install.windows.digest.absent = le manifeste de la charge utile signée ne déclare pas d’empreinte pour { $path }

journal.cli.install.windows.executable.location = l’exécutable du journal en cours d’exécution n’est pas dans le répertoire bin du paquet : { $path }

journal.cli.install.windows.executable.parent = l’exécutable du journal en cours d’exécution n’a pas de répertoire parent

journal.cli.install.windows.executable.read = impossible de déterminer l’exécutable du journal en cours d’exécution : { $error }

journal.cli.install.windows.package.root = le répertoire bin n’a pas de racine de paquet

journal.cli.install.windows.package.runtime = la vérification du paquet Windows de réflexion locale exige un environnement d’exécution Windows

journal.cli.install.windows.payload.bytes = bytes{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = case-collision{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = digest{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = empty{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = manifest{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = missing{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = missing-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = not-regular{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = reparse-or-symlink{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = schema{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = signature{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = source-commit{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = target{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = unexpected-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = unsafe-path{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = unsorted-or-duplicate{ $line_break }  { $detail }

journal.cli.install.windows.platform = plateforme Windows non prise en charge : { $key }

journal.cli.install.windows.target.different = la cible de la charge utile signée diffère de { $key }

journal.cli.install.windows.target.unsupported = la cible de la charge utile signée n’est pas prise en charge

journal.cli.path.create = impossible de créer le répertoire du journal ({ $source }) : { $path } : { $error }

journal.cli.path.home = échec de journal-path : impossible de déterminer le répertoire personnel

journal.cli.path.utf8 = échec de journal-path : configuration non conforme à { $encoding }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }appliquer { $val_everyday } ou { $val_everything } (inclut les tuiles lorsqu'elles sont disponibles){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }autoriser la lecture des fichiers de tuiles et la proposition de tuiles (désactivé sauf si tu passes { $flag_preset } ou { $opt_tiles } ; chaque { $sub_set } remplace les autorisations existantes){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }désactiver les tuiles avec { $flag_preset } ou { $flag_category } (utilise { $sub_clear } pour retirer toutes les autorisations){ $line_break }

journal.cli.host.mcp.permission.set.tiles.only = autorisation de tuiles { $literal_mcp } définie pour la connexion { $connection }.

journal.cli.host.mcp.permission.tiles.on = Tuiles : activées (lire et proposer)

journal.cli.host.mcp.permission.tiles.off = Tuiles : désactivées

journal.cli.host.mcp.permission.tiles.unreadable = Tuiles : illisibles (traitées comme désactivées)

journal.cli.host.mcp.permission.list.tiles.on = tuiles : activées

journal.cli.host.mcp.permission.list.tiles.off = tuiles : désactivées

journal.cli.host.mcp.permission.list.tiles.unreadable = tuiles : illisibles

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }tuiles : activées (lire et proposer)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }tuiles : illisibles

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set } : les autorisations de tuiles ne sont pas compilées dans cette version

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set } : choisis un préréglage parmi { $values }

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set } : { $flag_preset } ne peut pas être combiné avec { $flag_category } ou { $flag_places_precision }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set } : { $flag_facet } exige { $flag_preset } ou au moins un { $flag_category }

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command } : erreur : { $flag_tiles } et { $flag_no_tiles } ne peuvent pas être combinés

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command } : erreur : { $flag_no_tiles } exige { $flag_preset } ou au moins un { $flag_category } ; utilise { $sub_clear } pour retirer toutes les autorisations

journal.cli.host.parser.mcp.permission.set.choice.required = { $command } : erreur : indique { $flag_preset }, au moins un { $flag_category } ou { $flag_tiles }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command } : erreur : argument attendu après { $flag }

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command } : erreur : le préréglage doit être non vide et en { $term } valide

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command } : erreur : { $flag } ne peut être indiqué qu'une fois
journal.cli.doctor.task.pace.retry.wait = la réflexion a échoué plusieurs fois. ton journal attend quelques minutes avant de réessayer.
