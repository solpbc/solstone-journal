journal.window.entities.accessible.label.dismiss = fermer

journal.window.entities.accessible.name.close = fermer

journal.window.entities.accessible.name.entity.folders = dossiers d’entités

journal.window.entities.accessible.name.search.detected.entities = chercher parmi les entités détectées

journal.window.entities.accessible.name.search.entities = chercher des entités

journal.window.entities.accessible.name.search.entity.cards = chercher des fiches d’entités

journal.window.entities.accessible.name.sort.entities = trier les entités

journal.window.entities.button.detail.reattach = ajouter à nouveau

journal.window.entities.button.label.attach.to.facet = associer à une facette

journal.window.entities.button.label.cancel = annuler

journal.window.entities.button.label.detach = exclure

journal.window.entities.button.label.hide = masquer

journal.window.entities.button.label.next = suivant

journal.window.entities.button.label.previous = précédent

journal.window.entities.button.label.save.changes = enregistrer les modifications

journal.window.entities.column.heading.description = description

journal.window.entities.column.heading.name = nom

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
        [one] { $shown } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } à l’écran. voir plus
        [many] { $shown } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } à l’écran. voir plus
       *[other] { $shown } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } à l’écran. voir plus
    }

journal.window.entities.connections.row.attendance = { $total_quantity ->
        [one] { $total } évènement en commun · { $day }
        [many] { $total } d’évènements en commun · { $day }
       *[other] { $total } évènements en commun · { $day }
    }

journal.window.entities.connections.row.direct = { $total_quantity ->
        [one] { $total } entrée · { $day }
        [many] { $total } d’entrées · { $day }
        *[other] { $total } entrées · { $day }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
        [one] { $direct } avec des éléments de preuve directs · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } d’après les évènements en commun uniquement
        [many] { $direct } avec des éléments de preuve directs · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } d’après les évènements en commun uniquement
       *[other] { $direct } avec des éléments de preuve directs · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } d’après les évènements en commun uniquement
    }

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
        [one] { $direct } avec des éléments de preuve directs · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } d’après les évènements en commun uniquement · { $calendar_quantity ->
            [one] { $calendar }
            [many] { $calendar }
           *[other] { $calendar }
        } d’après ton calendrier uniquement
        [many] { $direct } avec des éléments de preuve directs · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } d’après les évènements en commun uniquement · { $calendar_quantity ->
            [one] { $calendar }
            [many] { $calendar }
           *[other] { $calendar }
        } d’après ton calendrier uniquement
       *[other] { $direct } avec des éléments de preuve directs · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } d’après les évènements en commun uniquement · { $calendar_quantity ->
            [one] { $calendar }
            [many] { $calendar }
           *[other] { $calendar }
        } d’après ton calendrier uniquement
    }

journal.window.entities.connections.you.calendar.latest = uniquement dans ton calendrier · date la plus récente : { $day }

journal.window.entities.copy.cards.empty = pas encore d’entité dans cette facette. marque d’une étoile plus bas celles à garder, ou ajoutes-en une toi-même.

journal.window.entities.copy.conn.ambiguous = peut correspondre à plusieurs entités.

journal.window.entities.copy.conn.calendar.only = calendrier uniquement

journal.window.entities.copy.conn.empty = aucun lien pour l’instant. un lien apparaît quand cette entité figure avec quelqu’un ou quelque chose d’autre.

journal.window.entities.copy.conn.events.only = évènements uniquement

journal.window.entities.copy.conn.evidence.caption = entrées à l’origine de ce lien : éléments de preuve, pas une conclusion

journal.window.entities.copy.conn.evidence.failed = impossible de charger ces entrées. réessaie.

journal.window.entities.copy.conn.evidence.more = { $slot1 } sur { $slot2 } à l’écran. voir plus

journal.window.entities.copy.conn.evidence.view.entity = voir l’entité →

journal.window.entities.copy.conn.horizon = les liens de présence au même endroit ne remontent qu’au { $slot1 }. les { $slot2 } jours précédents restent dans ton journal, mais leurs liens ne sont pas encore établis.

journal.window.entities.copy.conn.horizon.one = les liens de présence au même endroit ne remontent qu’au { $slot1 }. un jour antérieur reste dans ton journal, mais ses liens ne sont pas encore établis.

journal.window.entities.copy.conn.index.action = vérifier l’état du système →

journal.window.entities.copy.conn.index.status.action = vérifier l’état du journal →

journal.window.entities.copy.conn.index.unavailable = les liens sont indisponibles pour l’instant.

journal.window.entities.copy.conn.kind.chip.words.mentioned = mentions

journal.window.entities.copy.conn.kind.words.attended.with = évènements

journal.window.entities.copy.conn.kind.words.co.present = présence au même endroit

journal.window.entities.copy.conn.kind.words.created = création

journal.window.entities.copy.conn.kind.words.family.of = famille

journal.window.entities.copy.conn.kind.words.knows = connaît

journal.window.entities.copy.conn.kind.words.mentioned = mention

journal.window.entities.copy.conn.kind.words.messaged.with = échange de messages

journal.window.entities.copy.conn.kind.words.other = lien

journal.window.entities.copy.conn.kind.words.party.of = figure comme partie

journal.window.entities.copy.conn.kind.words.reports.to = relève de

journal.window.entities.copy.conn.kind.words.scheduled.with = rendez-vous prévu

journal.window.entities.copy.conn.kind.words.spoke.with = conversation

journal.window.entities.copy.conn.kind.words.uses = utilise

journal.window.entities.copy.conn.kind.words.works.at = travaille chez

journal.window.entities.copy.conn.kind.words.works.with = travaille avec

journal.window.entities.copy.conn.label.fallbacks.co.present = temps passé au même endroit

journal.window.entities.copy.conn.label.fallbacks.mentioned = mention dans une conversation

journal.window.entities.copy.conn.label.fallbacks.spoke.with = une conversation

journal.window.entities.copy.conn.load.failed = impossible de charger les liens. réessaie.

journal.window.entities.copy.conn.row.meta = { $slot1 } moments · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = { $slot1 } évènements en commun · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 moment · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = 1 évènement en commun · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = évènements du calendrier

journal.window.entities.copy.conn.source.words.co.presence = moments partagés

journal.window.entities.copy.conn.source.words.document = documents

journal.window.entities.copy.conn.source.words.event.legacy = anciens évènements du calendrier

journal.window.entities.copy.conn.source.words.mention = conversation

journal.window.entities.copy.conn.source.words.messaging = messages

journal.window.entities.copy.conn.source.words.participation = éléments d’activité

journal.window.entities.copy.conn.source.words.speaker = conversation

journal.window.entities.copy.conn.summary = éléments de preuve directs : { $slot1 } · évènements communs seulement : { $slot2 }

journal.window.entities.copy.conn.summary.calendar = { $slot1 } d’après ton calendrier uniquement

journal.window.entities.copy.conn.with.you.eyebrow = avec toi

journal.window.entities.copy.conn.with.you.failed = impossible de vérifier ton historique avec cette entité pour l’instant.

journal.window.entities.copy.conn.with.you.toggle = voir les entrées ›

journal.window.entities.copy.detach.confirm = garder { $slot1 } hors de { $slot2 } ? l’entité reste dans ton journal et tu peux l’ajouter à nouveau à tout moment.

journal.window.entities.copy.detach.done = désormais hors de { $slot1 }. { $slot2 } est toujours dans ton journal.

journal.window.entities.copy.detach.find.action = retrouver dans ton journal →

journal.window.entities.copy.detach.reattach.action = ajouter à nouveau →

journal.window.entities.copy.detected.all.hidden = tout ce qui a été détecté ici récemment est masqué.

journal.window.entities.copy.detected.empty = rien ici pour l’instant. des personnes, des lieux et des choses apparaîtront à mesure que tu ajoutes à ton journal.

journal.window.entities.copy.detected.hidden.badge = masqué

journal.window.entities.copy.detected.hidden.count = { $slot1 } noms masqués dans { $slot2 }

journal.window.entities.copy.detected.hidden.count.one = 1 nom masqué dans { $slot1 }

journal.window.entities.copy.detected.hidden.heading = masqués dans { $slot1 }

journal.window.entities.copy.detected.hidden.last = dernière détection le { $slot1 }

journal.window.entities.copy.detected.hidden.lede = un nom masqué reste dans ton journal et reste masqué chaque fois qu’il réapparaît. les détections de ce nom ici sont exclues de la recherche, les agents connectés n’y ont pas accès et ton journal n’ajoutera pas ce nom à cette facette.

journal.window.entities.copy.detected.hidden.show = afficher les entités masquées

journal.window.entities.copy.detected.hidden.stop.show = ne plus afficher les entités masquées

journal.window.entities.copy.detected.hide.action = masquer { $slot1 } dans { $slot2 }

journal.window.entities.copy.detected.hide.done = nom masqué dans { $slot2 } : { $slot1 }.

journal.window.entities.copy.detected.hide.done.detail = ce nom reste masqué, chaque fois qu’il réapparaît.

journal.window.entities.copy.detected.hide.failed = impossible de masquer { $slot1 }. rien n’a changé.

journal.window.entities.copy.detected.hide.no.search = la recherche et les agents connectés peuvent encore trouver les détections de ce nom dans cette facette.

journal.window.entities.copy.detected.hide.try.again = réessayer

journal.window.entities.copy.detected.still.hidden = { $slot1 } correspond toujours à { $slot2 }, une entité masquée.

journal.window.entities.copy.detected.still.hidden.open = ouvrir { $slot1 }

journal.window.entities.copy.detected.unhide = afficher à nouveau

journal.window.entities.copy.detected.unhide.failed = impossible d’afficher à nouveau { $slot1 }. rien n’a changé.

journal.window.entities.copy.detected.unreadable = impossible d’afficher les détections. ton journal n’a pas pu lire quels noms tu as masqués dans cette facette.

journal.window.entities.copy.faces.busy = ton journal traite déjà des données de visages, donc rien n’a changé.

journal.window.entities.copy.faces.change = changer la photo de profil

journal.window.entities.copy.faces.changed = la situation a changé depuis le chargement de la page. rien n’a été annulé.

journal.window.entities.copy.faces.chosen.alt = photo de profil de { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = tu as choisi cette photo de profil pour { $slot1 }.

journal.window.entities.copy.faces.disabled = les suggestions de photos de profil sont désactivées. rien n’a changé.

journal.window.entities.copy.faces.dismissed.lede = tu n’as choisi aucune photo pour { $slot1 }. d’autres visages qui pourraient être celui de { $slot2 } peuvent apparaître ici.

journal.window.entities.copy.faces.done.chosen = photo de profil enregistrée pour { $slot1 }.

journal.window.entities.copy.faces.done.dismissed = aucune photo de profil pour { $slot1 }.

journal.window.entities.copy.faces.done.rejected = d’accord, ce visage n’est pas celui de { $slot1 }.

journal.window.entities.copy.faces.face.alt = un visage vu en réunion le { $slot1 } qui pourrait être celui de { $slot2 }

journal.window.entities.copy.faces.facet.hint = choisir une photo de profil pour { $slot1 }

journal.window.entities.copy.faces.failed = l’enregistrement a échoué.

journal.window.entities.copy.faces.from.day = lors d’une réunion le { $slot1 }

journal.window.entities.copy.faces.gone = ce visage n’est plus disponible.

journal.window.entities.copy.faces.heading = photo de profil

journal.window.entities.copy.faces.load.failed = impossible de charger ces visages.

journal.window.entities.copy.faces.merge.reason = des visages vus en réunion suggèrent qu’il pourrait s’agir de la même personne.

journal.window.entities.copy.faces.none = aucun de ces visages

journal.window.entities.copy.faces.not.them = ce n’est pas { $slot1 }

journal.window.entities.copy.faces.possible.lede = ces visages vus en réunion pourraient correspondre à { $slot1 }. aucun n’est utilisé sans ton choix.

journal.window.entities.copy.faces.possible.title = choisir une photo de profil pour { $slot1 }

journal.window.entities.copy.faces.refresh = actualiser

journal.window.entities.copy.faces.remove = ne pas utiliser de photo de profil

journal.window.entities.copy.faces.retry = réessayer

journal.window.entities.copy.faces.see.others = en choisir une autre

journal.window.entities.copy.faces.settings.link = les activer dans les paramètres

journal.window.entities.copy.faces.show.again = annuler

journal.window.entities.copy.faces.source.anchored = à côté du nom de la personne

journal.window.entities.copy.faces.source.box = dans sa tuile vidéo

journal.window.entities.copy.faces.stale = la situation a changé depuis le chargement de la page. rien n’a été enregistré.

journal.window.entities.copy.faces.suggested.badge = suggestion

journal.window.entities.copy.faces.suggested.lede = ton journal a choisi ce visage dans tes enregistrements de réunions. c’est une suggestion tant que tu ne l’as pas validée.

journal.window.entities.copy.faces.suggested.lede.photos = ton journal a choisi cette photo de profil dans tes réunions. c’est une suggestion tant que tu ne l’as pas validée.

journal.window.entities.copy.faces.suggested.title = est-ce { $slot1 } ?

journal.window.entities.copy.faces.unconfirmed.alt = un visage de réunion qui pourrait être celui de { $slot1 }, sans confirmation

journal.window.entities.copy.faces.unconfirmed.badge = sans confirmation

journal.window.entities.copy.faces.undo = annuler

journal.window.entities.copy.faces.undone = annulation terminée.

journal.window.entities.copy.faces.use = utiliser cette photo de profil

journal.window.entities.copy.faces.yes = oui, utiliser cette photo de profil

journal.window.entities.copy.grid.clear.range = effacer la période

journal.window.entities.copy.grid.day.one = jour

journal.window.entities.copy.grid.day.other = jours

journal.window.entities.copy.grid.default.day = jour le plus récent : { $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } { $slot2 } sur { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = afficher les { $slot1 } { $slot2 }

journal.window.entities.copy.grid.title = notes au fil du temps

journal.window.entities.copy.grid.unit.none = rien pour l’instant

journal.window.entities.copy.grid.unit.one = note

journal.window.entities.copy.grid.unit.other = notes

journal.window.entities.copy.hide.pane.help = cela déplace cette entité dans les entités masquées, où tu peux l’afficher à nouveau. les notes enregistrées, et les détections de ce nom dans les facettes, quittent la recherche et les agents connectés n’y ont plus accès.

journal.window.entities.copy.obs.disclosure = notes les plus récentes à l’écran : { $slot1 } sur { $slot2 } notes

journal.window.entities.copy.obs.empty = rien avec { $slot1 } pour l’instant.

journal.window.entities.copy.obs.heading = notes

journal.window.entities.copy.obs.load.failed = impossible de charger ces notes. réessayer →

journal.window.entities.copy.obs.source.link.title = voir ce jour

journal.window.entities.copy.scope.empty.action = afficher tout ton journal

journal.window.entities.copy.scope.empty.body = les personnes, lieux et projets que ton journal garde dans cette facette apparaissent ici comme entités.

journal.window.entities.copy.scope.empty.title = rien dans { $slot1 } pour l’instant.

journal.window.entities.copy.scope.facet.missing = cette facette n’est plus dans ton journal, donc tout ton journal s’affiche.

journal.window.entities.copy.scope.showing = affichage

journal.window.entities.copy.trust.action.failed = la modification de l’entité n’a pas abouti.

journal.window.entities.copy.trust.heading = fusion et alias

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = aucun historique de l’identité pour l’instant.

journal.window.entities.copy.trust.history.heading = historique des versions

journal.window.entities.copy.trust.history.suggested.by = suggestion de { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = aucune identité antérieure

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · autres noms : { $slot3 }

journal.window.entities.copy.trust.load.failed = impossible de charger les détails de fusion. réessaie.

journal.window.entities.copy.trust.merge.action = prévisualiser la fusion

journal.window.entities.copy.trust.merge.confirm = fusionner { $slot1 } dans { $slot2 } ? une fusion est irréversible.

journal.window.entities.copy.trust.merge.confirm.action = confirmer la fusion

journal.window.entities.copy.trust.merge.done = fusion terminée.

journal.window.entities.copy.trust.merge.label = fusionner dans

journal.window.entities.copy.trust.preview.counts = voix : { $slot1 } échantillons ajoutés, { $slot2 } après fusion · notes sous le nom à fusionner : { $slot3 } · attributions de voix modifiées : { $slot4 } · éléments d’activité modifiés : { $slot5 }

journal.window.entities.copy.trust.preview.summary = alias ajoutés : { $slot1 } · adresses e-mail ajoutées : { $slot2 }

journal.window.entities.copy.trust.restore.action = restaurer cette version

journal.window.entities.copy.trust.restore.confirm = restaurer l’identité de cette version ? l’identité actuelle restera dans l’historique.

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = aucune suggestion de fusion en cours pour cette entité.

journal.window.entities.copy.trust.suggestions.heading = suggestions de fusion en cours

journal.window.entities.copy.voice.changed = cet échantillon a changé. actualise la liste avant de le retirer.

journal.window.entities.copy.voice.empty = aucun échantillon de voix enregistré pour cette personne.

journal.window.entities.copy.voice.error = impossible de lire ou de modifier ces échantillons de voix. réessaie.

journal.window.entities.copy.voice.heading = échantillons de voix

journal.window.entities.copy.voice.loading = chargement des échantillons de voix…

journal.window.entities.copy.voice.more = voir plus

journal.window.entities.copy.voice.open = ouvrir l’enregistrement

journal.window.entities.copy.voice.owner.notice = tu gères ta voix sur la page des personnes qui parlent, séparément des échantillons de voix des autres personnes.

journal.window.entities.copy.voice.owner.open.speakers = ouvrir la page des personnes qui parlent

journal.window.entities.copy.voice.remove = retirer

journal.window.entities.copy.voice.remove.cancel = conserver l’échantillon

journal.window.entities.copy.voice.remove.confirm = retirer l’échantillon

journal.window.entities.copy.voice.remove.last.confirm = retirer le dernier échantillon

journal.window.entities.copy.voice.remove.title = retirer cet échantillon de voix ?

journal.window.entities.copy.voice.retry = réessayer

journal.window.entities.curation.browse.bridge.add = ajouter des indices

journal.window.entities.curation.browse.bridge.empty = aucun nom dans { $facet_name } pour l’instant.

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
        [one] { $count } de ces noms sert d’indice pour placer les moments dans { $facet_name }.
        [many] { $count } de ces noms servent d’indices pour placer les moments dans { $facet_name }.
       *[other] { $count } de ces noms servent d’indices pour placer les moments dans { $facet_name }.
    }

journal.window.entities.curation.browse.bridge.review = vérifier les indices

journal.window.entities.curation.browse.bridge.shared = aucun nom de { $facet_name } ne sert encore d’indice.

journal.window.entities.curation.browse.bridge.why = voir pourquoi

journal.window.entities.curation.facets.add.back = ajouter à nouveau

journal.window.entities.curation.facets.add.back.tip.none = remet { $entity_name } dans { $facet_name }

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
        [one] rétablit { $count } note enregistrée de { $facet_name }
        [many] rétablit { $count } de notes enregistrées de { $facet_name }
       *[other] rétablit { $count } notes enregistrées de { $facet_name }
    }

journal.window.entities.curation.facets.add.context = ajouter du contexte

journal.window.entities.curation.facets.add.submit = ajouter

journal.window.entities.curation.facets.add.trigger = + ajouter à une facette

journal.window.entities.curation.facets.clue.pill = indice pour { $facet_name }

journal.window.entities.curation.facets.clues.link = liste des indices

journal.window.entities.curation.facets.context.placeholder = note facultative sur le lien entre { $entity_name } et cette facette

journal.window.entities.curation.facets.edit.context = modifier le contexte

journal.window.entities.curation.facets.keep.out = exclure

journal.window.entities.curation.facets.kept.out.label = exclue de :

journal.window.entities.curation.facets.move = déplacer vers…

journal.window.entities.curation.facets.none.active = dans aucune facette pour l’instant.

journal.window.entities.curation.facets.subtitle = les facettes de ton journal qui contiennent { $entity_name }. si { $entity_name } fait partie des 20 principaux indices d’une facette, cette facette est signalée ci-dessous.

journal.window.entities.curation.lifecycle.delete.button = supprimer

journal.window.entities.curation.lifecycle.delete.desc = cela déplace { $entity_name } et ses éventuelles notes enregistrées dans la corbeille, où tu peux les récupérer jusqu’à leur effacement. si ce nom réapparaît un autre jour, ton journal peut détecter l’entité à nouveau. pour éviter cela, masque-la plutôt.

journal.window.entities.curation.lifecycle.delete.hide.instead = masquer à la place

journal.window.entities.curation.lifecycle.delete.title = déplacer vers la corbeille

journal.window.entities.curation.lifecycle.heading = masquer ou supprimer

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } est dans les entités masquées. les notes enregistrées sur { $entity_name } et les détections de ce nom dans les facettes restent exclues de la recherche et des indices et inaccessibles aux agents connectés jusqu’à ce que tu affiches à nouveau { $entity_name }.

journal.window.entities.curation.lifecycle.hide.button = masquer

journal.window.entities.curation.lifecycle.hide.desc = cela retire { $entity_name } de toutes les facettes et de tous les indices. les notes enregistrées sur { $entity_name }, et les détections de ce nom dans les facettes, sortent de la recherche et deviennent inaccessibles aux agents connectés. ton journal ne rétablira pas ce nom et ne le fera pas réapparaître dans ces facettes. tu peux afficher à nouveau { $entity_name } à tout moment dans les entités masquées.

journal.window.entities.curation.lifecycle.hide.title = masquer dans ton journal

journal.window.entities.curation.lifecycle.unhide.button = afficher à nouveau

journal.window.entities.curation.notes.add.facet.label = dans

journal.window.entities.curation.notes.add.placeholder = écris une note sur { $entity_name } pour que ton journal s’en souvienne

journal.window.entities.curation.notes.add.submit = enregistrer la note

journal.window.entities.curation.notes.add.trigger = + ajouter une note

journal.window.entities.curation.notes.edit.cancel = annuler

journal.window.entities.curation.notes.edit.helper = les mises à jour quotidiennes n’écrasent pas une note que tu as modifiée. relire les jours précédents ne rétablit pas l’ancien texte.

journal.window.entities.curation.notes.edit.save = enregistrer

journal.window.entities.curation.notes.edited.tag = modifiée

journal.window.entities.curation.notes.error.hide = impossible de masquer la note. réessaie.

journal.window.entities.curation.notes.error.move = impossible de déplacer la note. réessaie.

journal.window.entities.curation.notes.error.restore = impossible de rétablir la note. réessaie.

journal.window.entities.curation.notes.error.save = impossible d’enregistrer la note. réessaie.

journal.window.entities.curation.notes.filter.all = tout ({ $count })

journal.window.entities.curation.notes.hidden.restore = rétablir

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
        [one] { $count } note masquée
        [many] { $count } de notes masquées
       *[other] { $count } notes masquées
    }

journal.window.entities.curation.notes.hide.toast = note masquée, absente des notes, de la recherche et des indices.

journal.window.entities.curation.notes.hide.undo = annuler

journal.window.entities.curation.notes.menu.edit = modifier

journal.window.entities.curation.notes.menu.hide = masquer la note

journal.window.entities.curation.notes.menu.label = actions sur la note

journal.window.entities.curation.notes.menu.move = déplacer vers…

journal.window.entities.curation.notes.move.effect = cela déplace cette note dans { $to_facet }. si { $entity_name } ne figure pas encore dans { $to_facet }, ce nom y est ajouté aussi.

journal.window.entities.curation.notes.move.heading = déplacer cette note vers

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
        [one] l’entité ne figure plus dans cette liste.
        [many] les entités ne figurent plus dans cette liste.
       *[other] les entités ne figurent plus dans cette liste.
    }

journal.window.entities.delete.couldn.t.erase.that = impossible d’effacer cette entité

journal.window.entities.delete.couldn.t.recover.that = impossible de récupérer cette entité

journal.window.entities.delete.detail.action.help = { $action_start }supprimer{ $action_end } { $description_start }place cette entité dans la corbeille, où tu peux la récupérer jusqu’à son effacement.{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
        [one] { $total } entité effacée de ton journal
        [many] { $total } d’entités effacées de ton journal
       *[other] { $total } entités effacées de ton journal
    }

journal.window.entities.delete.erased.of = { $processed_quantity ->
        [one] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } effacée
        [many] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } effacées
       *[other] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } effacées
    }

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        [one] la place et les notes dans { $facets } facette
        [many] la place et les notes dans { $facets } de facettes
        *[other] la place et les notes dans { $facets } facettes
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
        [one] { $gone } autre entité ne figure plus dans la liste.
        [many] { $gone } d’autres entités ne figurent plus dans la liste.
       *[other] { $gone } autres entités ne figurent plus dans la liste.
    }

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
        [one] cherche ci-dessous ou dans la corbeille.
        [many] cherche-les ci-dessous ou dans la corbeille.
        *[other] cherche-les ci-dessous ou dans la corbeille.
    }

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
        [one] supprimer { $total } entité ?
        [many] supprimer { $total } d’entités ?
       *[other] supprimer { $total } entités ?
    }

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
        [one] effacer { $total } entité maintenant ?
        [many] effacer { $total } d’entités maintenant ?
       *[other] effacer { $total } entités maintenant ?
    }

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
        [one] impossible de déplacer { $remaining } entité, signalée ci-dessous.
        [many] impossible de déplacer { $remaining } d’entités, signalées ci-dessous.
       *[other] impossible de déplacer { $remaining } entités, signalées ci-dessous.
    }

journal.window.entities.delete.more.and.more = { $more_quantity ->
        [one] et { $more } de plus
        [many] et { $more } de plus
       *[other] et { $more } de plus
    }

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
        [one] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } déplacée dans la corbeille
        [many] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } déplacées dans la corbeille
       *[other] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } déplacées dans la corbeille
    }

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
        [one] { $total } entité déplacée dans la corbeille
        [many] { $total } d’entités déplacées dans la corbeille
       *[other] { $total } entités déplacées dans la corbeille
    }

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
        [one] { $remaining } entité reste dans ton journal et figure ci-dessous.
        [many] { $remaining } d’entités restent dans ton journal et figurent ci-dessous.
       *[other] { $remaining } entités restent dans ton journal et figurent ci-dessous.
    }

journal.window.entities.delete.noun.erased.from.your.journal = entité effacée de ton journal

journal.window.entities.delete.other.items.gone = { $other_quantity ->
        [one] l’autre entité ne figure plus dans la liste.
        [many] les autres entités ne figurent plus dans la liste.
       *[other] les autres entités ne figurent plus dans la liste.
    }

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
        [one] l’autre entité n’a pas été effacée. cherche ci-dessous ou dans la corbeille.
        [many] les autres entités n’ont pas été effacées. cherche-les ci-dessous ou dans la corbeille.
        *[other] les autres entités n’ont pas été effacées. cherche-les ci-dessous ou dans la corbeille.
    }

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
        [one] l’autre entité est toujours dans la corbeille. tu peux réessayer depuis la corbeille.
        [many] les autres entités sont toujours dans la corbeille. tu peux réessayer depuis la corbeille.
       *[other] les autres entités sont toujours dans la corbeille. tu peux réessayer depuis la corbeille.
    }

journal.window.entities.delete.pick.label.select.name = sélectionner { $entity_name }

journal.window.entities.delete.recovered.count = { $total_quantity ->
        [one] { $total } entité récupérée
        [many] { $total } d’entités récupérées
       *[other] { $total } entités récupérées
    }

journal.window.entities.delete.recovered.of = { $processed_quantity ->
        [one] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } récupérée
        [many] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } récupérées
       *[other] { $processed } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } récupérées
    }

journal.window.entities.delete.recovered.one = entité récupérée

journal.window.entities.delete.selected.selected = { $selected_quantity ->
        [one] { $selected } sélectionnée
        [many] { $selected } sélectionnées
       *[other] { $selected } sélectionnées
    }

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
        [one] impossible de déplacer { $remaining } entité. elle reste dans ton journal et figure ci-dessous.
        [many] impossible de déplacer { $remaining } d’entités. elles restent dans ton journal et figurent ci-dessous.
       *[other] impossible de déplacer { $remaining } entités. elles restent dans ton journal et figurent ci-dessous.
    }

journal.window.entities.detail.aliases.other.names = autres noms : { $aliases }

journal.window.entities.detail.facets.count = { $facets_quantity ->
        [one] { $facets } facette
        [many] { $facets } de facettes
       *[other] { $facets } facettes
    }

journal.window.entities.detail.hero.clue.title = ce nom aide à classer les moments dans { $facet }.

journal.window.entities.detail.id.description = ce nom ressemble à un identifiant.

journal.window.entities.detail.last.mentioned.date = dernière mention : { $day }

journal.window.entities.detail.last.mentioned.full.day = dernière mention : { $day }

journal.window.entities.detail.last.message.date = dernier message : { $day }

journal.window.entities.detail.last.spoke.or.met.date = dernière conversation ou rencontre : { $day }

journal.window.entities.detected.hidden.heading = masqués dans { $facet_name }

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
        [one] { $hidden } nom masqué dans { $facet_name }
        [many] { $hidden } de noms masqués dans { $facet_name }
       *[other] { $hidden } noms masqués dans { $facet_name }
    }

journal.window.entities.detected.hidden.last.detected = dernière détection : { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } correspond toujours à { $matched_name }, une entité masquée.

journal.window.entities.detected.hidden.reappeared.open = ouvrir { $matched_name }

journal.window.entities.detected.hide.action = masquer { $entity_name } dans { $facet_name }

journal.window.entities.detected.hide.done = { $entity_name } figure parmi les entités masquées dans { $facet_name }.

journal.window.entities.detected.hide.failed = impossible de masquer { $entity_name }. rien n’a changé.

journal.window.entities.detected.page.range = { $total_quantity ->
        [one] de { $first } à { $last } sur { $total } entité détectée
        [many] de { $first } à { $last } sur { $total } d’entités détectées
       *[other] de { $first } à { $last } sur { $total } entités détectées
    }

journal.window.entities.detected.unhide.failed = impossible d’afficher à nouveau { $entity_name }. rien n’a changé.

journal.window.entities.edit.type.leave.person.warning = si tu passes à un autre type que "personne", la correspondance automatique des personnes qui parlent et celle des visages pour les photos de profil se désactivent pour cette entrée. les échantillons enregistrés restent dans ton journal si tu reviens au type "personne".

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = si ton journal retrouve ce nom plus tard, il l’ajoute comme nouvelle entité.

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = si ton journal en retrouve plus tard, il les ajoute comme nouvelles entités.

journal.window.entities.entity.delete.copy.back.back = retour

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = une autre modification est en cours. réessaie dans une minute.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = une autre modification est en cours. cette entité n’a pas été déplacée. réessaie dans une minute.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = une autre modification est en cours. cette entité n’a pas été effacée. réessaie dans une minute.

journal.window.entities.entity.delete.copy.button.delete = supprimer

journal.window.entities.entity.delete.copy.cancel.cancel = annuler

journal.window.entities.entity.delete.copy.delete.delete = supprimer

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = les détails et l’historique des versions

journal.window.entities.entity.delete.copy.done.done = terminé

journal.window.entities.entity.delete.copy.erase.now.erase.now = effacer maintenant

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = la place et les notes dans 1 facette

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = la place et les notes dans chaque facette

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = cette entité n’est plus dans ton journal.

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = ton journal a besoin d’au moins une facette qui n’est pas en pause.

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = ce qui sera effacé pour cette entité :

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = ce qui sera déplacé pour cette entité :

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = mettre à la corbeille

journal.window.entities.entity.delete.copy.open.trash.open.trash = ouvrir la corbeille

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = l’entité n’a pas été effacée. réessaie.

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = l’entité n’a pas été déplacée. réessaie.

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = cette action efface les détails et l’historique des versions de chaque entité, sa place et ses notes dans chaque facette, et ce que ton journal garde de leurs voix, s’il y en a.

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = cette action déplace les détails et l’historique des versions de chaque entité, sa place et ses notes dans chaque facette, et ce que ton journal garde de leurs voix, s’il y en a.

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = c’est toi, et ta propre entité ne peut pas être supprimée.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = cette entité quitte ton journal maintenant et ne peut pas être récupérée.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = cette entité quitte ton journal maintenant et attend dans la corbeille d’être effacée. jusque-là, tu peux récupérer cette entité.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = les entités quittent ton journal maintenant et ne peuvent pas être récupérées.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = les entités quittent ton journal et restent dans la corbeille jusqu’à leur effacement. tu peux les récupérer jusque-là.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = ton journal n’a pas pu mettre à jour sa liste d’entités. rien n’a été déplacé.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = ton journal n’a pas pu mettre à jour sa liste d’entités. rien n’a été effacé.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = ton journal n’a pas pu mettre à jour sa liste d’entités. l’entité n’a pas été déplacée.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = ton journal n’a pas pu mettre à jour sa liste d’entités. l’entité n’a pas été effacée.

journal.window.entities.entity.delete.copy.recover.recover = récupérer

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = tout sélectionner sur cette page

journal.window.entities.entity.delete.copy.select.all.select.all = tout sélectionner

journal.window.entities.entity.delete.copy.select.select = sélectionner

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = les transcriptions, résumés et activités ailleurs dans ton journal ne sont pas effacés et peuvent encore les mentionner.

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = les transcriptions, résumés et activités ailleurs dans ton journal restent en place et peuvent encore les mentionner.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = les transcriptions, résumés et activités ailleurs dans ton journal ne sont pas effacés et peuvent encore mentionner ce nom.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = les transcriptions, résumés et activités ailleurs dans ton journal restent en place et peuvent encore mentionner ce nom.

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = la voix enregistrée, s’il y en a

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = la voix enregistrée

journal.window.entities.faces.chosen.alt = photo de profil de { $entity_name }

journal.window.entities.faces.confirmed.lede = tu as choisi cette photo de profil pour { $entity_name }.

journal.window.entities.faces.dismissed.lede = tu n’as choisi aucune photo de profil pour { $entity_name }. si d’autres visages qui pourraient être { $entity_name } apparaissent, ils peuvent s’afficher ici.

journal.window.entities.faces.done.chosen = photo de profil enregistrée pour { $entity_name }.

journal.window.entities.faces.done.dismissed = aucune photo de profil pour { $entity_name }.

journal.window.entities.faces.done.rejected = d’accord, ce visage n’est pas celui de { $entity_name }.

journal.window.entities.faces.face.alt = un visage vu dans une réunion le { $day } qui pourrait être celui de { $entity_name }

journal.window.entities.faces.facet.hint = choisir une photo de profil pour { $entity_name }

journal.window.entities.faces.from.day = d’une réunion le { $day }

journal.window.entities.faces.from.photo.day = d’une photo du { $day }

journal.window.entities.faces.meeting.alt.photos = photo de profil issue d’une réunion du { $day } qui pourrait montrer { $entity_name }

journal.window.entities.faces.not.them = ce n’est pas { $entity_name }

journal.window.entities.faces.photo.alt = photo de profil issue d’une photo du { $day } qui pourrait montrer { $entity_name }

journal.window.entities.faces.possible.lede = ces visages tirés de tes réunions pourraient être { $entity_name }. aucun n’est utilisé tant que tu n’en choisis pas un.

journal.window.entities.faces.possible.lede.photos = ces photos de profil tirées de tes réunions ou de tes photos pourraient montrer { $entity_name }. aucune n’est utilisée tant que tu n’en choisis pas une.

journal.window.entities.faces.possible.title = choisir une photo de profil pour { $entity_name }

journal.window.entities.faces.suggested.title = est-ce { $entity_name } ?

journal.window.entities.faces.unconfirmed.alt = un visage vu dans une réunion qui pourrait être celui de { $entity_name }, sans confirmation

journal.window.entities.faces.unconfirmed.alt.photos = photo de profil issue d’une réunion ou d’une photo, pouvant montrer { $entity_name }, sans confirmation

journal.window.entities.facet.detach.confirm = exclure { $entity_name } de { $facet_name } ? rien ne quitte ton journal, et tu peux ajouter { $entity_name } à nouveau à tout moment.

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        [one] exclure { $total } entité de { $facet_name } ? rien ne quitte ton journal, et tu peux ajouter ce nom à nouveau à tout moment.
        [many] exclure { $total } d’entités de { $facet_name } ? rien ne quitte ton journal, et tu peux les ajouter à nouveau à tout moment.
        *[other] exclure { $total } entités de { $facet_name } ? rien ne quitte ton journal, et tu peux les ajouter à nouveau à tout moment.
    }

journal.window.entities.facet.detach.done = entité exclue de la facette { $facet_name }. { $entity_name } est toujours dans ton journal.

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        [one] { $total } entité exclue de { $facet_name }. rien n’a quitté ton journal.
        [many] { $total } d’entités exclues de { $facet_name }. rien n’a quitté ton journal.
        *[other] { $total } entités exclues de { $facet_name }. rien n’a quitté ton journal.
    }

journal.window.entities.facet.detach.set.none = aucune d’elles n’a pu être exclue de { $facet_name }.

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        [one] { $done } entité exclue de { $facet_name } sur { $total }.
        [many] { $done } sur { $total } d’entités exclues de { $facet_name }.
        *[other] { $done } sur { $total } entités exclues de { $facet_name }.
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        [one] { $remaining } entité n’a pas changé et reste sélectionnée pour que tu puisses réessayer.
        [many] { $remaining } d’entités n’ont pas changé et restent sélectionnées pour que tu puisses réessayer.
        *[other] { $remaining } entités n’ont pas changé et restent sélectionnées pour que tu puisses réessayer.
    }

journal.window.entities.facet.empty.heading = rien dans { $facet_name } pour l’instant.

journal.window.entities.facet.membership.list = dans { $leading_facets } et { $final_facet }

journal.window.entities.facet.membership.single = dans { $facet_name }

journal.window.entities.field.label.alternative.names.akas = autres noms (alias)

journal.window.entities.field.label.description = description

journal.window.entities.field.label.name = nom

journal.window.entities.field.label.type = type

journal.window.entities.field.placeholder.alias1.alias2.alias3 = alias1, alias2, alias3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = par exemple, responsable technique du projet, contact commercial principal…

journal.window.entities.field.placeholder.enter.description = saisir une description…

journal.window.entities.field.placeholder.search.entities = chercher des entités…

journal.window.entities.field.placeholder.type.a.name.to.find.it = saisis un nom pour le retrouver

journal.window.entities.folder.all = tout

journal.window.entities.folder.companies = organisations

journal.window.entities.folder.duplicates = doublons possibles

journal.window.entities.folder.hidden = masquées

journal.window.entities.folder.other = autres

journal.window.entities.folder.people = personnes

journal.window.entities.folder.projects = projets

journal.window.entities.folder.places = lieux

journal.window.entities.places.folder.note = les lieux qui apparaissent dans ton journal, que tu y aies été ou non.

journal.window.entities.connections.came.up.word = dans les mêmes entrées

journal.window.entities.connections.came.up.you = dans les mêmes entrées que toi

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
    [one] { $names } qui apparaît dans les mêmes entrées
    [many] { $names } qui apparaissent dans les mêmes entrées
   *[other] { $names } qui apparaissent dans les mêmes entrées
}

journal.window.entities.folder.tools = outils

journal.window.entities.heading.couldn.t.load.entities = Impossible de charger les entités

journal.window.entities.heading.that.search.couldn.t.be.run = impossible de lancer cette recherche

journal.window.entities.heading.this.entity.couldn.t.be.loaded = impossible de charger cette entité

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
        [one] { $existing } entité était déjà masquée ou absente.
        [many] { $existing } d’entités étaient déjà masquées ou absentes.
       *[other] { $existing } entités étaient déjà masquées ou absentes.
    }

journal.window.entities.hide.detail.action.help = { $action_start }masquer{ $action_end } { $description_start }déplace cette entité dans les entités masquées, où tu peux l’afficher à nouveau. les notes enregistrées et les détections de ce nom dans les facettes quittent la recherche, et les agents connectés ne peuvent plus y accéder.{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
        [one] { $hidden } entité masquée.
        [many] { $hidden } d’entités masquées.
       *[other] { $hidden } entités masquées.
    }

journal.window.entities.hide.partial = { $remaining_quantity ->
        [one] masquage de { $hidden_quantity ->
            [one] { $hidden }
            [many] { $hidden }
           *[other] { $hidden }
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. l’entité restante n’a pas été masquée.
        [many] masquage de { $hidden_quantity ->
            [one] { $hidden }
            [many] { $hidden }
           *[other] { $hidden }
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. les entités restantes n’ont pas été masquées.
       *[other] masquage de { $hidden_quantity ->
            [one] { $hidden }
            [many] { $hidden }
           *[other] { $hidden }
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. les entités restantes n’ont pas été masquées.
    }

journal.window.entities.hide.paused.records = { $records_quantity ->
        [one] masquage en pause : { $records } élément de ton journal est illisible ({ $paths }).
        [many] masquage en pause : { $records } d’éléments de ton journal sont illisibles ({ $paths }).
       *[other] masquage en pause : { $records } éléments de ton journal sont illisibles ({ $paths }).
    }

journal.window.entities.hide.progress = { $done_quantity ->
        [one] masquage en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] masquage en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] masquage en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.hide.record.error = impossible de les masquer : un élément de ton journal est illisible ({ $record_detail }).

journal.window.entities.hide.selection.count = { $selected_quantity ->
        [one] masquer { $selected }
        [many] masquer { $selected }
       *[other] masquer { $selected }
    }

journal.window.entities.hide.selection.progress = { $done_quantity ->
        [one] masquage en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] masquage en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] masquage en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.hide.undo.done = { $restored_quantity ->
        [one] { $restored } entité rétablie.
        [many] { $restored } d’entités rétablies.
       *[other] { $restored } entités rétablies.
    }

journal.window.entities.hide.undo.partial = { $failed_quantity ->
        [one] rétablissement de { $restored_quantity ->
            [one] { $restored }
            [many] { $restored }
           *[other] { $restored }
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. impossible d’en rétablir { $failed }, qui figure toujours dans les entités masquées.
        [many] rétablissement de { $restored_quantity ->
            [one] { $restored }
            [many] { $restored }
           *[other] { $restored }
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. impossible d’en rétablir { $failed }, qui figurent toujours dans les entités masquées.
       *[other] rétablissement de { $restored_quantity ->
            [one] { $restored }
            [many] { $restored }
           *[other] { $restored }
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. impossible d’en rétablir { $failed }, qui figurent toujours dans les entités masquées.
    }

journal.window.entities.hide.undo.progress = { $restored_quantity ->
        [one] rétablissement en cours… { $restored } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] rétablissement en cours… { $restored } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] rétablissement en cours… { $restored } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        [one] certaines facettes n’ont peut-être pas été rétablies : { $records } élément de ton journal est illisible ({ $paths }).
        [many] certaines facettes n’ont peut-être pas été rétablies : { $records } d’éléments de ton journal sont illisibles ({ $paths }).
        *[other] certaines facettes n’ont peut-être pas été rétablies : { $records } éléments de ton journal sont illisibles ({ $paths }).
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
        [one] certaines ont peut-être été rétablies sans toutes leurs facettes : { $records } élément de ton journal est illisible ({ $paths }).
        [many] certaines ont peut-être été rétablies sans toutes leurs facettes : { $records } d’éléments de ton journal sont illisibles ({ $paths }).
       *[other] certaines ont peut-être été rétablies sans toutes leurs facettes : { $records } éléments de ton journal sont illisibles ({ $paths }).
    }

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
        [one] annulation interrompue après rétablissement de { $restored } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. les autres figurent toujours dans les entités masquées.
        [many] annulation interrompue après rétablissement de { $restored } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. les autres figurent toujours dans les entités masquées.
       *[other] annulation interrompue après rétablissement de { $restored } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. les autres figurent toujours dans les entités masquées.
    }

journal.window.entities.link.label.back.to.entities = ← retour aux entités

journal.window.entities.link.label.edit = modifier

journal.window.entities.link.label.in.all.facets = dans toutes les facettes →

journal.window.entities.list.heading.facet = entités dans { $facet_name }

journal.window.entities.list.last.mentioned.short.day = dernière mention : { $day }

journal.window.entities.list.page.range = { $first }–{ $last } sur { $total }

journal.window.entities.list.results.count = { $matched_quantity ->
        [one] { $matched } sur { $total_quantity ->
            [one] { $total } entité
            [many] { $total } d’entités
           *[other] { $total } entités
        }
        [many] { $matched } sur { $total_quantity ->
            [one] { $total } entité
            [many] { $total } d’entités
           *[other] { $total } entités
        }
       *[other] { $matched } sur { $total_quantity ->
            [one] { $total } entité
            [many] { $total } d’entités
           *[other] { $total } entités
        }
    }

journal.window.entities.list.select.all.count = { $total_quantity ->
        [one] tout sélectionner ({ $total })
        [many] tout sélectionner ({ $total })
       *[other] tout sélectionner ({ $total })
    }

journal.window.entities.list.selected.count = { $selected_quantity ->
    [one] sélection : { $selected } sur { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] sélection : { $selected } sur { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] sélection : { $selected } sur { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
}

journal.window.entities.list.sort.name = par nom

journal.window.entities.list.sort.recent = les plus récentes

journal.window.entities.list.sort.type = par type

journal.window.entities.merge.confirm.none = fusionner

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
        [one] fusionner { $selected }
        [many] fusionner { $selected }
       *[other] fusionner { $selected }
    }

journal.window.entities.merge.evidence.meeting.photos = des photos de réunions suggèrent qu’il pourrait s’agir de la même personne.

journal.window.entities.merge.evidence.name.variant = les deux noms sont similaires

journal.window.entities.merge.evidence.same.email = même adresse e-mail

journal.window.entities.merge.evidence.shared.alias = les deux sont connus sous le même nom

journal.window.entities.merge.keep.done = { $total_quantity ->
        [one] { $total } paire gardée séparée.
        [many] { $total } de paires gardées séparées.
       *[other] { $total } paires gardées séparées.
    }

journal.window.entities.merge.keep.none = garder à part

journal.window.entities.merge.keep.partial = { $failed_quantity ->
        [one] { $processed_quantity ->
            [one] { $processed } paire gardée à part
            [many] { $processed } de paires gardées à part
           *[other] { $processed } paires gardées à part
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. { $failed } reste dans la liste.
        [many] { $processed_quantity ->
            [one] { $processed } paire gardée à part
            [many] { $processed } de paires gardées à part
           *[other] { $processed } paires gardées à part
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. { $failed } restent dans la liste.
       *[other] { $processed_quantity ->
            [one] { $processed } paire gardée à part
            [many] { $processed } de paires gardées à part
           *[other] { $processed } paires gardées à part
        } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. { $failed } restent dans la liste.
    }

journal.window.entities.merge.keep.selection = { $selected_quantity ->
        [one] garder { $selected } à part
        [many] garder { $selected } à part
       *[other] garder { $selected } à part
    }

journal.window.entities.merge.merge.done = { $total_quantity ->
        [one] { $total } paire fusionnée.
        [many] { $total } de paires fusionnées.
       *[other] { $total } paires fusionnées.
    }

journal.window.entities.merge.merge.partial = { $failed_quantity ->
        [one] fusion de { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } sur { $total_quantity ->
            [one] { $total } paire
            [many] { $total } de paires
           *[other] { $total } paires
        }. impossible d’en fusionner { $failed }.
        [many] fusion de { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } sur { $total_quantity ->
            [one] { $total } paire
            [many] { $total } de paires
           *[other] { $total } paires
        }. impossible d’en fusionner { $failed }.
       *[other] fusion de { $processed_quantity ->
            [one] { $processed }
            [many] { $processed }
           *[other] { $processed }
        } sur { $total_quantity ->
            [one] { $total } paire
            [many] { $total } de paires
           *[other] { $total } paires
        }. impossible d’en fusionner { $failed }.
    }

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
        [one] fusionner { $pairs } paire ?
        [many] fusionner { $pairs } de paires ?
       *[other] fusionner { $pairs } paires ?
    }

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
        [one] fusionner { $pairs } paire ?
        [many] fusionner { $pairs } de paires ?
       *[other] fusionner { $pairs } paires ?
    }

journal.window.entities.merge.preview.direction = { $source_name } fusionne dans { $target_name }

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } fusionne dans { $target_name } · "{ $source_name }" est conservé comme autre nom

journal.window.entities.merge.preview.failed = impossible de charger l’aperçu de la fusion. rien n’a été modifié.

journal.window.entities.merge.progress = { $done_quantity ->
        [one] fusion en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] fusion en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] fusion en cours… { $done } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.merge.progress.initial = { $total_quantity ->
        [one] fusion en cours… 0 sur { $total }
        [many] fusion en cours… 0 sur { $total }
       *[other] fusion en cours… 0 sur { $total }
    }

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
        [one] { $pairs } autre paire quitte la liste sans fusion : elle contient une entité fusionnée ci-dessus.
        [many] { $pairs } d’autres paires quittent la liste sans fusion : chacune contient une entité fusionnée ci-dessus.
       *[other] { $pairs } autres paires quittent la liste sans fusion : chacune contient une entité fusionnée ci-dessus.
    }

journal.window.entities.message.it.may.already.be.back.in = cette entité est peut-être déjà de retour dans ton journal. recharge pour vérifier.

journal.window.entities.message.it.may.already.be.erased.reload = cette entité est peut-être déjà effacée. recharge pour vérifier.

journal.window.entities.message.it.may.already.be.in.the = cette entité est peut-être déjà dans la corbeille. recharge pour vérifier.

journal.window.entities.message.it.s.back.in.your.journal = l’entité est de retour dans ton journal.

journal.window.entities.message.it.s.in.the.trash.you = cette entité est dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.entities.message.it.s.still.in.the.trash = l’entité est toujours dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.entities.message.it.s.still.in.your.journal = l’entité est toujours dans ton journal.

journal.window.entities.message.they.may.already.be.back.in = les entités sont peut-être de retour dans ton journal. recharge pour vérifier.

journal.window.entities.message.they.may.already.be.erased.reload = les entités sont peut-être déjà effacées. recharge pour vérifier.

journal.window.entities.message.they.may.already.be.in.the = les entités sont peut-être déjà dans la corbeille. recharge pour vérifier.

journal.window.entities.message.they.re.back.in.your.journal = les entités sont de retour dans ton journal.

journal.window.entities.message.they.re.still.in.the.trash = les entités sont toujours dans la corbeille. tu peux réessayer depuis la corbeille.

journal.window.entities.notes.count = { $notes_quantity ->
        [one] { $notes } note
        [many] { $notes } de notes
       *[other] { $notes } notes
    }

journal.window.entities.notes.none = aucune note

journal.window.entities.observation.coverage = { $observations_quantity ->
    [one] { $observations } note sur { $days_quantity ->
            [one] { $days } jour
            [many] { $days } de jours
           *[other] { $days } jours
        }
    [many] { $observations } de notes sur { $days_quantity ->
            [one] { $days } jour
            [many] { $days } de jours
           *[other] { $days } jours
        }
   *[other] { $observations } notes sur { $days_quantity ->
            [one] { $days } jour
            [many] { $days } de jours
           *[other] { $days } jours
        }
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
    [one] note la plus récente affichée : { $visible } sur { $total_quantity ->
            [one] { $total } note
            [many] { $total } de notes
           *[other] { $total } notes
        }
    [many] notes les plus récentes affichées : { $visible } sur { $total_quantity ->
            [one] { $total } note
            [many] { $total } de notes
           *[other] { $total } notes
        }
   *[other] notes les plus récentes affichées : { $visible } sur { $total_quantity ->
            [one] { $total } note
            [many] { $total } de notes
           *[other] { $total } notes
        }
    }

journal.window.entities.observation.grid.count = { $quantity ->
    [one] { $count } note
    [many] { $count } de notes
   *[other] { $count } notes
    }

journal.window.entities.observation.latest.day = jour le plus récent : { $day }

journal.window.entities.observation.none.with.entity = aucune note sur { $entity_name } ici pour l’instant.

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
    [one] afficher { $observations } note
    [many] afficher { $observations } de notes
   *[other] afficher les { $observations } notes
    }

journal.window.entities.response.type.choices = choisis { $choices } ou { $last }.

journal.window.entities.response.alias.conflict = L’alias "{ $alias }" entre en conflit avec l’entité "{ $conflicting_name }".

journal.window.entities.response.alias.conflict.rename = L’alias "{ $alias }" entre en conflit avec l’entité "{ $conflicting_name }"

journal.window.entities.response.ambiguity.dismiss.status = impossible d’ignorer la correspondance incertaine avec l’état { $ambiguity_status }

journal.window.entities.response.ambiguity.file.corrupt = le fichier de correspondances incertaines { $file_path } contient une ligne corrompue

journal.window.entities.response.candidate.facet.already.exists = La facette "{ $facet }" existe déjà

journal.window.entities.response.candidate.facet.candidate.accept.failed = impossible d’accepter la suggestion

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = impossible d’ignorer la suggestion

journal.window.entities.response.candidate.facet.candidate.read.failed = impossible de lire la suggestion

journal.window.entities.response.candidate.facet.facet.creation.failed = impossible de créer la facette

journal.window.entities.response.candidate.facet.facet.lookup.failed = impossible de rechercher la facette

journal.window.entities.response.candidate.facet.slug.invalid = Nom de facette invalide "{ $facet }" : doit être en minuscules, commencer par une lettre et ne contenir que des lettres, chiffres, tirets ou tirets bas

journal.window.entities.response.candidate.not.found = suggestion introuvable

journal.window.entities.response.candidate.record.missing = la fusion proposée n’a aucun élément actif correspondant

journal.window.entities.response.candidate.status.accept = impossible d’accepter la suggestion avec l’état{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.dismiss = impossible d’ignorer la suggestion avec l’état{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.preview = impossible de prévisualiser la suggestion avec l’état{ $slot1 }{ $status }

journal.window.entities.response.delete.refusal.ambiguities.unreadable = impossible de lire les correspondances incertaines de ton journal

journal.window.entities.response.delete.refusal.bad.request = impossible de lire cette suppression

journal.window.entities.response.delete.refusal.busy = ton journal est occupé. réessaie dans un instant

journal.window.entities.response.delete.refusal.failed = ton journal n’a pas pu placer cette entité dans la corbeille

journal.window.entities.response.delete.refusal.gone = cette entité ne figure pas dans ton journal

journal.window.entities.response.delete.refusal.link.unreadable = un lien vers une facette est illisible

journal.window.entities.response.delete.refusal.principal = tu ne peux pas supprimer ta propre entité

journal.window.entities.response.delete.refusal.record.damaged = impossible de mettre à jour le registre des entités supprimées de ton journal

journal.window.entities.response.detail.access.denied = accès refusé

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = impossible d’utiliser { $slot1 } avec offset

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } doit être un entier positif ou nul

journal.window.entities.response.detail.aka.is.required = le champ aka est requis

journal.window.entities.response.detail.ambiguity.dismiss.failed = impossible d’ignorer la correspondance incertaine

journal.window.entities.response.detail.ambiguity.id.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.ambiguity.not.found = correspondance incertaine introuvable

journal.window.entities.response.detail.ambiguity.read.failed = impossible de lire la correspondance incertaine

journal.window.entities.response.detail.ambiguity.resolve.failed = impossible de résoudre la correspondance incertaine

journal.window.entities.response.detail.batch.block.failed = échec du blocage groupé

journal.window.entities.response.detail.batch.unblock.failed = échec du déblocage groupé

journal.window.entities.response.detail.body.is.not.valid.json = le corps de la requête n’est pas en { $slot1 } valide

journal.window.entities.response.detail.body.must.be.a.json.object = le corps de la requête doit être un objet { $slot1 }

journal.window.entities.response.detail.candidate.read.failed = impossible de lire la suggestion

journal.window.entities.response.detail.content.is.required = le champ content est requis

journal.window.entities.response.detail.couldn.t.hide.entity = impossible de masquer l’entité

journal.window.entities.response.detail.couldn.t.unhide.entity = impossible d’afficher à nouveau l’entité

journal.window.entities.response.detail.day.is.required = le champ day est requis

journal.window.entities.response.detail.description.is.required = le champ description est requis

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = l’activité de l’entité détectée est indisponible

journal.window.entities.response.detail.detected.entity.not.found = entité détectée introuvable

journal.window.entities.response.detail.detected.entity.save.failed = impossible d’enregistrer l’entité détectée

journal.window.entities.response.detail.detected.entity.update.failed = impossible de mettre à jour l’entité détectée

journal.window.entities.response.detail.detected.read.failed = impossible de lire les entités détectées

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = impossible d’afficher les détections : impossible de lire quels noms sont masqués

journal.window.entities.response.detail.entity.alias.update.failed = impossible de mettre à jour l’alias de l’entité

journal.window.entities.response.detail.entity.already.exists = l’entité existe déjà

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = L’entité existe déjà dans la facette cible. Utilise { $slot1 } pour fusionner.

journal.window.entities.response.detail.entity.busy = entité occupée

journal.window.entities.response.detail.entity.create.failed = impossible de créer l’entité

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = Dossier de données de l’entité introuvable dans la facette d’origine.

journal.window.entities.response.detail.entity.description.update.failed = impossible de mettre à jour la description de l’entité

journal.window.entities.response.detail.entity.detach.failed = impossible d’exclure cette entité

journal.window.entities.response.detail.entity.hidden = entité masquée

journal.window.entities.response.detail.entity.id.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.entity.is.required = le champ entity est requis

journal.window.entities.response.detail.entity.move.failed = impossible de déplacer l’entité

journal.window.entities.response.detail.entity.name.is.invalid = le nom de l’entité est invalide

journal.window.entities.response.detail.entity.not.found = entité introuvable

journal.window.entities.response.detail.entity.not.found.in.facet = Entité introuvable dans la facette

journal.window.entities.response.detail.entity.not.found.variant2 = Entité introuvable

journal.window.entities.response.detail.entity.read.failed = impossible de lire l’entité

journal.window.entities.response.detail.entity.restore.failed = impossible de restaurer l’entité

journal.window.entities.response.detail.entity.search.index.is.busy = l’index de recherche des entités est occupé

journal.window.entities.response.detail.entity.search.index.is.stale = l’index de recherche des entités n’est plus à jour

journal.window.entities.response.detail.entity.search.index.is.unavailable = l’index de recherche des entités est indisponible

journal.window.entities.response.detail.entity.update.failed = impossible de mettre à jour l’entité

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = Une entité de ce nom existe déjà dans la facette

journal.window.entities.response.detail.evidence.is.required = le champ evidence est requis

journal.window.entities.response.detail.exclude.name.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.facet.is.required = le champ facet est requis

journal.window.entities.response.detail.facet.not.found = facette introuvable

journal.window.entities.response.detail.facet.read.failed = impossible de lire la facette

journal.window.entities.response.detail.from.facet.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.grid.read.failed = impossible de lire la grille

journal.window.entities.response.detail.group.resolve.failed = impossible de résoudre le groupe

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } doit valoir { $slot2 }, { $slot3 } ou { $slot4 }

journal.window.entities.response.detail.history.read.failed = impossible de lire l’historique

journal.window.entities.response.detail.history.version.was.not.found = version introuvable dans l’historique

journal.window.entities.response.detail.ids.elements.must.be.strings = les éléments du champ ids doivent être des chaînes

journal.window.entities.response.detail.ids.is.required = le champ ids est requis

journal.window.entities.response.detail.ids.must.be.an.array = ids doit être un tableau

journal.window.entities.response.detail.index.plate.task.failed = échec de la tâche du panneau d’index

journal.window.entities.response.detail.invalid.detected.entity = entité détectée invalide

journal.window.entities.response.detail.invalid.target.kind = type de cible invalide

journal.window.entities.response.detail.journal.read.failed = impossible de lire le journal

journal.window.entities.response.detail.limit.bounded.two.hundred = la limite doit être comprise entre 0 et 200

journal.window.entities.response.detail.limit.is.required = le champ limit est requis

journal.window.entities.response.detail.limit.must.be.an.integer = limit doit être un entier

journal.window.entities.response.detail.member.ids.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } doit contenir uniquement des chaînes

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } ne doit pas être vide

journal.window.entities.response.detail.merge.candidate.accept.failed = impossible d’accepter la fusion proposée

journal.window.entities.response.detail.merge.candidate.dismiss.failed = impossible d’ignorer la fusion proposée

journal.window.entities.response.detail.merge.candidate.record.failed = impossible d’enregistrer la fusion proposée

journal.window.entities.response.detail.merge.commit.failed = impossible d’appliquer la fusion

journal.window.entities.response.detail.merge.preview.failed = impossible d’afficher l’aperçu de la fusion

journal.window.entities.response.detail.missing.name.key = Champ manquant : { $slot1 }

journal.window.entities.response.detail.name.is.required = le champ name est requis

journal.window.entities.response.detail.no.data.provided = Aucune donnée fournie

journal.window.entities.response.detail.observation.content.cannot.be.empty = le contenu de l’observation ne peut pas être vide

journal.window.entities.response.detail.observation.entity.lookup.failed = impossible de rechercher l’entité de l’observation

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset doit être un entier positif ou nul

journal.window.entities.response.detail.offset.must.not.be.negative = offset ne doit pas être négatif

journal.window.entities.response.detail.old.name.and.new.name.are.required = les champs { $slot1 } et { $slot2 } sont requis

journal.window.entities.response.detail.operation.is.required = le champ operation est requis

journal.window.entities.response.detail.operation.must.be.a.string = operation doit être une chaîne

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = l’entité choisie est absente de cette facette

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = l’entité choisie est masquée

journal.window.entities.response.detail.request.body.could.not.be.read = impossible de lire le corps de la requête

journal.window.entities.response.detail.resolution.task.failed = échec de la tâche de résolution

journal.window.entities.response.detail.restore.is.not.available = rétablissement indisponible

journal.window.entities.response.detail.review.item.not.found = élément à vérifier introuvable

journal.window.entities.response.detail.review.read.failed = impossible de lire les éléments à vérifier

journal.window.entities.response.detail.review.restore.failed = impossible de rétablir l’élément à vérifier

journal.window.entities.response.detail.review.sweep.failed = échec du passage en revue

journal.window.entities.response.detail.revision.is.required = le champ revision est requis

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since doit être une date au format { $slot1 }

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } doit valoir { $slot2 } ou { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = la source et la cible désignent la même entité.

journal.window.entities.response.detail.source.is.required = le champ source est requis

journal.window.entities.response.detail.source.slug.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } doit valoir { $slot2 } ou { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = les suggestions sont occupées. réessaie

journal.window.entities.response.detail.target.is.required = le champ target est requis

journal.window.entities.response.detail.target.slug.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = impossible de modifier le nom, donc rien n’a changé

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = impossible de lire les noms masqués dans cette facette, donc rien n’a changé

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = cette entité est masquée, donc ses noms ne peuvent pas changer tant qu’elle n’est pas réaffichée

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = cette entité est masquée. affiche-la d’abord à nouveau dans la vue entités.

journal.window.entities.response.detail.to.facet.is.required = le champ { $slot1 } est requis

journal.window.entities.response.detail.type.and.name.are.required = Les champs type et name sont requis

journal.window.entities.response.detail.type.is.required = le champ type est requis

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = type doit être un type d’entité canonique ou other

journal.window.entities.response.detail.version.id.is.required = le champ { $slot1 } est requis

journal.window.entities.response.entity.exists = L’entité "{ $entity_name }" existe déjà

journal.window.entities.response.entity.merged.permanent = "{ $merged_id }" a été fusionnée dans "{ $survivor_id }". La fusion est irréversible, donc tu ne peux pas ajouter ce nom comme nouvelle entité. Utilise "{ $survivor_id }" à la place.

journal.window.entities.response.entity.missing = Entité "{ $entity_id }" introuvable

journal.window.entities.response.entity.type.invalid = Type d’entité invalide { $entity_type }

journal.window.entities.response.entity.type.invalid.query = Type d’entité invalide : { $entity_type }

journal.window.entities.response.entity.type.invalid.write = Type d’entité invalide "{ $entity_type }"

journal.window.entities.response.facet.entity.missing = "{ $entity_name }" ne figure pas dans cette facette. ajoute d’abord ce nom ici, puis ajoute des notes.

journal.window.entities.response.ids.count.invalid = nombre d’identifiants invalide : { $id_count }

journal.window.entities.response.merge.refusal.both.principal = fusion impossible : les deux entités te représentent.

journal.window.entities.response.merge.refusal.person.place = impossible de fusionner une personne avec un lieu.

journal.window.entities.response.merge.refusal.person.type = impossible de fusionner une personne dans une entité qui n’est pas une personne.

journal.window.entities.response.merge.refusal.principal.type = impossible de te fusionner dans une entité qui n’est pas une personne.

journal.window.entities.response.merge.refusal.same.entity = La source et la cible doivent être des entités différentes.

journal.window.entities.response.merge.refusal.source.hidden = impossible de fusionner une entité masquée. affiche-la d’abord.

journal.window.entities.response.merge.refusal.source.missing = Entité source introuvable :{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = impossible de fusionner dans une entité masquée. affiche-la d’abord.

journal.window.entities.response.merge.refusal.target.missing = Entité cible introuvable :{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = Contacte un opérateur pour réparer cette fusion.

journal.window.entities.response.operation.already.undone = l’opération { $operation_id } a déjà été annulée

journal.window.entities.response.operation.id.invalid = identifiant d’opération invalide : { $operation_id }

journal.window.entities.response.operation.limit.invalid = limite invalide : { $limit }

journal.window.entities.response.photo.entity.not.found = cette personne est introuvable.

journal.window.entities.response.photo.face.action.changed = la situation a changé depuis le chargement. actualise la page.

journal.window.entities.response.photo.face.not.found = cette photo n’est plus disponible.

journal.window.entities.response.photo.faces.busy = les données de visages sont occupées. réessaie dans un instant.

journal.window.entities.response.photo.faces.disabled = active les suggestions de photos de profil avant d’en changer une.

journal.window.entities.response.photo.faces.enabled = désactive les suggestions de photos de profil avant d’effacer les données faciales.

journal.window.entities.response.photo.faces.read.failed = impossible de lire ces photos. réessaie.

journal.window.entities.response.photo.request.invalid = impossible de lire cette demande de photo.

journal.window.entities.response.principal.protected = l’entité principale est protégée contre cette opération : { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } doit être compris entre 0 et { $maximum }

journal.window.entities.response.query.integer.required = { $parameter_name } doit être un entier

journal.window.entities.response.refused = Requête d’entité refusée

journal.window.entities.response.summary.limit.bounded = la limite doit être comprise entre 0 et { $maximum }

journal.window.entities.scope.showing.facet = affichage de { $facet_name }

journal.window.entities.search.finding.names = recherche d’entités correspondant à "{ $query }"…

journal.window.entities.search.finding.type = recherche d’entités de type { $entity_type }…

journal.window.entities.search.finding.type.and.names = recherche d’entités de type { $entity_type } correspondant à "{ $query }"…

journal.window.entities.search.none.match = aucune entité ne correspond à "{ $query }".

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
        [one] chercher parmi { $total } entité
        [many] chercher parmi { $total } d’entités
       *[other] chercher parmi { $total } entités
    }

journal.window.entities.section.heading.detach = exclure de cette facette

journal.window.entities.section.heading.no.entities.yet = aucune entité pour l’instant

journal.window.entities.state.edit.loading = chargement en cours…

journal.window.entities.state.edit.unavailable = indisponible

journal.window.entities.text.couldn.t.hide.them = impossible de les masquer.

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = masquage interrompu. l’annulation remet tout ce que ce masquage a masqué.

journal.window.entities.text.loading = chargement en cours…

journal.window.entities.text.loading.entities = chargement des entités…

journal.window.entities.text.undo.stopped.before.putting.any.back = annulation interrompue. aucune entité n’a été rétablie, elles sont toujours masquées.

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
        [one] { $pairs } doublon possible
        [many] { $pairs } de doublons possibles
       *[other] { $pairs } doublons possibles
    }

journal.window.entities.tidy.group.load.error = impossible de charger ce groupe.

journal.window.entities.tidy.id.count = { $entities_quantity ->
        [one] { $entities } nom ressemble à un identifiant
        [many] { $entities } de noms ressemblent à des identifiants
       *[other] { $entities } noms ressemblent à des identifiants
    }

journal.window.entities.title.couldn.t.erase.those = impossible d’effacer ces entités

journal.window.entities.title.couldn.t.move.that.to.the = impossible de déplacer l’entité dans la corbeille

journal.window.entities.title.couldn.t.move.those.to.the = impossible de déplacer ces entités dans la corbeille

journal.window.entities.title.couldn.t.recover.those = impossible de récupérer ces entités

journal.window.entities.title.delete.this.entity = supprimer cette entité ?

journal.window.entities.title.erase.this.entity.now = effacer cette entité maintenant ?

journal.window.entities.title.moved.to.the.trash = mise à la corbeille

journal.window.entities.title.your.journal.didn.t.answer = ton journal n’a pas répondu

journal.window.entities.tooltip.add.to.facet = Associer à une facette

journal.window.entities.tooltip.cannot.hide.yourself = tu ne peux pas masquer ta propre entité

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = masquée, et exclue de cette facette

journal.window.entities.tooltip.entity.type = type : { $entity_type }

journal.window.entities.tooltip.facet.name = facette : { $facet_name }

journal.window.entities.tooltip.has.voiceprint = A une empreinte vocale

journal.window.entities.tooltip.last.mentioned.full.day = dernière mention : { $day }

journal.window.entities.tooltip.last.mentioned.short.day = dernière mention le { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
        [one] { $mentions } jour de détection au cours des 30 derniers jours
        [many] { $mentions } de jours de détection au cours des 30 derniers jours
       *[other] { $mentions } jours de détection au cours des 30 derniers jours
    }

journal.window.entities.tooltip.this.entity.is.hidden = cette entité est masquée

journal.window.entities.tooltip.this.is.you = c’est toi

journal.window.entities.tooltip.this.is.your.entity.in.this = C’est ton entité dans cette facette

journal.window.entities.tooltip.unhide.this.entity = afficher à nouveau cette entité

journal.window.entities.tooltip.view.in.facet = Clique pour afficher dans { $facet_name }

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = suggestion de { $agent_name }

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · autres noms : { $aliases }

journal.window.entities.trust.merge.action.named = fusionner dans "{ $target_name }"

journal.window.entities.trust.merge.cancel = garder à part

journal.window.entities.trust.merge.confirm = fusionner { $source_name } dans { $target_name } ? une fusion est irréversible.

journal.window.entities.trust.merge.confirm.v2 = fusionner "{ $source_name }" dans "{ $target_name }" ? la fusion est irréversible et "{ $target_name }" reste le nom. notes, liens vers des facettes, échantillons de voix et photos sont réunis sous "{ $target_name }". "{ $source_name }" est conservé comme autre nom.

journal.window.entities.trust.merge.preview.also.joins = notes, liens vers des facettes, échantillons de voix et photos sont réunis sous "{ $target_name }". "{ $source_name }" est conservé comme autre nom.

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
        [one] échantillons de voix ajoutés : { $voice_samples } · échantillons après fusion : { $voice_total_quantity ->
            [one] { $voice_total }
            [many] { $voice_total }
           *[other] { $voice_total }
        } · notes sous le nom à fusionner : { $notes_quantity ->
            [one] { $notes }
            [many] { $notes }
           *[other] { $notes }
        } · attributions de voix modifiées : { $speaker_labels_quantity ->
            [one] { $speaker_labels }
            [many] { $speaker_labels }
           *[other] { $speaker_labels }
        } · éléments d’activité modifiés : { $activities_quantity ->
            [one] { $activities }
            [many] { $activities }
           *[other] { $activities }
        }
        [many] échantillons de voix ajoutés : { $voice_samples } · échantillons après fusion : { $voice_total_quantity ->
            [one] { $voice_total }
            [many] { $voice_total }
           *[other] { $voice_total }
        } · notes sous le nom à fusionner : { $notes_quantity ->
            [one] { $notes }
            [many] { $notes }
           *[other] { $notes }
        } · attributions de voix modifiées : { $speaker_labels_quantity ->
            [one] { $speaker_labels }
            [many] { $speaker_labels }
           *[other] { $speaker_labels }
        } · éléments d’activité modifiés : { $activities_quantity ->
            [one] { $activities }
            [many] { $activities }
           *[other] { $activities }
        }
       *[other] échantillons de voix ajoutés : { $voice_samples } · échantillons après fusion : { $voice_total_quantity ->
            [one] { $voice_total }
            [many] { $voice_total }
           *[other] { $voice_total }
        } · notes sous le nom à fusionner : { $notes_quantity ->
            [one] { $notes }
            [many] { $notes }
           *[other] { $notes }
        } · attributions de voix modifiées : { $speaker_labels_quantity ->
            [one] { $speaker_labels }
            [many] { $speaker_labels }
           *[other] { $speaker_labels }
        } · éléments d’activité modifiés : { $activities_quantity ->
            [one] { $activities }
            [many] { $activities }
           *[other] { $activities }
        }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
        [one] { $activities } activité mise à jour
        [many] { $activities } d’activités mises à jour
       *[other] { $activities } activités mises à jour
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
        [one] { $aliases } alias ajouté
        [many] { $aliases } d’alias ajoutés
       *[other] { $aliases } alias ajoutés
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
        [one] { $emails } adresse e-mail ajoutée
        [many] { $emails } d’adresses e-mail ajoutées
       *[other] { $emails } adresses e-mail ajoutées
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
        [one] { $notes } note déplacée
        [many] { $notes } de notes déplacées
       *[other] { $notes } notes déplacées
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
        [one] { $speaker_labels } attribution de voix mise à jour
        [many] { $speaker_labels } d’attributions de voix mises à jour
       *[other] { $speaker_labels } attributions de voix mises à jour
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
        [one] { $voice_samples } échantillon de voix ajouté ({ $voice_total } après fusion)
        [many] { $voice_samples } d’échantillons de voix ajoutés ({ $voice_total } après fusion)
       *[other] { $voice_samples } échantillons de voix ajoutés ({ $voice_total } après fusion)
    }

journal.window.entities.trust.merge.preview.no.counts = aucune note, aucun échantillon de voix, aucune attribution de voix ni aucune activité à mettre à jour.

journal.window.entities.trust.merge.preview.photo.conflict = les deux entités ont une photo de profil choisie, donc celle de "{ $target_name }" est conservée.

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
        [one] alias ajoutés : { $aliases } · adresses e-mail ajoutées : { $emails_quantity ->
            [one] { $emails }
            [many] { $emails }
           *[other] { $emails }
        }
        [many] alias ajoutés : { $aliases } · adresses e-mail ajoutées : { $emails_quantity ->
            [one] { $emails }
            [many] { $emails }
           *[other] { $emails }
        }
       *[other] alias ajoutés : { $aliases } · adresses e-mail ajoutées : { $emails_quantity ->
            [one] { $emails }
            [many] { $emails }
           *[other] { $emails }
        }
    }

journal.window.entities.trust.merge.swap.direction = garder plutôt "{ $source_name }" comme nom

journal.window.entities.unhide.done = { $entity_name } s’affiche à nouveau.

journal.window.entities.visible.text.attach.to = associer à

journal.window.entities.visible.text.attach.to.facet = associer à une facette

journal.window.entities.visible.text.attaching = association en cours…

journal.window.entities.visible.text.cancel = annuler

journal.window.entities.visible.text.clear.selection = désélectionner

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = autres noms pour la transcription audio, séparés par des virgules

journal.window.entities.visible.text.connections = liens

journal.window.entities.visible.text.couldn.t.load.that.page.of = impossible de charger cette page d’entités.

journal.window.entities.visible.text.description = description

journal.window.entities.visible.text.detach = exclure

journal.window.entities.visible.text.detached = exclue

journal.window.entities.visible.text.detected.entities = entités détectées

journal.window.entities.visible.text.dots.are.the.facets.a.name = les points indiquent les facettes où le nom apparaît.

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = chaque paire ci-dessous devient une entité. une fusion est irréversible.

journal.window.entities.visible.text.edit.entity = modifier l’entité

journal.window.entities.visible.text.entities = entités

journal.window.entities.visible.text.facets = facettes

journal.window.entities.visible.text.failed.to.save.changes = impossible d’enregistrer les modifications

journal.window.entities.visible.text.found.by.ai.in.the.last = trouvées par l’IA ces 30 derniers jours. marque-les d’une étoile pour les ajouter à ton journal

journal.window.entities.visible.text.has.voiceprint = A une empreinte vocale

journal.window.entities.visible.text.hidden = masquée

journal.window.entities.visible.text.hide = masquer

journal.window.entities.visible.text.hiding = masquage en cours…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (quel est le lien entre cette entité et cette facette ?)

journal.window.entities.visible.text.loading = chargement en cours…

journal.window.entities.visible.text.loading.entities = chargement des entités…

journal.window.entities.visible.text.loading.this.entity = chargement de cette entité…

journal.window.entities.visible.text.more.about.hidden = en savoir plus sur le masquage

journal.window.entities.visible.text.name.is.required = le nom est requis

journal.window.entities.visible.text.names.shaped.like.codes.file.names = noms qui ressemblent à des codes, des noms de fichiers ou des numéros de requête. aucun n’a de note.

journal.window.entities.visible.text.no.description.click.to.add = aucune description. clique pour en ajouter une…

journal.window.entities.visible.text.no.entities.match.your.search = aucune entité ne correspond à ta recherche.

journal.window.entities.visible.text.no.entity.matches.that.name = aucune entité ne correspond à ce nom.

journal.window.entities.visible.text.not.attached = sans association

journal.window.entities.visible.text.not.attached.to.any.facets.yet = aucune facette associée pour l’instant.

journal.window.entities.visible.text.not.now = pas maintenant

journal.window.entities.visible.text.nothing.here = rien ici.

journal.window.entities.visible.text.only.in.facets.you.muted = uniquement dans des facettes que tu as mises en pause.

journal.window.entities.visible.text.pairs.that.might.be.the.same = paires qui pourraient désigner la même personne ou chose. une fusion est irréversible.

journal.window.entities.visible.text.people.places.and.things.you.re = personnes, lieux et choses dont tu t’occupes

journal.window.entities.visible.text.review.the.group = vérifier le groupe

journal.window.entities.visible.text.save = enregistrer

journal.window.entities.visible.text.save.changes = enregistrer les modifications

journal.window.entities.visible.text.saved = enregistré !

journal.window.entities.visible.text.saving = enregistrement en cours…

journal.window.entities.visible.text.select.a.facet.to.add.entities = Choisis une facette pour ajouter des entités à ton journal.

journal.window.entities.visible.text.still.working = toujours en cours…

journal.window.entities.visible.text.they.move.to.hidden.where.you = elles passent dans les entités masquées, où tu peux les réafficher. les agents connectés n’y ont pas accès. ton entité ne figure jamais ici.

journal.window.entities.visible.text.try.again = réessayer

journal.window.entities.visible.text.undo = annuler

journal.window.entities.visible.text.unhide = afficher à nouveau

journal.window.entities.visible.text.unhiding = réaffichage en cours…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = les éléments non sélectionnés restent tels quels.

journal.window.entities.visible.text.worth.a.look = à regarder

journal.window.entities.visible.text.you = toi

journal.window.entities.voice.heading.count = { $samples_quantity ->
        [one] échantillon de voix ({ $samples })
        [many] d’échantillons de voix ({ $samples })
       *[other] échantillons de voix ({ $samples })
    }

journal.window.entities.voice.invalid.key = clé invalide d’échantillon de voix

journal.window.entities.voice.remove.body = cela retire définitivement cet échantillon de la voix enregistrée de { $name }. les attributions de voix passées restent en place. cet échantillon ne servira plus à reconnaître { $name } dans les futurs enregistrements.

journal.window.entities.voice.remove.body.unnamed = cela retire définitivement cet échantillon de la voix enregistrée de cette personne. les attributions de voix passées restent en place. cet échantillon ne servira plus à reconnaître cette personne dans les futurs enregistrements.

journal.window.entities.voice.remove.last.body = cela retire définitivement le dernier échantillon de voix de { $name }. la correspondance automatique avec la voix de { $name } s’arrête jusqu’à ce que tu nommes à nouveau sa voix. les attributions de voix passées restent en place.

journal.window.entities.voice.remove.last.body.unnamed = cela retire définitivement le dernier échantillon de voix de cette personne. la correspondance automatique avec sa voix s’arrête jusqu’à ce que tu nommes à nouveau sa voix. les attributions de voix passées restent en place.

journal.window.entities.voice.remove.last.title = retirer le dernier échantillon de voix de { $name } ?

journal.window.entities.voice.remove.last.title.unnamed = retirer le dernier échantillon de voix de cette personne ?

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = impossible de garder la paire à part. elle reste dans la liste.

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = impossible de garder les paires à part. elles restent dans la liste.

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = impossible de fusionner la paire. elle reste dans la liste.

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = impossible de fusionner les paires. elles restent dans la liste.

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = impossible de chercher une cible de fusion.

journal.window.entities.window.explanation.failed.to.load.observations = impossible de charger ces notes

journal.window.entities.window.explanation.look.like.an.id = ressemblent à un identifiant

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = impossible de charger cette entité, donc de la modifier.

journal.window.entities.window.state.text.couldn.t.attach.entity = impossible d’associer l’entité

journal.window.entities.window.state.text.couldn.t.detach.entity = impossible d’exclure cette entité

journal.window.entities.window.state.text.couldn.t.hide.entity = impossible de masquer l’entité

journal.window.entities.window.state.text.couldn.t.re.attach.entity = impossible d’ajouter cette entité à nouveau

journal.window.entities.window.state.text.couldn.t.save.description = impossible d’enregistrer la description

journal.window.entities.window.state.text.couldn.t.unhide.entity = impossible d’afficher à nouveau l’entité

journal.window.entities.window.state.text.failed.to.attach = Impossible d’associer

journal.window.entities.window.state.text.failed.to.attach.variant2 = impossible d’associer

journal.window.entities.window.state.text.failed.to.detach = Impossible de dissocier

journal.window.entities.window.state.text.failed.to.re.attach = Impossible d’associer à nouveau

journal.window.entities.window.state.text.failed.to.save = Impossible d’enregistrer

journal.window.entities.window.state.text.finding.entities = recherche d’entités…

journal.window.entities.window.state.text.loading.this.entity = chargement de cette entité…

journal.window.entities.window.state.text.next.page = page suivante

journal.window.entities.window.state.text.not.set = non défini

journal.window.entities.window.state.text.previous.page = page précédente

journal.window.entities.window.state.text.suggested.match = correspondance suggérée

journal.window.entities.window.state.text.try.again = réessaie.

journal.window.facets.activities.calendar.scheduled.title = dans ton calendrier à ce moment-là : { $meeting_title }

journal.window.facets.activities.calendar.standalone.title = dans ton calendrier : { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = dans ton calendrier

journal.window.facets.activities.copy.action.correct = ce n’est pas exact

journal.window.facets.activities.copy.action.edit = modifier

journal.window.facets.activities.copy.action.hide = masquer

journal.window.facets.activities.copy.action.separate = séparer

journal.window.facets.activities.copy.action.separate.yes = séparer cet élément

journal.window.facets.activities.copy.action.unhide = afficher à nouveau

journal.window.facets.activities.copy.back = retour

journal.window.facets.activities.copy.cancel = annuler

journal.window.facets.activities.copy.correct.title = ce n’est pas exact

journal.window.facets.activities.copy.correct.what = ce qui s’est vraiment passé

journal.window.facets.activities.copy.correct.who = qui l’a dit

journal.window.facets.activities.copy.corrected.by.you = tu as corrigé

journal.window.facets.activities.copy.cue.edited = tu as modifié

journal.window.facets.activities.copy.empty.facet.show.all = afficher toutes les facettes

journal.window.facets.activities.copy.empty.today.heading = encore rien aujourd’hui

journal.window.facets.activities.copy.evidence.open = ouvrir dans souvenirs ›

journal.window.facets.activities.copy.heading.accounts = d’où ça vient

journal.window.facets.activities.copy.heading.description = description

journal.window.facets.activities.copy.heading.history = historique

journal.window.facets.activities.copy.heading.summary = résumé

journal.window.facets.activities.copy.hidden.outline = masquée

journal.window.facets.activities.copy.history.remove = annuler la modification

journal.window.facets.activities.copy.history.removed = retiré

journal.window.facets.activities.copy.history.you.hid = tu l’as masquée

journal.window.facets.activities.copy.history.you.unhid = tu l’as affichée à nouveau

journal.window.facets.activities.copy.home.today.link = toutes les activités d’aujourd’hui →

journal.window.facets.activities.copy.label.description = description

journal.window.facets.activities.copy.label.title = titre

journal.window.facets.activities.copy.lines.loading = recherche des répliques…

journal.window.facets.activities.copy.lines.only = ces répliques uniquement

journal.window.facets.activities.copy.lines.others = autres répliques

journal.window.facets.activities.copy.load.error = impossible de charger les activités

journal.window.facets.activities.copy.loading = chargement des activités…

journal.window.facets.activities.copy.now = maintenant

journal.window.facets.activities.copy.people.loading = chargement des personnes de ton journal…

journal.window.facets.activities.copy.person.search = rechercher une personne

journal.window.facets.activities.copy.reason.other = masquée

journal.window.facets.activities.copy.reason.owner = tu as masqué cette activité

journal.window.facets.activities.copy.save = enregistrer

journal.window.facets.activities.copy.scope.all.option = toutes les facettes

journal.window.facets.activities.copy.sheet.close = fermer

journal.window.facets.activities.copy.show.hidden = afficher les activités masquées

journal.window.facets.activities.copy.speaker.me = moi

journal.window.facets.activities.copy.speaker.person = une personne

journal.window.facets.activities.copy.state.removed = retiré

journal.window.facets.activities.copy.state.removed.by.you = retiré par toi

journal.window.facets.activities.copy.stop.showing.hidden = ne plus afficher les activités masquées

journal.window.facets.activities.copy.unhide = afficher à nouveau

journal.window.facets.activities.copy.untimed.heading = sans heure

journal.window.facets.activities.copy.updating = mise à jour en cours…

journal.window.facets.activities.edit.scope.helper = ce que tu écris ici reste tel que tu l’as écrit. enregistrer met à jour le résumé de cette journée. "ton récit" s’applique aussi aux activités qui se chevauchent dans d’autres facettes, et leurs synthèses sont mises à jour en conséquence.

journal.window.facets.activities.edit.scope.helper.body = ce que tu écris ici reste tel que tu l’as écrit.

journal.window.facets.activities.empty.facet.day = rien dans { $facet_name } ce jour-là

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
        [one] { $count } min
        [many] { $count } min
       *[other] { $count } min
    }

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
        [one] { $count } segment de plusieurs sources, { $time_range }
        [many] { $count } de segments de plusieurs sources, { $time_range }
       *[other] { $count } segments de plusieurs sources, { $time_range }
    }

journal.window.facets.activities.evidence.segments.named = { $quantity ->
        [one] { $count } segment de { $stream_name }, { $time_range }
        [many] { $count } de segments de { $stream_name }, { $time_range }
       *[other] { $count } segments de { $stream_name }, { $time_range }
    }

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
        [one] { $count } segment d’une source inconnue, { $time_range }
        [many] { $count } de segments d’une source inconnue, { $time_range }
       *[other] { $count } segments d’une source inconnue, { $time_range }
    }

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
        [one] afficher { $count } segment
        [many] afficher les { $count } de segments
       *[other] afficher les { $count } segments
    }

journal.window.facets.activities.experiences.open = ouvrir l’expérience

journal.window.facets.activities.experiences.part.of = fait partie de l’expérience "{ $experience_title }"

journal.window.facets.activities.experiences.start = créer une expérience à partir de cette activité

journal.window.facets.activities.hidden.footer.count = { $quantity ->
        [one] { $count } activité masquée ce jour-là
        [many] { $count } d’activités masquées ce jour-là
       *[other] { $count } activités masquées ce jour-là
    }

journal.window.facets.activities.hidden.showing.count = { $quantity ->
        [one] affichage de { $count } activité masquée
        [many] affichage de { $count } d’activités masquées
       *[other] affichage de { $count } activités masquées
    }

journal.window.facets.activities.hide.group.confirm.action = tout masquer ({ $count })

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
        [one] cet élément est lié à { $others } autre sur { $days } jours. si tu le masques, les { $total } disparaissent des vues, de la recherche et des nouvelles requêtes des agents. tes données d’entraînement restent intactes et tu peux activer "afficher les activités masquées" à tout moment.
        [many] cet élément est lié à { $others } d’autres sur { $days } jours. si tu le masques, les { $total } disparaissent des vues, de la recherche et des nouvelles requêtes des agents. tes données d’entraînement restent intactes et tu peux activer "afficher les activités masquées" à tout moment.
       *[other] cet élément est lié à { $others } autres sur { $days } jours. si tu le masques, les { $total } disparaissent des vues, de la recherche et des nouvelles requêtes des agents. tes données d’entraînement restent intactes et tu peux activer "afficher les activités masquées" à tout moment.
    }

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
        [one] cet élément est lié à { $others } autre. si tu le masques, les { $total } disparaissent des vues, de la recherche et des nouvelles requêtes des agents. tes données d’entraînement restent intactes et tu peux activer "afficher les activités masquées" à tout moment.
        [many] cet élément est lié à { $others } d’autres. si tu le masques, les { $total } disparaissent des vues, de la recherche et des nouvelles requêtes des agents. tes données d’entraînement restent intactes et tu peux activer "afficher les activités masquées" à tout moment.
       *[other] cet élément est lié à { $others } autres. si tu le masques, les { $total } disparaissent des vues, de la recherche et des nouvelles requêtes des agents. tes données d’entraînement restent intactes et tu peux activer "afficher les activités masquées" à tout moment.
    }

journal.window.facets.activities.hide.group.confirm.cancel = garder visible

journal.window.facets.activities.hide.group.confirm.title = masquer les { $count } éléments d’entraînement ?

journal.window.facets.activities.history.changed.fields = { $field_group ->
       *[title] tu as modifié le titre
        [description] tu as modifié la description
        [details] tu as modifié ton récit
        [title-description] tu as modifié le titre et la description
        [title-details] tu as modifié le titre et ton récit
        [description-details] tu as modifié la description et ton récit
        [title-description-details] tu as modifié le titre, la description et ton récit
    }

journal.window.facets.activities.history.changed.unclassified = tu as modifié{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
        [one] tu as corrigé l’attribution de { $count } réplique
        [many] tu as corrigé l’attribution de { $count } de répliques
       *[other] tu as corrigé l’attribution de { $count } répliques
    }

journal.window.facets.activities.history.found.stream = trouvée dans les segments de { $stream_name }

journal.window.facets.activities.history.remove.description = retirer : { $recorded_change }

journal.window.facets.activities.history.suggested.agent = suggestion de { $agent }

journal.window.facets.activities.history.undo.receipt = modification annulée. mise à jour du résumé de cette journée en cours.

journal.window.facets.activities.history.undo.receipt.body = modification annulée.

journal.window.facets.activities.history.undo.subline = rétablit aussi les activités qui se chevauchent.

journal.window.facets.activities.line.correction.help = ta réponse concerne les répliques que tu coches, pas les voix. pour apprendre une voix à ton journal ou faire le tri parmi les voix qu’il connaît, ouvre la page { $speakers_start }intervenants{ $speakers_end }.

journal.window.facets.activities.line.drawer.count = { $quantity ->
        [one] { $count } réplique
        [many] { $count } de répliques
       *[other] { $count } répliques
    }

journal.window.facets.activities.line.play.time = écouter la réplique à { $time }

journal.window.facets.activities.line.question.selected = { $quantity ->
        [one] qui a dit la réplique que tu as cochée ?
        [many] qui a dit les { $count } de répliques que tu as cochées ?
       *[other] qui a dit les { $count } répliques que tu as cochées ?
    }

journal.window.facets.activities.months.short.apr = avr.

journal.window.facets.activities.months.short.aug = août

journal.window.facets.activities.months.short.dec = déc.

journal.window.facets.activities.months.short.feb = févr.

journal.window.facets.activities.months.short.jan = janv.

journal.window.facets.activities.months.short.jul = juil.

journal.window.facets.activities.months.short.jun = juin

journal.window.facets.activities.months.short.mar = mars

journal.window.facets.activities.months.short.may = mai

journal.window.facets.activities.months.short.nov = nov.

journal.window.facets.activities.months.short.oct = oct.

journal.window.facets.activities.months.short.sep = sept.

journal.window.facets.activities.people.recorded.more = { $quantity ->
        [one] avec { $first_person }, { $second_person } et { $others } autre personne
        [many] avec { $first_person }, { $second_person } et { $others } d’autres personnes
       *[other] avec { $first_person }, { $second_person } et { $others } autres personnes
    }

journal.window.facets.activities.people.recorded.one = avec { $person }

journal.window.facets.activities.people.recorded.two = avec { $first_person } et { $second_person }

journal.window.facets.activities.response.detail.disallowed.fields = la modification contient des champs non autorisés : { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = impossible de lire la réponse remplacée par cette modification : { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } ne fait pas partie des segments de cette activité

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = les activités étaient occupées, donc la mise à jour a échoué. réessaie dans un instant.

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = le jour ne doit pas être après aujourd’hui

journal.window.facets.activities.response.error.detail.day.not.found = Jour introuvable

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = chaque ligne indique ses champs stream, segment, source et sentence_id

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = le champ facet ne doit pas être vide

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = Format du mois invalide, format attendu : { $slot1 }

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = lines doit être une liste de lignes

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = il faut un groupe d’au moins deux éléments pour en séparer un

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patch doit être un objet non vide

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patch ne doit pas être vide

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback doit valoir true ou false

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position, timestamp et actor désignent la modification à retirer

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = le retrait d’une modification est réservé au propriétaire

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = seul le propriétaire peut indiquer qui a dit une réplique

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = la séparation d’un groupe est réservée au propriétaire

journal.window.facets.activities.response.error.detail.source.must.be.user = source doit valoir { $slot1 }

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speaker doit valoir { $slot1 }, { $slot2 } ou { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = le champ title ne doit pas être vide

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = les activités étaient occupées, donc la mise à jour a échoué. réessaie dans un instant.

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = il n’y a que toi qui peux retirer une correction.

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = il n’y a que toi qui peux dire qui a dit ces répliques.

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = il n’y a que toi qui peux séparer un groupe.

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = impossible de créer cette activité, car elle existe déjà.

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = cette activité n’est pas dans la facette.

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = impossible d’utiliser ce paramètre d’activité.

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = impossible d’utiliser ce jour.

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = impossible de retirer cette modification.

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = impossible d’utiliser ce mois.

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = cette demande n’a pas abouti.

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = cet élément ne fait partie d’aucun groupe.

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = cet élément est en cours de déplacement. tu pourras le modifier ensuite.

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = impossible d’enregistrer qui a dit ces répliques.

journal.window.facets.activities.scope.selected.facet = affichage de { $facet_name }

journal.window.facets.activities.timeline.item.hidden = { $time_range }, { $facet_name }, activité masquée : { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }, { $facet_name }, { $stream_name }, activité masquée : { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }, { $facet_name } : { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }, { $facet_name }, { $stream_name } : { $activity_title }

journal.window.facets.activities.tip.body = les activités sont des plages de temps distinctes issues de tes enregistrements, écrans, notes et photos, chacune dans une facette. quand une ou plusieurs font partie d’une histoire plus large, ton journal les regroupe aussi en expériences.

journal.window.facets.activities.tip.dismiss = compris

journal.window.facets.activities.tip.heading = ce que sont les activités

journal.window.facets.activities.tip.schematic.activity = une activité

journal.window.facets.activities.tip.schematic.activity.sub = plage de temps concentrée dans une facette

journal.window.facets.activities.tip.schematic.experience = expérience

journal.window.facets.activities.tip.schematic.experience.sub = regroupement ici quand c’est marquant

journal.window.facets.activities.tip.schematic.segments = segments

journal.window.facets.activities.tip.schematic.segments.sub = enregistrements, écrans, photos

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = une réplique est attribuée à la mauvaise personne

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = les activités apparaissent peu après leur fin et peuvent s’enrichir à mesure que d’autres éléments arrivent.

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = ajoutée avec la commande solstone

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = au fil de la journée, les activités issues de ce que tu partages apparaissent ici.

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = impossible à lire pour l’instant

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = modifiée avec la commande solstone

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = impossible de charger les personnes de ton journal.

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = impossible de retirer cet élément. réessaie dans un instant.

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = impossible d’enregistrer. réessaie dans un instant.

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = impossible d’enregistrer. tes modifications sont toujours ici. tu peux réessayer.

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = trouvée dans des segments d’une source inconnue

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = trouvée dans des segments de plusieurs sources

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = s’est enrichie à mesure que d’autres éléments sont arrivés

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = masquée dans les vues, la recherche et les nouvelles requêtes d’agents. elle reste dans ton journal.

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = masquée avec la commande solstone

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = cet élément ne rejoindra plus ce groupe. rien n’est supprimé.

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = répliques que ton journal t’attribue

journal.window.facets.activities.window.explanation.more.than.one.source = plusieurs sources

journal.window.facets.activities.window.explanation.no.activities.on.this.day = aucune activité ce jour-là

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = n’est plus dans ton journal

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = personne dans ton journal ne correspond à ça.

journal.window.facets.activities.window.explanation.on.your.calendar.then = dans ton calendrier à ce moment-là

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = d’autres facettes ont des activités ce jour-là.

journal.window.facets.activities.window.explanation.part.of.it.removed = retrait d’une partie

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = choisis une activité pour voir sur quoi elle repose.

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = raconte comme à un proche : qui a fait quoi, ce qui a été décidé et ce qui reste ouvert.

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = vue comme annulée ou déclinée

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = certaines de ces répliques ne font pas partie de l’activité.

journal.window.facets.activities.window.explanation.someone.i.don.t.know = quelqu’un que je ne connais pas

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = raconte-le à ton journal avec tes mots

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = ça a changé depuis l’affichage. voici où ça en est.

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = impossible de choisir cette personne. choisis-en une autre ou quelqu’un que tu ne connais pas.

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = ton journal ajoute des activités à mesure qu’il traite ce que tu as partagé.

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = impossible d’indiquer qui a dit ces répliques. tu peux raconter à ton journal ce qui s’est passé.

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = ces répliques ont changé depuis l’affichage. reviens en arrière et rouvre-les.

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = un enregistrement ou une vidéo était en cours de lecture

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = coche d’abord les répliques que tu veux corriger.

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = affichée à nouveau avec la commande solstone

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = afficher à nouveau la journée dans la vue corps

journal.window.facets.activities.window.explanation.what.it.s.based.on = sur quoi ça repose

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = qui a dit les répliques que tu as cochées ?

journal.window.facets.activities.window.explanation.yes.it.was.playing = oui, la lecture était en cours

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = tu as masqué les données du corps de ce jour

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = tu as indiqué qu’un enregistrement ou une vidéo était en cours de lecture

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = tu as raconté à ton journal ce qui s’est passé

journal.window.facets.activities.window.explanation.your.account.of.it = ton récit

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = impossible de lire tes réponses précédentes sur qui a parlé ici. celle-ci n’a donc pas été enregistrée.

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = ton journal ne sait pas encore qui tu es dans la liste. il ne peut pas t’attribuer de répliques.

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = ton journal va y réfléchir à nouveau comme à quelque chose que tu as regardé ou écouté, sans que quelqu’un d’autre y prenne part.

journal.window.facets.awareness.response.detail.multiple.import.answers = indique une seule valeur parmi { $slot1 }. valeurs reçues : { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = aucune section de contexte nommée "{ $section_name }"

journal.window.facets.awareness.response.detail.unreadable.settings = impossible de lire ton fichier de paramètres à l’emplacement { $settings_path }. tes paramètres n’ont pas changé. répare le fichier ou restaure { $slot3 } depuis une sauvegarde, puis réessaie.

journal.window.facets.awareness.response.error.detail.kind.is.required = le champ kind est requis

journal.window.facets.awareness.response.error.detail.no.request.body = corps de requête absent

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = le corps de la requête doit être un objet { $slot1 }

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = il manque un champ obligatoire.

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = impossible d’utiliser l’une de ces valeurs.

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = impossible de lire cette requête { $slot1 }.

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = cette partie de ton journal est introuvable.

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = cette demande ne s’est pas terminée.

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = cette demande ne contenait pas de données.

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = Une opération de contexte est déjà en cours.

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = impossible de lire tes paramètres.

journal.window.facets.awareness.response.imports.busy.detail = importations en cours. réessaie

journal.window.facets.awareness.response.one.import.answer = indique une seule valeur parmi { $slot1 }

journal.window.facets.curation.ambiguity.question = quelle entrée correspond à "{ $ambiguous_name }" ?

journal.window.facets.curation.button.label.try.again = réessayer

journal.window.facets.curation.disclosure.label.source.evidence = éléments de preuve des sources

journal.window.facets.curation.disclosure.label.technical.details = détails techniques

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
        [one] { $shown } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } à l’écran
        [many] { $shown } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } à l’écran
       *[other] { $shown } sur { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } à l’écran
    }

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
    [one] { $count } moment
    [many] { $count } de moments
   *[other] { $count } moments
    }

journal.window.facets.curation.facet.additional.names = apparaît aussi sous les noms { $alias_list }.

journal.window.facets.curation.facet.create.question = créer la facette "{ $facet_name }" ?

journal.window.facets.curation.facet.create.scope = une partie de ton journal cadre mal avec tes facettes. une nouvelle facette commence vide et se remplit à partir des jours suivants. les activités passées restent en place, et tu peux toujours en créer une plus tard dans les paramètres.

journal.window.facets.curation.facet.dismissed.receipt = facette "{ $facet_name }" ignorée. elle ne sera plus suggérée.

journal.window.facets.curation.list.items = { $preceding_items } et { $last_item }

journal.window.facets.curation.pair.combined.receipt = regroupement en une seule voix.

journal.window.facets.curation.pair.confirm.action = regrouper les voix

journal.window.facets.curation.pair.confirm.body = leurs échantillons de voix sont regroupés définitivement en une seule voix. rien ne change pour l’instant dans tes transcriptions ni pour les personnes.

journal.window.facets.curation.pair.confirm.cancel = garder à part

journal.window.facets.curation.pair.confirm.title = regrouper ces deux voix ?

journal.window.facets.curation.pair.listen = écouter

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = c’est une attribution de voix, pas un nom

journal.window.facets.curation.preview.activities.count = { $quantity ->
        [one] élément d’activité modifié : { $count }
        [many] éléments d’activité modifiés : { $count }
       *[other] éléments d’activité modifiés : { $count }
    }

journal.window.facets.curation.preview.aliases = alias ajoutés : { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
        [one] adresse e-mail ajoutée : { $count }
        [many] adresses e-mail ajoutées : { $count }
       *[other] adresses e-mail ajoutées : { $count }
    }

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
        [one] lien vers une facette : { $moved } déplacé, { $merged_quantity ->
            [one] { $merged } fusionné
            [many] { $merged } fusionnés
           *[other] { $merged } fusionnés
        }
        [many] liens vers des facettes : { $moved } déplacés, { $merged_quantity ->
            [one] { $merged } fusionné
            [many] { $merged } fusionnés
           *[other] { $merged } fusionnés
        }
       *[other] liens vers des facettes : { $moved } déplacés, { $merged_quantity ->
            [one] { $merged } fusionné
            [many] { $merged } fusionnés
           *[other] { $merged } fusionnés
        }
    }

journal.window.facets.curation.preview.notes.count = { $quantity ->
        [one] note sous le nom à fusionner : { $count }
        [many] notes sous le nom à fusionner : { $count }
       *[other] notes sous le nom à fusionner : { $count }
    }

journal.window.facets.curation.preview.observations.count = { $quantity ->
        [one] note déplacée : { $count }
        [many] notes déplacées : { $count }
       *[other] notes déplacées : { $count }
    }

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
        [one] attribution de voix modifiée : { $count }
        [many] attributions de voix modifiées : { $count }
       *[other] attributions de voix modifiées : { $count }
    }

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
        [one] attribution de voix mise à jour : { $labels } attribution, { $corrections_quantity ->
            [one] { $corrections } correction
            [many] { $corrections } de corrections
           *[other] { $corrections } corrections
        }
        [many] attributions de voix mises à jour : { $labels } d’attributions, { $corrections_quantity ->
            [one] { $corrections } correction
            [many] { $corrections } de corrections
           *[other] { $corrections } corrections
        }
       *[other] attributions de voix mises à jour : { $labels } attributions, { $corrections_quantity ->
            [one] { $corrections } correction
            [many] { $corrections } de corrections
           *[other] { $corrections } corrections
        }
    }

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
        [one] échantillon de voix déplacé : { $added } ajouté, { $total_quantity ->
            [one] { $total } au total
            [many] { $total } au total
           *[other] { $total } au total
        }
        [many] échantillons de voix déplacés : { $added } ajoutés, { $total_quantity ->
            [one] { $total } au total
            [many] { $total } au total
           *[other] { $total } au total
        }
       *[other] échantillons de voix déplacés : { $added } ajoutés, { $total_quantity ->
            [one] { $total } au total
            [many] { $total } au total
           *[other] { $total } au total
        }
    }

journal.window.facets.curation.response.batch.candidate.identity.missing = il manque facet, source_slug ou target_slug dans la suggestion

journal.window.facets.curation.response.candidate.absent = suggestion introuvable

journal.window.facets.curation.response.candidate.accept.status = impossible d’accepter la suggestion avec l’état{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.dismiss.status = impossible d’écarter la suggestion avec l’état{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.kept.name.missing = on a déjà fusionné "{ $name }" dans "{ $kept }" sans garder son nom. ajoute "{ $name }" aux autres noms de "{ $kept }" sur la page des entités, puis accepte à nouveau.

journal.window.facets.curation.response.candidate.preview.status = impossible de prévisualiser la suggestion avec l’état{ $slot1 }{ $status }

journal.window.facets.curation.response.copy.action.failed = l’action n’a pas abouti. réessaie.

journal.window.facets.curation.response.copy.ambiguity.body = quelle entrée correspond à "{ $slot1 }" ?

journal.window.facets.curation.response.copy.ambiguity.choose.action = choisir { $slot1 }

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = aucun de ces noms

journal.window.facets.curation.response.copy.ambiguity.origin.label = remarqué dans

journal.window.facets.curation.response.copy.empty.state = rien à examiner pour l’instant.

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = tout garder à part

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = tout fusionner

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = garder la sélection à part

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = ces paires seront gardées à part :

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = { $slot1 } sur { $slot2 } gardées à part.

journal.window.facets.curation.response.copy.entity.batch.failed.note = à vérifier ci-dessous : { $slot1 }.

journal.window.facets.curation.response.copy.entity.batch.merge.action = fusionner la sélection

journal.window.facets.curation.response.copy.entity.batch.merge.lead = ces paires seront fusionnées. les fusions sont irréversibles :

journal.window.facets.curation.response.copy.entity.batch.merge.summary = { $slot1 } sur { $slot2 } fusionnées.

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" et "{ $slot2 }" semblent désigner la même entité. les fusionner ?

journal.window.facets.curation.response.copy.entity.cancel.action = annuler

journal.window.facets.curation.response.copy.entity.confirm.action = confirmer la fusion

journal.window.facets.curation.response.copy.entity.dismiss.action = garder à part

journal.window.facets.curation.response.copy.entity.done.for.now.action = terminer pour l’instant

journal.window.facets.curation.response.copy.entity.facets.label = (dans { $slot1 })

journal.window.facets.curation.response.copy.entity.group.lede = ces { $slot1 } paires se ressemblent. les fusionner clarifie les noms.

journal.window.facets.curation.response.copy.entity.merge.action = fusionner

journal.window.facets.curation.response.copy.entity.preview.empty = cette fusion ne nécessite aucune modification du journal.

journal.window.facets.curation.response.copy.entity.preview.errors = certaines mises à jour de segments sont peut-être à vérifier.

journal.window.facets.curation.response.copy.entity.preview.lead = avant de fusionner, voici ce qui changera. une fusion est irréversible.

journal.window.facets.curation.response.copy.entity.progress.label = { $slot1 } vérifiées · { $slot2 } restantes

journal.window.facets.curation.response.copy.entity.select.all.action = tout sélectionner

journal.window.facets.curation.response.copy.entity.show.rest.action = afficher le reste ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = l’activité dans ton journal cadre mal avec tes facettes. créer la facette "{ $slot1 }" ?

journal.window.facets.curation.response.copy.facet.create.action = créer une facette

journal.window.facets.curation.response.copy.facet.dismiss.action = ne plus suggérer

journal.window.facets.curation.response.copy.heading = suggestions

journal.window.facets.curation.response.copy.preview.activities = éléments d’activité modifiés

journal.window.facets.curation.response.copy.preview.akas.label = alias ajoutés

journal.window.facets.curation.response.copy.preview.emails.label = adresses e-mail ajoutées

journal.window.facets.curation.response.copy.preview.facets.label = liens vers des facettes

journal.window.facets.curation.response.copy.preview.labels = attributions de voix modifiées

journal.window.facets.curation.response.copy.preview.notes.source = notes sous le nom à fusionner

journal.window.facets.curation.response.copy.preview.observations.label = notes déplacées

journal.window.facets.curation.response.copy.preview.partial = la fusion réunit aussi les liens vers les facettes et les photos.

journal.window.facets.curation.response.copy.preview.segments.label = attributions de voix mises à jour

journal.window.facets.curation.response.copy.preview.voiceprints.label = échantillons de voix déplacés

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = remettre à vérifier

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }" et "{ $slot2 }" pourraient être la même personne qui parle. les fusionner ?

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = deux voix se ressemblent dans ton journal. les regrouper ?

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = garder à part

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = intervalles

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = regrouper les voix

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = cosinus

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = voix 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = voix 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = garder à part

journal.window.facets.curation.response.copy.speaker.merge.action = vérifier la fusion

journal.window.facets.curation.response.detail.missing.field = Champ manquant : { $field_name }

journal.window.facets.curation.response.detail.unknown.group = groupe de suggestions inconnu : { $group }

journal.window.facets.curation.response.detail.unreadable.settings = impossible de lire ton fichier de paramètres à l’emplacement { $settings_path }. tes paramètres n’ont pas changé. répare le fichier ou restaure { $slot3 } depuis une sauvegarde, puis réessaie.

journal.window.facets.curation.response.entity.busy.detail = les suggestions de fusion d’entités sont occupées. réessaie

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = la clé ne correspond pas à { $slot1 }

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = la clé ne correspond pas à { $slot1 }

journal.window.facets.curation.response.error.message.a.required.field.is.missing = il manque un champ obligatoire.

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = impossible d’utiliser l’une de ces valeurs.

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = impossible de terminer l’opération sur cette entité.

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = cette liste ne figure pas dans les pages de suggestions.

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = Une opération sur les entités est déjà en cours.

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = impossible de lire tes paramètres.

journal.window.facets.curation.response.pair.already.confirmed = impossible de fusionner deux voix candidates confirmées

journal.window.facets.curation.response.pair.already.merged = cette paire est déjà fusionnée

journal.window.facets.curation.response.pair.anchor.absent = point de référence de la voix candidate introuvable

journal.window.facets.curation.response.pair.below.threshold = cette paire est en dessous du seuil de vérification

journal.window.facets.curation.response.pair.rejected = impossible de fusionner une voix candidate écartée

journal.window.facets.curation.response.speaker.busy.detail = les suggestions de voix sont occupées. réessaie

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" et "{ $target_name }" pourraient être la même personne qui parle. les fusionner ?

journal.window.facets.curation.status.text.restore.to.review = remettre à vérifier

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = une autre modification est en cours. réessaie dans un instant.

journal.window.facets.curation.suggestion.display.text.automatic.review = vérification automatique

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = impossible d’appliquer ce choix. actualise les suggestions et réessaie.

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = impossible d’enregistrer cette modification. réessaie.

journal.window.facets.curation.suggestion.display.text.facet.suggestions = suggestions de facettes

journal.window.facets.curation.suggestion.display.text.names.to.clarify = noms à clarifier

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = doublons de voix possibles

journal.window.facets.curation.suggestion.display.text.show.more = voir plus

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = cette suggestion ou une de ses correspondances n’est plus disponible. actualise les suggestions.

journal.window.facets.curation.suggestions.accept = accepter

journal.window.facets.curation.suggestions.account.attributed.agent = ton récit, tel que { $agent_name } l’a écrit

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } dit avoir remarqué cela dans ton journal

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } dit le savoir de première main

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } dit avoir trouvé cela en dehors de ton journal

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } dit que tu le lui as dit

journal.window.facets.curation.suggestions.cancel = annuler

journal.window.facets.curation.suggestions.dismiss = écarter

journal.window.facets.curation.suggestions.earlier.accepted = tu as accepté la suggestion

journal.window.facets.curation.suggestions.earlier.agent = un agent précédent

journal.window.facets.curation.suggestions.earlier.dismissed = tu as écarté la suggestion

journal.window.facets.curation.suggestions.earlier.in.duplicates = dans les doublons possibles

journal.window.facets.curation.suggestions.earlier.not.accepted = suggestion non acceptée

journal.window.facets.curation.suggestions.earlier.stale = déjà modifié

journal.window.facets.curation.suggestions.edit = modifier

journal.window.facets.curation.suggestions.edit.name.label = nom

journal.window.facets.curation.suggestions.filter.empty.agent = rien de { $agent_name } n’est en attente.

journal.window.facets.curation.suggestions.filter.only.agent = seulement les suggestions de { $agent_name }.

journal.window.facets.curation.suggestions.group = de tes agents

journal.window.facets.curation.suggestions.keep.name = nom à utiliser

journal.window.facets.curation.suggestions.kind.name = un nom

journal.window.facets.curation.suggestions.kind.same.person = la même personne

journal.window.facets.curation.suggestions.kind.what.happened = ce qui s’est vraiment passé

journal.window.facets.curation.suggestions.kind.who.said.it = qui a parlé

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
        [one] cette réplique a été dite par { $speaker }
        [many] ces { $count } de répliques ont été dites par { $speaker }
       *[other] ces { $count } répliques ont été dites par { $speaker }
    }

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
        [one] c’est { $speaker_start }toi{ $speaker_end } qui as dit cette réplique
        [many] c’est { $speaker_start }toi{ $speaker_end } qui as dit ces { $count } de répliques
       *[other] c’est { $speaker_start }toi{ $speaker_end } qui as dit ces { $count } répliques
    }

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
        [one] cette réplique a été dite par { $speaker_start }quelqu’un que tu ne connais pas{ $speaker_end }
        [many] ces { $count } de répliques ont été dites par { $speaker_start }quelqu’un que tu ne connais pas{ $speaker_end }
       *[other] ces { $count } répliques ont été dites par { $speaker_start }quelqu’un que tu ne connais pas{ $speaker_end }
    }

journal.window.facets.curation.suggestions.name.alias = { $former_name }, autre nom : { $new_name }

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = ton journal indique

journal.window.facets.curation.suggestions.now.people = ton journal contient

journal.window.facets.curation.suggestions.ok = d’accord

journal.window.facets.curation.suggestions.open = ouvrir

journal.window.facets.curation.suggestions.open.activity = ouvrir l’activité

journal.window.facets.curation.suggestions.open.duplicates = ouvrir les doublons possibles

journal.window.facets.curation.suggestions.open.lines = ouvrir les répliques

journal.window.facets.curation.suggestions.open.person.name = ouvrir { $person_name }

journal.window.facets.curation.suggestions.person.facet.membership = dans { $facet_list }

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
        [one] { $count } note
        [many] { $count } de notes
       *[other] { $count } notes
    }

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
        [one] { $count } échantillon de voix
        [many] { $count } d’échantillons de voix
       *[other] { $count } échantillons de voix
    }

journal.window.facets.curation.suggestions.receipt.accepted.alias = suggestion de { $agent_name } acceptée. { $new_name } est maintenant un autre nom de { $former_name }.

journal.window.facets.curation.suggestions.receipt.accepted.ask = suggestion de { $agent_name } acceptée. ton journal va y réfléchir à nouveau.

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = suggestion de { $agent_name } acceptée et enregistrée, mais ton journal n’a pas pu confirmer qu’il y réfléchira à nouveau.

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = suggestion de { $agent_name } acceptée. { $merged_name } et { $kept_name } forment maintenant une seule personne, nommée { $kept_name }.

journal.window.facets.curation.suggestions.receipt.accepted.partial = suggestion de { $agent_name } acceptée pour cette activité. impossible de mettre à jour certaines autres activités.

journal.window.facets.curation.suggestions.receipt.accepted.rename = suggestion de { $agent_name } acceptée. { $former_name } s’appelle maintenant { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.simple = suggestion de { $agent_name } acceptée.

journal.window.facets.curation.suggestions.receipt.dismissed.agent = suggestion écartée. si { $agent_name } la propose à nouveau, on informe { $agent_name } que tu as déjà dit non.

journal.window.facets.curation.suggestions.receipt.undone.alias = annulation terminée. { $new_name } n’est plus un autre nom de { $former_name }.

journal.window.facets.curation.suggestions.receipt.undone.rename = annulation terminée. { $new_name } reprend le nom { $former_name }.

journal.window.facets.curation.suggestions.retry = réessayer

journal.window.facets.curation.suggestions.same.person.merge.action = fusionner dans "{ $kept_name }"

journal.window.facets.curation.suggestions.show.all = afficher tous les agents

journal.window.facets.curation.suggestions.show.more = voir plus

journal.window.facets.curation.suggestions.stale.changed.after.agent = la situation a changé depuis la suggestion de { $agent_name }, donc il n’y a rien à accepter. voici où ça en est :

journal.window.facets.curation.suggestions.stale.chip = déjà modifié

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $first_name } ou { $second_name } a changé depuis la suggestion de { $agent_name }, donc il n’y a rien à accepter.

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = ton journal te demande déjà si { $first_name } et { $second_name } désignent la même personne. tu peux répondre dans les doublons possibles.

journal.window.facets.curation.suggestions.stale.pair.journal.question = ton journal a sa propre question sur { $first_name } et { $second_name }, donc il n’y a rien à accepter ici.

journal.window.facets.curation.suggestions.stale.pair.owner.answered = tu as déjà gardé { $first_name } et { $second_name } à part, donc il n’y a rien à accepter.

journal.window.facets.curation.suggestions.suggested = suggestion

journal.window.facets.curation.suggestions.then = si tu acceptes

journal.window.facets.curation.suggestions.then.account.days = ton journal réfléchit à nouveau à cette activité en tenant compte de ton récit, ainsi qu’à { $affected_days }.

journal.window.facets.curation.suggestions.then.activities.days = { $quantity ->
        [one] ton journal réfléchit à nouveau à cette activité, ainsi qu’à { $affected_days }.
        [many] ton journal réfléchit à nouveau à ces { $count } d’activités, ainsi qu’à { $affected_days }.
       *[other] ton journal réfléchit à nouveau à ces { $count } activités, ainsi qu’à { $affected_days }.
    }

journal.window.facets.curation.suggestions.then.alias.name = ton journal appelle aussi cette personne { $new_name }. la version précédente reste dans l’historique des versions, où tu peux la rétablir.

journal.window.facets.curation.suggestions.then.merge.people = ton journal garde une seule personne appelée { $kept_name }, qui a aussi pour nom { $merged_name }, et y transfère tout ce qui est associé à { $merged_name }. une fusion est irréversible.

journal.window.facets.curation.suggestions.then.retain.previous.name = ton journal appelle désormais cette personne { $new_name }. { $former_name } reste dans l’historique des versions, où tu peux le rétablir.

journal.window.facets.curation.suggestions.undo = annuler

journal.window.facets.curation.suggestions.undone.plain = annulation terminée.

journal.window.facets.curation.suggestions.updating = mise à jour en cours…

journal.window.facets.curation.suggestions.why = pourquoi

journal.window.facets.curation.text.loading.suggestions = chargement des suggestions…

journal.window.facets.curation.visible.text.cluster = groupe :

journal.window.facets.curation.visible.text.could.not.load.suggestions = impossible de charger les suggestions.

journal.window.facets.curation.visible.text.day = jour :

journal.window.facets.curation.visible.text.loading.suggestions = chargement des suggestions…

journal.window.facets.curation.visible.text.segment = segment :

journal.window.facets.curation.visible.text.source = source :

journal.window.facets.curation.visible.text.stream = flux :

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = une orthographe proche a été choisie automatiquement

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = impossible d’accepter. rien n’a changé. réessaie dans un instant.

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = impossible de charger les suggestions de tes agents.

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = impossible d’annuler, car tu l’as modifié depuis. ta modification reste en place.

journal.window.facets.curation.window.explanation.earlier.from.your.agents = suggestions précédentes de tes agents

journal.window.facets.curation.window.explanation.merge.them.into.one.person = fusionner en une seule personne

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = possibles doublons de noms de personnes qui parlent

journal.window.facets.curation.window.explanation.saved.for.some.activities = enregistré pour certaines activités

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = l’action n’a pas abouti. réessaie.

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = les noms ont peu en commun

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = l’entité suggérée n’est plus ici

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = aucune des entités suggérées ici n’est enregistrée comme personne. si l’une d’elles est une personne, définis son type sur personne dans la vue entités.

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = impossible d’accepter pour l’instant.

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = un enregistrement ou une vidéo était en cours de lecture

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = annulation terminée, mais ton journal n’a pas pu confirmer qu’il y réfléchira à nouveau.

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = annulation terminée. ton journal y réfléchira à nouveau sans cette modification.

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = ce que tu acceptes est conservé comme ton propre récit.

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = tu as accepté, puis annulé

journal.window.facets.curation.window.explanation.you.kept.them.separate = tu les as gardées à part

journal.window.facets.curation.window.explanation.your.account.of.it = ton récit

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = ton journal n’a pas répondu. c’est peut-être déjà fait. réessayer ne le fera pas deux fois.

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = ton journal n’a pas répondu. c’est peut-être déjà accepté. réessayer ne l’acceptera pas deux fois.

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = ton journal va y réfléchir à nouveau comme à quelque chose que tu as regardé ou écouté, sans que quelqu’un d’autre y prenne part.

journal.window.facets.experiences.action.add = ajouter

journal.window.facets.experiences.action.back.to.list = retour à la liste

journal.window.facets.experiences.action.cancel = annuler

journal.window.facets.experiences.action.done = terminé

journal.window.facets.experiences.action.edit = modifier

journal.window.facets.experiences.action.edit.activities = ajouter ou retirer des activités

journal.window.facets.experiences.action.hide = masquer

journal.window.facets.experiences.action.load.more = charger les expériences précédentes

journal.window.facets.experiences.action.new = nouvelle expérience

journal.window.facets.experiences.action.open.in.activities = ouvrir dans les activités

journal.window.facets.experiences.action.open.photo = ouvrir la photo

journal.window.facets.experiences.action.open.transcripts = ouvrir dans souvenirs

journal.window.facets.experiences.action.remove = retirer

journal.window.facets.experiences.action.save.changes = enregistrer les modifications

journal.window.facets.experiences.action.share = partager

journal.window.facets.experiences.action.show.hidden = afficher les expériences masquées

journal.window.facets.experiences.action.stop.showing.hidden = ne plus afficher les expériences masquées

journal.window.facets.experiences.action.undo = annuler

journal.window.facets.experiences.action.unhide = afficher à nouveau

journal.window.facets.experiences.activities.alike = certaines de ces activités se ressemblent, tu ne peux donc pas les retirer ici. regarde la journée pour voir ce qui s’y trouve.

journal.window.facets.experiences.activities.cross.helper = affiche les activités d’autres facettes qui sont proches dans le temps. cette expérience reste dans { $facet_name }.

journal.window.facets.experiences.activities.cross.toggle = inclure les activités d’autres facettes

journal.window.facets.experiences.activities.heading = activités de cette expérience

journal.window.facets.experiences.activities.included = activités incluses

journal.window.facets.experiences.activities.nearby.cross = activités proches dans le temps, toutes facettes confondues

journal.window.facets.experiences.activities.nearby.empty.cross = aucune autre activité proche dans le temps dans tes facettes.

journal.window.facets.experiences.activities.nearby.empty.facet = aucune autre activité proche dans le temps dans { $facet_name }.

journal.window.facets.experiences.activities.nearby.facet = activités proches dans le temps dans { $facet_name }

journal.window.facets.experiences.activities.remove.note = si tu retires une activité, ton journal ne la rajoute pas automatiquement.

journal.window.facets.experiences.detail.not.found = cette expérience est introuvable dans ton journal. tu peux en choisir une autre dans la liste.

journal.window.facets.experiences.activities.update.error = impossible de mettre à jour les activités. rien n’a changé.

journal.window.facets.experiences.create.day = jour

journal.window.facets.experiences.create.error = impossible de créer cette expérience. rien n’a changé.

journal.window.facets.experiences.create.facet = facette

journal.window.facets.experiences.create.fold.summary = { $quantity ->
    [one] { $count } activité provenant de { $source }, de { $start } à { $end }
    [many] { $count } d’activités provenant de { $source }, de { $start } à { $end }
   *[other] { $count } activités provenant de { $source }, de { $start } à { $end }
}

journal.window.facets.experiences.create.heading = nouvelle expérience

journal.window.facets.experiences.create.no.activities = aucune activité trouvée ce jour-là.

journal.window.facets.experiences.create.optional.placeholder = laisse ce champ vide pour que ton journal le rédige

journal.window.facets.experiences.create.pick.activities = choisir les activités à regrouper

journal.window.facets.experiences.create.submit = créer l’expérience

journal.window.facets.experiences.create.summary.optional = résumé (facultatif)

journal.window.facets.experiences.create.title.optional = titre (facultatif)

journal.window.facets.experiences.create.validation.pick = choisis au moins une activité pour commencer une expérience.

journal.window.facets.experiences.cue.edited = modifiée par toi

journal.window.facets.experiences.cue.hidden = masquée

journal.window.facets.experiences.cue.shared.by = partagée par { $name }

journal.window.facets.experiences.day.show.all = afficher tous les jours

journal.window.facets.experiences.detail.placeholder = choisis une expérience pour lire ses moments et les activités qui la composent.

journal.window.facets.experiences.edit.helper = les champs que tu modifies restent tels que tu les as écrits tant que leurs activités restent dans cette expérience.

journal.window.facets.experiences.edit.save.error = impossible d’enregistrer tes modifications. rien n’a changé.

journal.window.facets.experiences.empty.all.body = ton journal regroupe les épisodes marquants une fois la journée terminée. tu peux aussi regrouper les activités de ton choix en une expérience.

journal.window.facets.experiences.empty.all.heading = aucune expérience pour l’instant

journal.window.facets.experiences.empty.day.create = en créer une à partir des activités de ce jour

journal.window.facets.experiences.empty.day.heading = aucune expérience ce jour-là

journal.window.facets.experiences.empty.day.none.body = si des activités arrivent pour cette journée, les épisodes marquants apparaîtront ici.

journal.window.facets.experiences.empty.day.none.heading = aucune expérience ni activité ce jour-là

journal.window.facets.experiences.empty.day.view.activities = voir les activités

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
        [one] { $count } activité reste dans "activités". ton journal ne crée des expériences que pour les épisodes marquants. tu peux aussi en commencer une.
        [many] { $count } d’activités restent dans "activités". ton journal ne crée des expériences que pour les épisodes marquants. tu peux aussi en commencer une.
       *[other] { $count } activités restent dans "activités". ton journal ne crée des expériences que pour les épisodes marquants. tu peux aussi en commencer une.
    }

journal.window.facets.experiences.empty.facet.body = tu peux parcourir les expériences d’autres facettes.

journal.window.facets.experiences.empty.facet.heading = aucune expérience dans { $facet_name }

journal.window.facets.experiences.empty.facet.show.all = afficher toutes les facettes

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = l’accès de cette personne a été retiré. ton journal n’a pas pu confirmer que ses souvenirs partagés ont été retirés du groupe. choisis à nouveau "retirer" pour terminer.

journal.window.facets.experiences.error.account.cant.make.change.space = ce compte ne peut pas apporter cette modification à cet espace.

journal.window.facets.experiences.error.account.host.returned.different.photo = ton journal n’a pas pu vérifier la photo auprès de l’hébergeur de ton compte Atmosphere.

journal.window.facets.experiences.error.account.member.space = ton compte n’est pas membre de cet espace.

journal.window.facets.experiences.error.another.sharing.change.still.progress = une autre modification du partage est encore en cours.

journal.window.facets.experiences.error.check.experience.being.updated = ton journal n’a pas pu vérifier si l’expérience est en cours de mise à jour.

journal.window.facets.experiences.error.choose.between.one.people = choisis entre une et 100 personnes.

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = choisis un nom de groupe de 120 caractères maximum.

journal.window.facets.experiences.error.choose.much.experience.share = choisis quelle partie de l’expérience partager.

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = choisis une seule personne ou donne un nom au groupe.

journal.window.facets.experiences.error.choose.someone.other.than.own.account = choisis un compte autre que le tien.

journal.window.facets.experiences.error.choose.someone.remove = choisis une personne à retirer.

journal.window.facets.experiences.error.confirm.access.space = ton journal n’a pas pu confirmer qui a accès à cet espace.

journal.window.facets.experiences.error.confirm.change.account.host = ton journal n’a pas pu confirmer la modification auprès de l’hébergeur de ton compte.

journal.window.facets.experiences.error.confirm.photo.reached.account.host = ton journal n’a pas pu confirmer que la photo est arrivée chez l’hébergeur de ton compte.

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = ton journal n’a pas pu confirmer le retrait de tes souvenirs partagés. le lien est toujours là.

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = ton journal n’a pas pu confirmer si l’espace a été créé. réessaie pour terminer la liaison.

journal.window.facets.experiences.error.experience.changed.being.shared = l’expérience a changé pendant le partage.

journal.window.facets.experiences.error.experience.no.visible.activities.share = cette expérience n’a aucune activité visible à partager.

journal.window.facets.experiences.error.find.account = ton journal n’a pas pu trouver ce compte.

journal.window.facets.experiences.error.find.experience = ton journal n’a pas pu trouver cette expérience.

journal.window.facets.experiences.error.find.group.member = ton journal n’a pas pu trouver ce membre du groupe.

journal.window.facets.experiences.error.find.link = ton journal n’a pas pu trouver ce lien.

journal.window.facets.experiences.error.find.shared.memory = ton journal n’a pas pu trouver ce souvenir partagé.

journal.window.facets.experiences.error.finish.request = ton journal n’a pas pu terminer la demande.

journal.window.facets.experiences.error.finish.signing.out = ton journal n’a pas pu terminer la déconnexion.

journal.window.facets.experiences.error.forget.sign = ton journal n’a pas pu oublier ta connexion.

journal.window.facets.experiences.error.group.choose.space = ce groupe répertorie plusieurs espaces de souvenirs partagés. utilise le lien de l’espace que tu veux.

journal.window.facets.experiences.error.group.no.listing = ce groupe n’a encore répertorié aucun espace de souvenirs partagés.

journal.window.facets.experiences.error.group.sign.in = reconnecte-toi à Atmosphere pour que ton journal puisse vérifier qui peut lire les souvenirs de ce groupe.

journal.window.facets.experiences.error.invalid.experience.time = heure de l’expérience invalide.

journal.window.facets.experiences.error.invalid.experience.time.range = plage horaire de l’expérience invalide.

journal.window.facets.experiences.error.invite.name.shared.memory.space = cette invitation n’indique pas d’espace de souvenirs partagés.

journal.window.facets.experiences.error.invite.valid.space.address = cette invitation ne contient pas d’adresse d’espace valide.

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = un élément de cette expérience a changé. rouvre le panneau de partage.

journal.window.facets.experiences.error.link.sharing.access = ce lien n’a pas d’accès au partage.

journal.window.facets.experiences.error.only.person.started.group.change.members = seule la personne qui a créé ce groupe peut en changer les membres.

journal.window.facets.experiences.error.open.connection = ton journal n’a pas pu ouvrir sa connexion.

journal.window.facets.experiences.error.open.sharing.settings = ton journal n’a pas pu ouvrir ses paramètres de partage.

journal.window.facets.experiences.error.open.sign.callback = impossible de lancer la connexion. réessaie de te connecter.

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = cette page de souvenirs partagés n’est plus disponible.

journal.window.facets.experiences.error.photo.available = cette photo n’est pas disponible dans ton journal.

journal.window.facets.experiences.error.prepare.photo.sharing = ton journal n’a pas pu préparer cette photo pour le partage.

journal.window.facets.experiences.error.read.experience = ton journal n’a pas pu lire cette expérience.

journal.window.facets.experiences.error.read.or.save.sharing.settings = ton journal n’a pas pu lire ni enregistrer tes paramètres de partage.

journal.window.facets.experiences.error.read.received.memories = ton journal n’a pas pu lire ses souvenirs reçus.

journal.window.facets.experiences.error.read.selected.photo = ton journal n’a pas pu lire la photo choisie.

journal.window.facets.experiences.error.read.share.date = ton journal n’a pas pu lire la date du partage.

journal.window.facets.experiences.error.read.share.settings = ton journal n’a pas pu lire les paramètres du partage.

journal.window.facets.experiences.error.read.sign = ton journal n’a pas pu lire ta connexion.

journal.window.facets.experiences.error.received.photo.match.shared.memory = une photo reçue ne correspondait pas au souvenir partagé.

journal.window.facets.experiences.error.remove.received.copy = ton journal n’a pas pu retirer la copie reçue.

journal.window.facets.experiences.error.renew.sign.account.host = ton journal n’a pas pu renouveler ta connexion auprès de l’hébergeur de ton compte.

journal.window.facets.experiences.error.save.received.memory = ton journal n’a pas pu enregistrer un souvenir reçu.

journal.window.facets.experiences.error.save.received.photo = ton journal n’a pas pu enregistrer une photo reçue.

journal.window.facets.experiences.error.sign.account.you.used.link = connecte-toi au compte que tu as utilisé pour ce lien.

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = connecte-toi à ton compte Atmosphere pour effectuer cette modification.

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = connecte-toi au compte Atmosphere que tu as utilisé pour ce lien afin que ton journal puisse finir de retirer la copie partagée.

journal.window.facets.experiences.error.space.exists.confirm.access = l’espace existe. ton journal n’a pas pu confirmer qui y a accès. réessaie avec les mêmes personnes pour terminer la liaison.

journal.window.facets.experiences.error.space.exists.confirm.group.name = l’espace existe. ton journal n’a pas pu confirmer son nom de groupe. réessaie avec le même nom et les mêmes personnes pour finir de mettre le groupe en place.

journal.window.facets.experiences.error.space.host.different.access.settings = l’espace chez ton hébergeur a des paramètres d’accès différents.

journal.window.facets.experiences.error.space.publish.access.settings = cet espace ne publie pas ses paramètres d’accès.

journal.window.facets.experiences.error.start.sign = ton journal n’a pas pu lancer la connexion.

journal.window.facets.experiences.error.start.sign.account.host = ton journal n’a pas pu lancer la connexion auprès de cet hébergeur.

journal.window.facets.experiences.error.verify.account = ton journal n’a pas pu vérifier ce compte.

journal.window.facets.experiences.error.verify.member.space = ton journal n’a pas pu vérifier un membre de cet espace.

journal.window.facets.experiences.error.verify.person.started.space = ton journal n’a pas pu vérifier la personne qui a créé cet espace.

journal.window.facets.experiences.error.verify.read.space = ton journal n’a pas pu vérifier qui peut lire cet espace.

journal.window.facets.experiences.error.verify.senders.account.name = ton journal n’a pas pu vérifier le nom du compte de l’expéditeur.

journal.window.facets.experiences.error.verify.shared.memory = ton journal n’a pas pu vérifier qui a partagé ce souvenir.

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = ton journal n’a pas pu confirmer le retrait. il réessaiera.

journal.window.facets.experiences.field.moments = moments

journal.window.facets.experiences.field.summary = résumé

journal.window.facets.experiences.field.time = heure

journal.window.facets.experiences.field.time.end = heure de fin

journal.window.facets.experiences.field.title = titre

journal.window.facets.experiences.field.what.happened = ce qui s’est passé

journal.window.facets.experiences.group.add = ajouter des personnes par leur identifiant Atmosphere

journal.window.facets.experiences.group.name = nom du groupe

journal.window.facets.experiences.group.name.help = tout le monde dans le groupe voit ce nom.

journal.window.facets.experiences.group.roster.note = tout le monde dans le groupe peut voir qui d’autre en fait partie et partager ses propres expériences ici.

journal.window.facets.experiences.group.submit = créer le groupe

journal.window.facets.experiences.group.title = créer un groupe

journal.window.facets.experiences.heading = expériences

journal.window.facets.experiences.heading.moments = moments

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
        [one] { $count } expérience masquée
        [many] { $count } d’expériences masquées
       *[other] { $count } expériences masquées
    }

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
        [one] affichage de { $count } expérience masquée
        [many] affichage de { $count } d’expériences masquées
       *[other] affichage de { $count } expériences masquées
    }

journal.window.facets.experiences.hide.error = impossible de masquer cette expérience. rien n’a changé.

journal.window.facets.experiences.hold.kept = conservé tel que tu l’as écrit

journal.window.facets.experiences.hold.release = laisser ton journal réécrire

journal.window.facets.experiences.hold.release.confirm.action.moment = réécrire le moment enregistré

journal.window.facets.experiences.hold.release.confirm.action.summary = réécrire le résumé enregistré

journal.window.facets.experiences.hold.release.confirm.action.title = réécrire le titre enregistré

journal.window.facets.experiences.hold.release.confirm.body.moment = ton journal remplacera le texte du moment que tu as enregistré par une nouvelle version. tu ne peux pas annuler cette réécriture.

journal.window.facets.experiences.hold.release.confirm.body.summary = ton journal remplacera le résumé que tu as enregistré par un nouveau résumé. tu ne peux pas annuler cette réécriture.

journal.window.facets.experiences.hold.release.confirm.body.title = ton journal remplacera le titre que tu as enregistré par un nouveau titre. tu ne peux pas annuler cette réécriture.

journal.window.facets.experiences.hold.release.confirm.cancel = garder mon texte

journal.window.facets.experiences.hold.release.confirm.title.moment = laisser ton journal réécrire ce moment ?

journal.window.facets.experiences.hold.release.confirm.title.summary = laisser ton journal réécrire ce résumé ?

journal.window.facets.experiences.hold.release.confirm.title.title = laisser ton journal réécrire ce titre ?

journal.window.facets.experiences.hold.release.receipt.moment = nouvelle version du moment en attente. la mise à jour se fait en arrière-plan.

journal.window.facets.experiences.hold.release.receipt.summary = nouveau résumé en attente. la mise à jour se fait en arrière-plan.

journal.window.facets.experiences.hold.release.receipt.title = nouveau titre en attente. la mise à jour se fait en arrière-plan.

journal.window.facets.experiences.invite.back = revenir au partage de "{ $title }"

journal.window.facets.experiences.invite.body = envoie le lien comme tu échanges d’habitude avec cette personne. il s’ouvre dans son journal ou dans toute app qui lit les souvenirs partagés.

journal.window.facets.experiences.invite.copy = copier le lien

journal.window.facets.experiences.invite.heading = envoyer ce lien à { $name }

journal.window.facets.experiences.invite.more = autres façons de l’ouvrir

journal.window.facets.experiences.invite.more.body = c’est l’adresse de l’espace. tout journal ou toute app qui lit les souvenirs partagés peut l’ouvrir à partir de cette adresse.

journal.window.facets.experiences.invite.privacy = le lien ouvre une page sur solstone.app, mais la partie qui nomme ton espace reste dans le navigateur de l’autre personne, donc sol pbc n’en prend jamais connaissance.

journal.window.facets.experiences.join.action = rejoindre

journal.window.facets.experiences.join.body = tu verras ce que { $name } partage dans "partagées avec toi". rejoindre l’espace ne partage aucune de tes expériences.

journal.window.facets.experiences.join.body.someone = tu verras ce que cette personne partage dans "partagées avec toi". rejoindre l’espace ne partage aucune de tes expériences.

journal.window.facets.experiences.join.done = tu fais partie de l’espace. ce que { $name } partage apparaît dans "partagées avec toi".

journal.window.facets.experiences.join.from = cette invitation vient de { $account }.

journal.window.facets.experiences.join.later = pas maintenant

journal.window.facets.experiences.join.open = ouvrir "partagées avec toi"

journal.window.facets.experiences.join.paste.help = colle ce qu’on t’a envoyé : un lien d’invitation commençant par { $invite_prefix }, une adresse d’espace commençant par { $space_prefix }, ou l’identifiant ou le DID d’un groupe.

journal.window.facets.experiences.join.paste.invalid = ce n’est ni un lien d’invitation, ni une adresse d’espace, ni l’identifiant ou le DID d’un groupe. vérifie ce qu’on t’a envoyé.

journal.window.facets.experiences.join.paste.label = lien d’invitation, adresse de l’espace ou identifiant du groupe

journal.window.facets.experiences.join.paste.open = ouvrir l’invitation

journal.window.facets.experiences.join.shareback = tu peux aussi partager tes expériences avec { $name } ici quand tu le souhaites.

journal.window.facets.experiences.join.signin = pour rejoindre l’espace, connecte-toi d’abord avec ton compte Atmosphere.

journal.window.facets.experiences.join.title = { $name } veut partager des expériences avec toi

journal.window.facets.experiences.join.title.someone = quelqu’un veut partager des expériences avec toi

journal.window.facets.experiences.join.who = dans cet espace

journal.window.facets.experiences.link.close.group = fermer ce groupe

journal.window.facets.experiences.link.close.group.body = tout ce que tu y as partagé est retiré. plus personne ne peut rien y ajouter. les copies déjà reçues restent chez leurs destinataires.

journal.window.facets.experiences.link.handle = son identifiant Atmosphere

journal.window.facets.experiences.link.handle.help = demande-lui son identifiant. il ressemble à une adresse web.

journal.window.facets.experiences.link.handle.placeholder = par exemple, rosaline.verona.example

journal.window.facets.experiences.link.leave.group = quitter ce groupe

journal.window.facets.experiences.link.leave.group.body = tes expériences sont retirées du groupe et tu ne reçois plus celles des autres. les copies déjà reçues restent chez leurs destinataires.

journal.window.facets.experiences.link.notfound = impossible de trouver { $handle }. vérifie l’orthographe auprès de la personne.

journal.window.facets.experiences.link.shareback = permettre à cette personne de partager aussi ses expériences ici

journal.window.facets.experiences.link.shareback.help = son journal ou son app peut ajouter à cet espace. tu vois ainsi ce que la personne partage.

journal.window.facets.experiences.link.shared.list = ce que tu as partagé ici

journal.window.facets.experiences.link.shared.none = rien pour l’instant.

journal.window.facets.experiences.link.title = lier quelqu’un

journal.window.facets.experiences.link.unlink = supprimer le lien avec { $name }

journal.window.facets.experiences.link.unlink.body = tout ce que tu as partagé avec { $name } est retiré de ton espace. les copies déjà reçues restent chez { $name }.

journal.window.facets.experiences.load.error = impossible de charger les expériences. recharge pour réessayer.

journal.window.facets.experiences.loading = chargement des expériences…

journal.window.facets.experiences.loading.more = chargement des expériences précédentes…

journal.window.facets.experiences.media.photo.alt = photo de ce moment

journal.window.facets.experiences.member.add = ajouter une personne

journal.window.facets.experiences.member.add.help = une personne que tu ajoutes peut voir tout ce qui est déjà partagé ici.

journal.window.facets.experiences.member.can.see = peut voir

journal.window.facets.experiences.member.can.share = peut voir et partager

journal.window.facets.experiences.member.heading = dans cet espace

journal.window.facets.experiences.member.remove = retirer

journal.window.facets.experiences.member.remove.body = cette personne ne reçoit plus les nouvelles expériences du groupe ni leurs mises à jour. elle garde ce qu’elle a déjà.

journal.window.facets.experiences.member.remove.title = retirer { $name } de { $group } ?

journal.window.facets.experiences.member.you = toi

journal.window.facets.experiences.meta.moments.count = { $quantity ->
        [one] { $count } moment
        [many] { $count } de moments
       *[other] { $count } moments
    }

journal.window.facets.experiences.meta.photos.count = { $quantity ->
        [one] { $count } photo
        [many] { $count } de photos
       *[other] { $count } photos
    }

journal.window.facets.experiences.meta.about = sujets : { $names }

journal.window.facets.experiences.meta.with = avec { $people }

journal.window.facets.experiences.moment.add = ajouter un moment

journal.window.facets.experiences.moment.from = issu de "{ $activity }"

journal.window.facets.experiences.moment.move.down = déplacer le moment vers le bas

journal.window.facets.experiences.moment.move.up = déplacer le moment vers le haut

journal.window.facets.experiences.moment.photo.attach = joindre

journal.window.facets.experiences.moment.photo.attached = jointe

journal.window.facets.experiences.moment.photos.empty = aucune photo jointe aux activités de cette expérience.

journal.window.facets.experiences.moment.photos.label = photos de ce moment

journal.window.facets.experiences.moment.remove = retirer le moment

journal.window.facets.experiences.people.account = ton compte Atmosphere

journal.window.facets.experiences.people.account.none = le partage utilise ton compte Atmosphere. connecte-toi ici et ton journal conserve la connexion.

journal.window.facets.experiences.people.account.renew = reconnecte-toi au plus tard le { $date } pour continuer à partager.

journal.window.facets.experiences.people.account.signed = connexion active : { $handle }

journal.window.facets.experiences.people.account.signin = se connecter avec Atmosphere

journal.window.facets.experiences.people.account.signout = se déconnecter

journal.window.facets.experiences.people.detail.placeholder = choisis une personne ou un groupe pour voir ce que tu partages avec cette personne ou ce groupe.

journal.window.facets.experiences.people.empty.detail = une fois que tu as établi un lien avec quelqu’un ou créé un groupe, ce que tu partages avec cette personne ou ce groupe s’affiche ici.

journal.window.facets.experiences.people.empty.groups = aucun groupe pour l’instant.

journal.window.facets.experiences.people.empty.people = aucune personne liée pour l’instant.

journal.window.facets.experiences.people.groups = groupes

journal.window.facets.experiences.people.join.invite = rejoindre depuis une invitation

journal.window.facets.experiences.people.link.person = lier quelqu’un

journal.window.facets.experiences.people.people = personnes

journal.window.facets.experiences.people.row.invited = invitation du { $date }

journal.window.facets.experiences.people.start.group = créer un groupe

journal.window.facets.experiences.people.unbuilt = cette version ne propose pas encore les personnes et les groupes.

journal.window.facets.experiences.preview.made.from = issue de

journal.window.facets.experiences.preview.parts = { $quantity ->
        [one] { $count } segment
        [many] { $count } de segments
       *[other] { $count } segments
    }

journal.window.facets.experiences.preview.with = avec { $names }

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
        [one] masquer son segment
        [many] masquer ses segments
       *[other] masquer ses segments
    }

journal.window.facets.experiences.prov.parts.show = { $quantity ->
        [one] afficher son segment
        [many] afficher ses { $count } de segments
       *[other] afficher ses { $count } segments
    }

journal.window.facets.experiences.provenance.helper = ouvre une activité pour voir tous ses détails, ou va directement à un segment de transcription.

journal.window.facets.experiences.provenance.summary = { $quantity ->
        [one] d’après { $count } activité
        [many] d’après { $count } d’activités
       *[other] d’après { $count } activités
    }

journal.window.facets.experiences.receipt.copied = lien copié.

journal.window.facets.experiences.receipt.linked = lien établi avec { $name }. envoie le lien à cette personne pour qu’elle retrouve ce que tu partages.

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
        [one] expérience partagée avec { $name } sans { $count } des photos que tu as choisies.
        [many] expérience partagée avec { $name } sans { $count } de photos que tu as choisies.
       *[other] expérience partagée avec { $name } sans { $count } des photos que tu as choisies.
    }

journal.window.facets.experiences.receipt.saved = enregistré. { $name } reçoit la nouvelle version.

journal.window.facets.experiences.receipt.shared = expérience partagée avec { $name }. si elle change, la copie de cette personne se met à jour aussi.

journal.window.facets.experiences.receipt.unshared = partage retiré pour { $name }.

journal.window.facets.experiences.received.empty.body = quand une personne avec qui tu as un lien partage une expérience, elle apparaît ici en indiquant qui l’a partagée.

journal.window.facets.experiences.received.empty.heading = rien n’a encore été partagé avec toi

journal.window.facets.experiences.received.footer = { $name } a partagé cette expérience. elle se met à jour si cette personne la modifie.

journal.window.facets.experiences.received.from.group = dans { $group }

journal.window.facets.experiences.received.lost = tu ne fais plus partie de l’espace de { $name }. ce que tu avais déjà reste ici.

journal.window.facets.experiences.received.made.from.help = { $name } a partagé les heures, pas ce qui se dit.

journal.window.facets.experiences.received.no.reshare = tu ne peux pas repartager depuis ton journal les expériences partagées avec toi.

journal.window.facets.experiences.received.private = cette expérience reste à part des tiennes.

journal.window.facets.experiences.received.unbuilt = cette version ne propose pas encore les expériences partagées avec toi.

journal.window.facets.experiences.review.activities = { $quantity ->
        [one] { $count } activité
        [many] { $count } d’activités
       *[other] { $count } activités
    }

journal.window.facets.experiences.scope.activities = { $quantity ->
        [one] { $count } titre d’activité avec ses heures
        [many] { $count } de titres d’activités avec leurs heures
       *[other] { $count } titres d’activités avec leurs heures
    }

journal.window.facets.experiences.scope.all = toutes les facettes

journal.window.facets.experiences.scope.facet = affichage de { $facet_name }

journal.window.facets.experiences.scope.moments = { $quantity ->
        [one] { $count } moment
        [many] { $count } de moments
       *[other] { $count } moments
    }

journal.window.facets.experiences.scope.people = { $quantity ->
        [one] { $count } personne
        [many] { $count } de personnes
       *[other] { $count } personnes
    }

journal.window.facets.experiences.scope.photos = { $quantity ->
        [one] { $count } photo
        [many] { $count } de photos
       *[other] { $count } photos
    }

journal.window.facets.experiences.scope.places = { $quantity ->
        [one] { $count } lieu
        [many] { $count } de lieux
       *[other] { $count } lieux
    }

journal.window.facets.experiences.shared.action.another = partager avec une autre personne

journal.window.facets.experiences.shared.action.change = modifier

journal.window.facets.experiences.shared.action.review = vérifier

journal.window.facets.experiences.shared.action.unshare = retirer le partage

journal.window.facets.experiences.shared.heading = partagée avec

journal.window.facets.experiences.shared.left.out = { $quantity ->
        [one] { $count } élément exclu
        [many] { $count } d’éléments exclus
       *[other] { $count } éléments exclus
    }

journal.window.facets.experiences.shared.state.ok = à jour

journal.window.facets.experiences.shared.state.review = en attente de ta vérification

journal.window.facets.experiences.shared.state.review.body = une partie de cette expérience est en attente : { $parts }. rien de cette partie ne va à { $name } tant que tu ne l’as pas vérifiée.

journal.window.facets.experiences.shared.state.signin = se reconnecter

journal.window.facets.experiences.shared.state.signin.body = connecte-toi au compte Atmosphere utilisé pour ce lien afin de terminer le partage.

journal.window.facets.experiences.shared.state.updating = mise à jour en cours

journal.window.facets.experiences.shared.state.updating.body = ton journal réécrit des parties de cette expérience. { $name } reçoit la nouvelle version quand c’est terminé.

journal.window.facets.experiences.shared.state.waiting = en attente d’envoi

journal.window.facets.experiences.shared.state.waiting.body = tes choix sont enregistrés. ton journal réessaiera.

journal.window.facets.experiences.shared.tier.full = vue d’ensemble, moments, photos et activités

journal.window.facets.experiences.shared.tier.moments = vue d’ensemble, moments et photos

journal.window.facets.experiences.shared.tier.overview = vue d’ensemble uniquement

journal.window.facets.experiences.sheet.act.goes = ce que reçoit { $name }

journal.window.facets.experiences.sheet.act.goes.heading = son titre, "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
        [one] le début et la fin de { $count } segment
        [many] le début et la fin de chacun de ses { $count } de segments
       *[other] le début et la fin de chacun de ses { $count } segments
    }

journal.window.facets.experiences.sheet.act.goes.times = quand elle a eu lieu, { $time }

journal.window.facets.experiences.sheet.act.hide = masquer ce qui est partagé

journal.window.facets.experiences.sheet.act.show = afficher ce qui est partagé

journal.window.facets.experiences.sheet.act.stays = reste dans ton journal

journal.window.facets.experiences.sheet.action.retry = réessayer

journal.window.facets.experiences.sheet.custody = l’expérience passe de ton journal à ton compte Atmosphere, dans un espace pour les personnes à qui tu donnes accès. sol pbc ne la voit jamais.

journal.window.facets.experiences.sheet.custody.hosts = les espaces ne sont pas chiffrés de bout en bout. l’hébergeur de ton compte Atmosphere, et les hébergeurs des personnes avec qui tu partages, peuvent lire ce qui y est stocké, comme c’est le cas pour tes publications.

journal.window.facets.experiences.sheet.custody.more = comment ça marche

journal.window.facets.experiences.sheet.custody.signed = ton journal écrit lui-même l’élément en se connectant en ton nom. rien ne passe par sol pbc en chemin.

journal.window.facets.experiences.sheet.custody.unshare = quand tu retires le partage, l’élément est retiré de l’espace et les apps des destinataires le retirent à leur prochaine vérification. une copie déjà reçue peut rester chez la personne qui l’a.

journal.window.facets.experiences.sheet.edit.words = tu veux changer le texte ? { $edit_start }modifie l’expérience{ $edit_end }. toutes les personnes avec qui elle est partagée reçoivent les modifications.

journal.window.facets.experiences.sheet.error.send = impossible de confirmer que la modification est arrivée sur ton compte Atmosphere. tes choix sont toujours là. réessaie.

journal.window.facets.experiences.sheet.group.activities = activités

journal.window.facets.experiences.sheet.group.members = { $quantity ->
        [one] { $count } personne
        [many] { $count } de personnes
       *[other] { $count } personnes
    }

journal.window.facets.experiences.sheet.group.moments = moments

journal.window.facets.experiences.sheet.group.about = sujets

journal.window.facets.experiences.sheet.group.people = personnes

journal.window.facets.experiences.sheet.group.photos = photos

journal.window.facets.experiences.sheet.group.places = lieux

journal.window.facets.experiences.sheet.named = { $first } figure toujours dans { $where }.

journal.window.facets.experiences.sheet.named.fix.activity = pour que le nom n’apparaisse pas dans les activités, exclus cette activité.

journal.window.facets.experiences.sheet.named.fix.words = pour changer le texte, modifie l’expérience.

journal.window.facets.experiences.sheet.pane.choose = choisir

journal.window.facets.experiences.sheet.pane.preview = aperçu

journal.window.facets.experiences.sheet.photo.help = les photos sont partagées sans leur localisation ni les détails de l’appareil photo.

journal.window.facets.experiences.sheet.place.help = seul le nom du lieu est partagé, sans point sur une carte.

journal.window.facets.experiences.sheet.preview = ce que verra { $name }

journal.window.facets.experiences.sheet.preview.help = voici ce que reçoit { $name }, en plus des détails présents dans l’élément ci-dessous, comme les noms complets, les heures exactes et ton fuseau horaire. l’affichage dépend de son app.

journal.window.facets.experiences.sheet.preview.none = ce que les destinataires verront

journal.window.facets.experiences.sheet.preview.record = voir l’élément lui-même

journal.window.facets.experiences.sheet.review.heading = en attente de ta vérification

journal.window.facets.experiences.sheet.review.help = choisis ce que tu veux partager avec { $name }. tout ce que tu laisses décoché reste exclu.

journal.window.facets.experiences.sheet.scope = { $name } reçoit le titre, le résumé, le moment où c’est arrivé et { $parts }.

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
        [one] { $count } élément exclu.
        [many] { $count } d’éléments exclus.
       *[other] { $count } éléments exclus.
    }

journal.window.facets.experiences.sheet.scope.only = { $name } reçoit le titre, le résumé et le moment où c’est arrivé.

journal.window.facets.experiences.sheet.signin.action = se connecter avec Atmosphere

journal.window.facets.experiences.sheet.signin.body = connecte-toi avec un compte Bluesky ou un compte Atmosphere compatible pour partager des expériences. ton journal se connecte directement et conserve la connexion.

journal.window.facets.experiences.sheet.signin.heading = se connecter pour partager

journal.window.facets.experiences.sheet.submit = partager avec { $name }

journal.window.facets.experiences.sheet.submit.none = partager

journal.window.facets.experiences.sheet.submit.update = enregistrer pour { $name }

journal.window.facets.experiences.sheet.them = cette personne

journal.window.facets.experiences.sheet.tier = niveau de détail

journal.window.facets.experiences.sheet.tier.full = vue d’ensemble, moments, photos et activités

journal.window.facets.experiences.sheet.tier.full.help.times = ce niveau ajoute, pour chaque activité à l’origine de l’expérience, son titre et ses heures de début et de fin, ainsi que celles de ses segments. le contenu des activités reste dans ton journal.

journal.window.facets.experiences.sheet.tier.moments = vue d’ensemble, moments et photos

journal.window.facets.experiences.sheet.tier.moments.help = ce niveau ajoute chaque moment et les photos que tu as choisies pour ce moment.

journal.window.facets.experiences.sheet.tier.overview = vue d’ensemble uniquement

journal.window.facets.experiences.sheet.tier.overview.help = le titre, le résumé, le moment où c’est arrivé et les personnes et lieux que tu décides d’inclure.

journal.window.facets.experiences.sheet.title = partager cette expérience

journal.window.facets.experiences.sheet.validation.pick = choisis d’abord avec qui partager.

journal.window.facets.experiences.sheet.whats.in = contenu du partage

journal.window.facets.experiences.sheet.whats.in.help = tout ce que tu exclus reste exclu, même si cette expérience est mise à jour.

journal.window.facets.experiences.sheet.with = avec

journal.window.facets.experiences.sheet.with.already = déjà partagée

journal.window.facets.experiences.sheet.with.empty = tu n’as encore établi aucun lien. lie une personne ou crée un groupe, puis partage ici avec cette personne ou ce groupe.

journal.window.facets.experiences.sheet.with.link = lier quelqu’un

journal.window.facets.experiences.sheet.with.unbuilt = cette version ne permet pas encore de lier des personnes et des groupes. tu peux quand même choisir le contenu du partage et en voir un aperçu.

journal.window.facets.experiences.signin.failed = la connexion n’a pas abouti. réessaie ou vérifie ton identifiant ou ton hébergeur.

journal.window.facets.experiences.signin.open = rouvrir la page de connexion

journal.window.facets.experiences.signin.paste.body = si ton navigateur est sur un autre ordinateur, copie l’adresse où il arrive après la connexion, même si la page ne se charge pas, puis colle-la ici.

journal.window.facets.experiences.signin.paste.label = adresse de retour

journal.window.facets.experiences.signin.paste.more = ton navigateur est sur un autre ordinateur ?

journal.window.facets.experiences.signin.paste.submit = terminer la connexion

journal.window.facets.experiences.signin.waiting = termine la connexion sur la page qui s’est ouverte. cet écran continue tout seul quand tu as fini.

journal.window.facets.experiences.signin.where.help = facultatif. laisse vide pour te connecter sur { $default_host }, ou saisis ton identifiant ou l’adresse de ton serveur personnel.

journal.window.facets.experiences.signin.where.label = ton identifiant ou ton serveur

journal.window.facets.experiences.social.error = impossible de joindre ton compte Atmosphere. réessaie dans un instant.

journal.window.facets.experiences.source.unknown = une source inconnue

journal.window.facets.experiences.tab.people = personnes et groupes

journal.window.facets.experiences.tab.received = partagées avec toi

journal.window.facets.experiences.tab.yours = les tiennes

journal.window.facets.experiences.tip.body = une expérience réunit une ou plusieurs activités issues d’une conversation, d’une sortie ou d’une période de travail marquante. les autres restent dans les activités. tu peux aussi regrouper celles de ton choix en une expérience.

journal.window.facets.experiences.tip.dismiss = compris

journal.window.facets.experiences.tip.heading = ce que sont les expériences

journal.window.facets.experiences.tip.schematic.activities = activités (plages de temps distinctes dans une facette)

journal.window.facets.experiences.tip.schematic.ex1 = 17 h 40 · courses

journal.window.facets.experiences.tip.schematic.ex2 = 19 h 15 · discussion au dîner

journal.window.facets.experiences.tip.schematic.ex3 = 19 h 20 · photo à table

journal.window.facets.experiences.tip.schematic.exp.meta = 2 moments · 1 photo

journal.window.facets.experiences.tip.schematic.exp.title = dîner entre voisins

journal.window.facets.experiences.tip.schematic.experience = expérience

journal.window.facets.experiences.unhide.error = impossible d’afficher à nouveau cette expérience. rien n’a changé.

journal.window.facets.experiences.unshare.body = l’expérience est retirée de ton espace. l’app de l’autre personne la retire à sa prochaine vérification. une copie déjà reçue peut rester chez cette personne.

journal.window.facets.experiences.unshare.confirm = retirer le partage

journal.window.facets.experiences.unshare.keep = continuer le partage

journal.window.facets.experiences.unshare.title = retirer le partage avec { $name } ?

journal.window.facets.experiences.updating.create = rédaction en cours d’une première version à partir des activités que tu as choisies.

journal.window.facets.experiences.updating.plain = mise à jour en cours de cette expérience à partir de ses activités.

journal.window.facets.experiences.updating.with.holds = mise à jour en cours des parties non modifiées à partir des activités. tes modifications restent tant que leurs activités sont là.

journal.window.facets.experiences.where.activity = une activité

journal.window.facets.experiences.where.moment = un moment

journal.window.facets.experiences.where.summary = le résumé

journal.window.facets.experiences.where.title = le titre

journal.window.location.day.area.unnamed = sans ville nommée à proximité ({ $area })

journal.window.location.day.checkin = un check-in { $location }, publié : { $time }.

journal.window.location.day.empty = données de localisation conservées, mais aucun relevé n’a pu recevoir un nom.

journal.window.location.day.heading = localisation le { $date }

journal.window.location.day.instant = à { $time }

journal.window.location.day.moment = { $date } à { $clock }

journal.window.location.day.nearby.list = près de { $leading } et de { $last }

journal.window.location.day.place.context = { $specific } ; { $broader }

journal.window.location.day.place.inside = à { $place } dans { $inside }

journal.window.location.day.place.named = à l’endroit "{ $owner_name }" (un nom que tu as donné) ; { $location }

journal.window.location.day.readings.area = { $quantity ->
        [one] relevés { $area }, { $when } : { $count } relevé de { $device }.
        [many] relevés { $area }, { $when } : { $count } de relevés de { $device }.
       *[other] relevés { $area }, { $when } : { $count } relevés de { $device }.
    }

journal.window.location.day.readings.area.approximate = { $quantity ->
        [one] relevés { $area }, { $when } : { $count } relevé approximatif de { $device }.
        [many] relevés { $area }, { $when } : { $count } de relevés approximatifs de { $device }.
       *[other] relevés { $area }, { $when } : { $count } relevés approximatifs de { $device }.
    }

journal.window.location.day.readings.unlocated = { $quantity ->
        [one] relevés, { $when } : { $count } relevé de { $device }.
        [many] relevés, { $when } : { $count } de relevés de { $device }.
       *[other] relevés, { $when } : { $count } relevés de { $device }.
    }

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
        [one] relevés, { $when } : { $count } relevé approximatif de { $device }.
        [many] relevés, { $when } : { $count } de relevés approximatifs de { $device }.
       *[other] relevés, { $when } : { $count } relevés approximatifs de { $device }.
    }

journal.window.location.day.stay = un séjour déduit par ton journal à partir de { $count } relevés de { $device } { $location }. premier relevé : { $first }, dernier : { $last }.

journal.window.location.day.visit = une visite signalée par { $device } { $location } : { $arrival }, { $departure }.

journal.window.map.accessible.name.edit.this.place = modifier ce lieu

journal.window.map.accessible.name.location.accuracy = précision de localisation

journal.window.map.accessible.name.map = carte

journal.window.map.accessible.name.map.of.the.records.listed.here = carte des éléments listés ici, avec les villes et les frontières

journal.window.map.accessible.name.more.of.your.location = plus de ta localisation

journal.window.map.accessible.name.other.weeks.and.this.month = les autres semaines et ce mois-ci

journal.window.map.accessible.name.the.day.in.order = la journée dans l’ordre

journal.window.map.accessible.name.the.stops.across.the.day.shown = arrêts de la journée dans la liste ci-dessous

journal.window.map.accessible.name.visits.and.stays.across.the.day = visites et séjours au fil de la journée

journal.window.map.accessible.name.zoom = zoom

journal.window.map.accessible.name.zoom.in = zoom avant

journal.window.map.accessible.name.zoom.out = zoom arrière

journal.window.map.accuracy.download.button = télécharger { $size }

journal.window.map.accuracy.download.explanation = le fichier de{ $slot1 }{ $size }{ $slot2 }sur { $slot3 } est le même pour tout le monde. le télécharger ne révèle rien de tes déplacements. ton ordinateur recherche les noms.

journal.window.map.accuracy.download.progress = téléchargement de la précision de localisation :{ $slot1 }{ $received }{ $slot2 }sur{ $slot3 }{ $total }. ton journal reste utilisable pendant le téléchargement.

journal.window.map.accuracy.explanation.names = une visite signalée par ton téléphone porte le nom des lieux compris dans sa marge d’erreur, comme "près de { $slot1 }".

journal.window.map.accuracy.explanation.outlines = une visite signalée par ton téléphone porte le nom du bâtiment, du parc ou du campus où elle a eu lieu et des lieux compris dans sa marge d’erreur, par exemple "à { $slot1 }" ou "près de { $slot2 }".

journal.window.map.accuracy.offered.names = avec la précision de localisation, une visite signalée par ton téléphone porte le nom des lieux compris dans sa marge d’erreur : "près de { $slot1 }".

journal.window.map.accuracy.offered.outlines = avec la précision de localisation, une visite signalée par ton téléphone porte le nom du bâtiment, du parc ou du campus où elle a eu lieu, ainsi que celui des lieux compris dans la marge d’erreur du téléphone : "à { $slot1 }", "près de { $slot2 }".

journal.window.map.accuracy.remove.effect = cela libère { $storage }. les lieux reprennent le nom de la ville voisine.

journal.window.map.accuracy.status.verification.unavailable = impossible de vérifier les données de précision installées

journal.window.map.accuracy.storage.insufficient = espace libre insuffisant : la précision de localisation nécessite { $required_storage } libres, plus une marge.

journal.window.map.accuracy.update.available = la précision de localisation est activée. une version plus récente est prête à télécharger depuis updates.solstone.app : { $size }.

journal.window.map.area.label.at.place = à{ $slot1 }{ $name }

journal.window.map.area.label.inside = dans{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = dans{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = près de{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = près de{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = un lieu sans ville nommée à proximité

journal.window.map.attribution.base = villes : { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · frontières : Natural Earth

journal.window.map.attribution.outlines = villes : { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · frontières : Natural Earth · lieux et contours : { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = villes : { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · frontières : Natural Earth · lieux : { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = effacer

journal.window.map.button.label.download.again = télécharger à nouveau

journal.window.map.button.label.fit = ajuster

journal.window.map.button.label.remove.location.accuracy = retirer la précision de localisation

journal.window.map.button.label.save = enregistrer

journal.window.map.button.label.show.on.the.map = afficher sur la carte

journal.window.map.button.label.update = mettre à jour

journal.window.map.calendar.day.name = { $state ->
        [stops] { $date }, arrêts
        [elsewhere] { $date }, arrêts ailleurs : { $places }
        [no-stops] { $date }, aucun arrêt
        [no-location] { $date }, aucune donnée de localisation conservée
        [unreadable] { $date }, données de localisation illisibles
        [kept] { $date }, données de localisation conservées
       *[unknown] { $date }, { $state_label }
    }

journal.window.map.calendar.day.name.selected = { $state ->
        [stops] { $date }, arrêts, avec un arrêt dans la zone choisie
        [elsewhere] { $date }, arrêts ailleurs : { $places }, avec un arrêt dans la zone choisie
        [no-stops] { $date }, aucun arrêt, avec un arrêt dans la zone choisie
        [no-location] { $date }, aucune donnée de localisation conservée, avec un arrêt dans la zone choisie
        [unreadable] { $date }, données de localisation illisibles, avec un arrêt dans la zone choisie
        [kept] { $date }, données de localisation conservées, avec un arrêt dans la zone choisie
       *[unknown] { $date }, { $state_label }, avec un arrêt dans la zone choisie
    }

journal.window.map.calendar.group.accessible.name = jours du mois :{ $slot1 }{ $month }. utilise les touches fléchées pour changer de jour.

journal.window.map.calendar.location.kept = données de localisation conservées

journal.window.map.calendar.location.none = aucune donnée de localisation conservée

journal.window.map.calendar.stops.elsewhere = arrêts ailleurs

journal.window.map.calendar.stops.here = arrêts ici

journal.window.map.calendar.stops.none = aucun arrêt

journal.window.map.count.area = { $quantity ->
        [one] { $count } zone
        [many] { $count } de zones
       *[other] { $count } zones
    }

journal.window.map.count.day = { $quantity ->
    [one] { $count } jour
    [many] { $count } de jours
    *[other] { $count } jours
    }

journal.window.map.count.night = { $quantity ->
        [one] { $count } nuit
        [many] { $count } de nuits
       *[other] { $count } nuits
    }

journal.window.map.count.reading = { $quantity ->
        [one] { $count } relevé
        [many] { $count } de relevés
       *[other] { $count } relevés
    }

journal.window.map.count.spot = { $quantity ->
    [one] { $count } endroit
    [many] { $count } d’endroits
   *[other] { $count } endroits
}

journal.window.map.count.visit = { $quantity ->
        [one] { $count } visite
        [many] { $count } de visites
       *[other] { $count } visites
    }

journal.window.map.date.long = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.map.date.short = { $day }{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }{ $month }{ $slot2 }{ $year }
journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }à{ $slot2 }{ $last }

journal.window.map.day.location.none = aucune localisation du { $date } dans ton journal. la localisation était peut-être en pause ou coupée, ou le téléphone n’a peut-être pas pu joindre ton journal. ton journal ne peut pas trancher.

journal.window.map.device.android.phone = téléphone { $slot1 }

journal.window.map.device.android.tablet = tablette { $slot1 }

journal.window.map.device.detail.tier.balanced = niveau de détail dans l’app solstone : { $level_start }lieux + déplacements{ $level_end }.

journal.window.map.device.detail.tier.full = niveau de détail dans l’app solstone : { $level_start }vue complète{ $level_end }.

journal.window.map.device.detail.tier.light = niveau de détail dans l’app solstone : { $level_start }lieux uniquement{ $level_end }.

journal.window.map.device.from = de{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = de ton téléphone android

journal.window.map.device.from.android.phone.named = de ton téléphone android ({ $device_name })

journal.window.map.device.from.android.tablet = de ta tablette android

journal.window.map.device.from.android.tablet.named = de ta tablette android ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
        [one] de ton check-in
        [many] de tes check-ins
       *[other] de tes check-ins
    }

journal.window.map.device.from.ipad = de ton ipad

journal.window.map.device.from.ipad.named = de ton ipad ({ $device_name })

journal.window.map.device.from.iphone = de ton iphone

journal.window.map.device.from.iphone.named = de ton iphone ({ $device_name })

journal.window.map.device.from.phone = de ton téléphone

journal.window.map.device.from.phone.named = de ton téléphone ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
        [one] de ta photo
        [many] de tes photos
       *[other] de tes photos
    }

journal.window.map.device.from.tablet = de ta tablette

journal.window.map.device.from.tablet.named = de ta tablette ({ $device_name })

journal.window.map.device.from.watch = de ta montre

journal.window.map.device.from.watch.named = de ta montre ({ $device_name })

journal.window.map.device.interrupted.android.phone = { $quantity ->
        [one] ton téléphone android a signalé { $count } interruption de la localisation ce jour-là.
        [many] ton téléphone android a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ton téléphone android a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.android.phone.twice = ton téléphone android a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.android.tablet = { $quantity ->
        [one] ta tablette android a signalé { $count } interruption de la localisation ce jour-là.
        [many] ta tablette android a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ta tablette android a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.android.tablet.twice = ta tablette android a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.ipad = { $quantity ->
        [one] ton ipad a signalé { $count } interruption de la localisation ce jour-là.
        [many] ton ipad a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ton ipad a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.ipad.twice = ton ipad a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.iphone = { $quantity ->
        [one] ton iphone a signalé { $count } interruption de la localisation ce jour-là.
        [many] ton iphone a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ton iphone a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.iphone.twice = ton iphone a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.phone = { $quantity ->
        [one] ton téléphone a signalé { $count } interruption de la localisation ce jour-là.
        [many] ton téléphone a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ton téléphone a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.phone.twice = ton téléphone a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.tablet = { $quantity ->
        [one] ta tablette a signalé { $count } interruption de la localisation ce jour-là.
        [many] ta tablette a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ta tablette a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.tablet.twice = ta tablette a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.unknown = { $quantity ->
        [one] ton appareil ({ $device }) a signalé { $count } interruption de la localisation ce jour-là.
        [many] ton appareil ({ $device }) a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ton appareil ({ $device }) a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.unknown.twice = ton appareil ({ $device }) a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.interrupted.watch = { $quantity ->
        [one] ta montre a signalé { $count } interruption de la localisation ce jour-là.
        [many] ta montre a signalé { $count } d’interruptions de la localisation ce jour-là.
       *[other] ta montre a signalé { $count } interruptions de la localisation ce jour-là.
    }

journal.window.map.device.interrupted.watch.twice = ta montre a signalé deux interruptions de la localisation ce jour-là.

journal.window.map.device.phone = téléphone

journal.window.map.device.possessive = ton appareil{ $slot1 }({ $device })

journal.window.map.device.possessive.named = ton appareil{ $slot1 }({ $device }){ $slot2 }"{ $name }"

journal.window.map.device.precision.off = la localisation précise est désactivée pour solstone sur ton appareil ({ $device }). ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.android.phone = la localisation précise est désactivée pour solstone sur ton téléphone android. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.android.tablet = la localisation précise est désactivée pour solstone sur ta tablette android. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.ipad = la localisation précise est désactivée pour solstone sur ton ipad. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.iphone = la localisation précise est désactivée pour solstone sur ton iphone. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.phone = la localisation précise est désactivée pour solstone sur ton téléphone. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.tablet = la localisation précise est désactivée pour solstone sur ta tablette. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.precision.off.watch = la localisation précise est désactivée pour solstone sur ta montre. ses relevés indiquent la ville, pas le bâtiment.

journal.window.map.device.stay.android.phone = un séjour déduit par ton journal à partir des relevés de ton téléphone android

journal.window.map.device.stay.android.phone.named = un séjour déduit par ton journal à partir des relevés de ton téléphone android ({ $device_name })

journal.window.map.device.stay.android.tablet = un séjour déduit par ton journal à partir des relevés de ta tablette android

journal.window.map.device.stay.android.tablet.named = un séjour déduit par ton journal à partir des relevés de ta tablette android ({ $device_name })

journal.window.map.device.stay.ipad = un séjour déduit par ton journal à partir des relevés de ton ipad

journal.window.map.device.stay.ipad.named = un séjour déduit par ton journal à partir des relevés de ton ipad ({ $device_name })

journal.window.map.device.stay.iphone = un séjour déduit par ton journal à partir des relevés de ton iphone

journal.window.map.device.stay.iphone.named = un séjour déduit par ton journal à partir des relevés de ton iphone ({ $device_name })

journal.window.map.device.stay.phone = un séjour déduit par ton journal à partir des relevés de ton téléphone

journal.window.map.device.stay.phone.named = un séjour déduit par ton journal à partir des relevés de ton téléphone ({ $device_name })

journal.window.map.device.stay.tablet = un séjour déduit par ton journal à partir des relevés de ta tablette

journal.window.map.device.stay.tablet.named = un séjour déduit par ton journal à partir des relevés de ta tablette ({ $device_name })

journal.window.map.device.stay.watch = un séjour déduit par ton journal à partir des relevés de ta montre

journal.window.map.device.stay.watch.named = un séjour déduit par ton journal à partir des relevés de ta montre ({ $device_name })

journal.window.map.device.tablet = tablette

journal.window.map.device.visit.android.phone = une visite signalée par ton téléphone android

journal.window.map.device.visit.android.phone.named = une visite signalée par ton téléphone android ({ $device_name })

journal.window.map.device.visit.android.tablet = une visite signalée par ta tablette android

journal.window.map.device.visit.android.tablet.named = une visite signalée par ta tablette android ({ $device_name })

journal.window.map.device.visit.ipad = une visite signalée par ton ipad

journal.window.map.device.visit.ipad.named = une visite signalée par ton ipad ({ $device_name })

journal.window.map.device.visit.iphone = une visite signalée par ton iphone

journal.window.map.device.visit.iphone.named = une visite signalée par ton iphone ({ $device_name })

journal.window.map.device.visit.phone = une visite signalée par ton téléphone

journal.window.map.device.visit.phone.named = une visite signalée par ton téléphone ({ $device_name })

journal.window.map.device.visit.tablet = une visite signalée par ta tablette

journal.window.map.device.visit.tablet.named = une visite signalée par ta tablette ({ $device_name })

journal.window.map.device.visit.watch = une visite signalée par ta montre

journal.window.map.device.visit.watch.named = une visite signalée par ta montre ({ $device_name })

journal.window.map.disclosure.label.how.places.are.worked.out = comment les lieux sont déterminés

journal.window.map.disclosure.label.how.the.month.is.drawn = comment la carte du mois est tracée

journal.window.map.disclosure.label.how.this.is.drawn = comment cette carte est tracée

journal.window.map.disclosure.label.licences = licences

journal.window.map.disclosure.label.why.these.words = pourquoi ces mots

journal.window.map.entry.area.town.away.reason = { $town }, à { $distance }, est la ville qui représente le mieux cette zone.

journal.window.map.entry.checkin.within.inside.place = la position du check-in se situe dans un rayon de { $margin }, et tout ce périmètre se trouve dans { $place }.

journal.window.map.entry.checkin.within.near.place = { $place } est à { $distance } ; la position du check-in se situe dans un rayon de { $margin }.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) est à { $distance } ; la position du check-in se situe dans un rayon de { $margin }.

journal.window.map.entry.checkin.margin.too.wide = le lieu de ce check-in peut être toute une ville ou une zone entière, trop large pour nommer un bâtiment ou les lieux à proximité.

journal.window.map.entry.checkin.within = la position du check-in, avec sa marge d’erreur, se trouve dans { $area }.

journal.window.map.entry.lines.unreadable = { $quantity ->
        [one] { $count } ligne que ton journal n’a pas pu lire
        [many] { $count } de lignes que ton journal n’a pas pu lire
       *[other] { $count } lignes que ton journal n’a pas pu lire
    }

journal.window.map.entry.margin.within = toute cette zone se trouve dans { $area }.

journal.window.map.entry.open.arrival = jusqu’à { $departure }, arrivée inconnue

journal.window.map.entry.open.departure = depuis { $arrival }, aucun départ signalé

journal.window.map.entry.photo.within.inside.place = la position de la photo se situe dans un rayon de { $margin }, et tout ce périmètre se trouve dans { $place }.

journal.window.map.entry.photo.within.near.place = { $place } est à { $distance } ; la position de la photo se situe dans un rayon de { $margin }.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) est à { $distance } ; la position de la photo se situe dans un rayon de { $margin }.

journal.window.map.entry.photo.within.too.wide = la position de la photo se situe dans un rayon de { $margin }, trop large pour nommer un bâtiment ou les lieux à proximité.

journal.window.map.entry.photo.within = la position de la photo, avec sa marge d’erreur, se trouve dans { $area }.

journal.window.map.entry.precision.approximate = approximatif

journal.window.map.entry.readings.rough = { $quantity ->
    [one] { $count } est imprécis, avec une marge d’erreur de { $distance } ou plus
    [many] { $count } sont imprécis, chacun avec une marge d’erreur de { $distance } ou plus
   *[other] { $count } sont imprécis, chacun avec une marge d’erreur de { $distance } ou plus
}

journal.window.map.entry.readings.within = chaque relevé ici, marge d’erreur comprise, se trouve dans { $area }.

journal.window.map.entry.reported.visit = une visite signalée{ $slot1 }par{ $slot2 }{ $device }

journal.window.map.entry.stay.within.inside.place = tous ces relevés, marges d’erreur comprises, se trouvent dans un rayon de { $margin } autour de leur centre. le tout se trouve dans { $place }.

journal.window.map.entry.stay.within.near.place = { $place } est à { $distance }. tous ces relevés, marges d’erreur comprises, se trouvent dans un rayon de { $margin } autour de leur centre.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) est à { $distance }. tous ces relevés, marges d’erreur comprises, se trouvent dans un rayon de { $margin } autour de leur centre.

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
        [one] { $count } relevé précis figure pour ce séjour.
        [many] ton journal a déduit ce séjour de { $count } de relevés précis restés dans un rayon de { $distance } du premier pendant au moins cinq minutes. les heures sont celles du premier et du dernier relevé.
       *[other] ton journal a déduit ce séjour de { $count } relevés précis restés dans un rayon de { $distance } du premier pendant au moins cinq minutes. les heures sont celles du premier et du dernier relevé.
    }

journal.window.map.entry.stay.recorded.device = un séjour déduit par ton journal à partir des relevés de { $device }

journal.window.map.entry.stay.within = tous ces relevés, marges d’erreur comprises, se trouvent dans { $area }.

journal.window.map.entry.time.arrival = arrivée :{ $slot1 }{ $time }

journal.window.map.entry.time.departure = départ :{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = arrivée inconnue

journal.window.map.entry.time.missing.departure = aucun départ signalé

journal.window.map.entry.transcripts.segments = { $quantity ->
    [one] ouvrir dans souvenirs : { $count } segment
    [many] ouvrir dans souvenirs : { $count } de segments
   *[other] ouvrir dans souvenirs : { $count } segments
}

journal.window.map.entry.visit.within.inside.place = ton appareil a situé ta position dans un rayon de { $margin }, entièrement compris dans { $place }.

journal.window.map.entry.visit.within.near.place = { $place } est à { $distance }. ton appareil a situé ta position dans un rayon de { $margin }.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) est à { $distance }. ton appareil a situé ta position dans un rayon de { $margin }.

journal.window.map.entry.visit.within.too.wide = ton appareil a situé ta position dans un rayon de { $margin }, trop large pour nommer un bâtiment ou les lieux proches.

journal.window.map.entry.visit.within = la position de ton appareil, marge d’erreur comprise, se trouve dans { $area }.

journal.window.map.field.label.call.it = l’appeler

journal.window.map.field.label.hide.this.place = masquer ce lieu

journal.window.map.field.label.name = nom

journal.window.map.heading.couldn.t.open.this.day.s = impossible d’ouvrir les données de localisation de ce jour.

journal.window.map.heading.no.location.in.your.journal.yet = pas encore de données de localisation dans ton journal

journal.window.map.heading.no.location.kept.for.this.day = aucune donnée de localisation conservée ce jour-là

journal.window.map.label.about.distance = environ { $distance }

journal.window.map.leaflet.zoom.in = Zoom avant

journal.window.map.leaflet.zoom.out = Zoom arrière

journal.window.map.link.label.next.month = mois suivant

journal.window.map.link.label.open.in.transcripts = ouvrir dans souvenirs

journal.window.map.link.label.open.the.day = ouvrir la journée

journal.window.map.link.label.place = lieu

journal.window.map.link.label.places = lieux

journal.window.map.link.label.previous.month = mois précédent

journal.window.map.link.label.the.day = la journée

journal.window.map.link.label.the.week.after = la semaine suivante

journal.window.map.link.label.the.week.before = la semaine précédente

journal.window.map.link.label.this.month = ce mois-ci

journal.window.map.link.label.this.week = cette semaine

journal.window.map.month.area.around = aux alentours de{ $slot1 }{ $name }

journal.window.map.month.area.clipped = seule la partie située en { $month } compte.

journal.window.map.month.area.days.in.month = { $quantity ->
        [one] { $count } jour ce mois-ci
        [many] { $count } de jours ce mois-ci
       *[other] { $count } jours ce mois-ci
    }

journal.window.map.month.area.days.ratio = { $days_with_stops } sur { $days_in_month }

journal.window.map.month.area.days.show.all = { $quantity ->
        [one] afficher { $count } jour
        [many] afficher les { $count } de jours
       *[other] afficher les { $count } jours
    }

journal.window.map.month.area.distance.first = { $direction ->
       *[east] { $distance } à l’est de la première zone de la liste
        [north-east] { $distance } au nord-est de la première zone de la liste
        [north] { $distance } au nord de la première zone de la liste
        [north-west] { $distance } au nord-ouest de la première zone de la liste
        [west] { $distance } à l’ouest de la première zone de la liste
        [south-west] { $distance } au sud-ouest de la première zone de la liste
        [south] { $distance } au sud de la première zone de la liste
        [south-east] { $distance } au sud-est de la première zone de la liste
    }

journal.window.map.month.area.distance.month = { $direction ->
       *[east] { $distance } à l’est de la zone la plus fréquentée
        [north-east] { $distance } au nord-est de la zone la plus fréquentée
        [north] { $distance } au nord de la zone la plus fréquentée
        [north-west] { $distance } au nord-ouest de la zone la plus fréquentée
        [west] { $distance } à l’ouest de la zone la plus fréquentée
        [south-west] { $distance } au sud-ouest de la zone la plus fréquentée
        [south] { $distance } au sud de la zone la plus fréquentée
        [south-east] { $distance } au sud-est de la zone la plus fréquentée
    }

journal.window.map.month.area.distance.trip = { $direction ->
       *[east] { $distance } à l’est de la zone la plus fréquentée de ce voyage
        [north-east] { $distance } au nord-est de la zone la plus fréquentée de ce voyage
        [north] { $distance } au nord de la zone la plus fréquentée de ce voyage
        [north-west] { $distance } au nord-ouest de la zone la plus fréquentée de ce voyage
        [west] { $distance } à l’ouest de la zone la plus fréquentée de ce voyage
        [south-west] { $distance } au sud-ouest de la zone la plus fréquentée de ce voyage
        [south] { $distance } au sud de la zone la plus fréquentée de ce voyage
        [south-east] { $distance } au sud-est de la zone la plus fréquentée de ce voyage
    }

journal.window.map.month.area.live.days = { $quantity ->
        [one] { $name }, { $count } jour ce mois-ci
        [many] { $name }, { $count } de jours ce mois-ci
       *[other] { $name }, { $count } jours ce mois-ci
    }

journal.window.map.month.area.open.stops = { $quantity ->
        [one] { $count } visite n’a pas d’heure d’arrivée ou de départ. sa durée ne compte donc pas dans les heures ni les nuits. son jour compte quand même.
        [many] { $count } de visites n’ont pas d’heure d’arrivée ou de départ. leur durée ne compte donc pas dans les heures ni les nuits. leurs jours comptent quand même.
       *[other] { $count } visites n’ont pas d’heure d’arrivée ou de départ. leur durée ne compte donc pas dans les heures ni les nuits. leurs jours comptent quand même.
    }

journal.window.map.month.area.size = une zone, { $size } de large

journal.window.map.month.areas.list.region = { $quantity ->
        [one] { $count } zone { $area }, par nombre de jours décroissant.
        [many] { $count } de zones { $area }, par nombre de jours décroissant.
       *[other] { $count } zones { $area }, par nombre de jours décroissant.
    }

journal.window.map.month.areas.list.region.home = { $quantity ->
        [one] { $count } zone autour de { $area }, par nombre de jours décroissant.
        [many] { $count } de zones autour de { $area }, par nombre de jours décroissant.
       *[other] { $count } zones autour de { $area }, par nombre de jours décroissant.
    }

journal.window.map.month.areas.list.region.shared = { $quantity ->
        [one] { $count } zone { $area }, toute dans { $region }, par nombre de jours décroissant.
        [many] { $count } de zones { $area }, toutes dans { $region }, par nombre de jours décroissant.
       *[other] { $count } zones { $area }, toutes dans { $region }, par nombre de jours décroissant.
    }

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
        [one] { $count } zone autour de { $area }, toute dans { $region }, par nombre de jours décroissant.
        [many] { $count } de zones autour de { $area }, toutes dans { $region }, par nombre de jours décroissant.
       *[other] { $count } zones autour de { $area }, toutes dans { $region }, par nombre de jours décroissant.
    }

journal.window.map.month.areas.list.trip = { $quantity ->
        [one] { $count } zone du voyage du { $date }, par nombre de jours décroissant.
        [many] { $count } de zones du voyage du { $date }, par nombre de jours décroissant.
       *[other] { $count } zones du voyage du { $date }, par nombre de jours décroissant.
    }

journal.window.map.month.areas.list.trip.shared = { $quantity ->
        [one] { $count } zone du voyage du { $date }, toute dans { $region }, par nombre de jours décroissant.
        [many] { $count } de zones du voyage du { $date }, toutes dans { $region }, par nombre de jours décroissant.
       *[other] { $count } zones du voyage du { $date }, toutes dans { $region }, par nombre de jours décroissant.
    }

journal.window.map.month.areas.live.zoom = { $quantity ->
        [one] zoom sur { $count } zone
        [many] zoom sur { $count } de zones
       *[other] zoom sur { $count } zones
    }

journal.window.map.month.areas.outlined = { $quantity ->
        [one] { $count } zone délimitée
        [many] { $count } de zones délimitées
       *[other] { $count } zones délimitées
    }

journal.window.map.month.areas.outside.show.all = { $quantity ->
        [one] { $count } zone hors de la carte · tout afficher
        [many] { $count } de zones hors de la carte · tout afficher
       *[other] { $count } zones hors de la carte · tout afficher
    }

journal.window.map.month.areas.show.all = { $quantity ->
        [one] afficher { $count } zone
        [many] afficher les { $count } de zones
       *[other] afficher les { $count } zones
    }

journal.window.map.month.day.location.none = aucune localisation du{ $slot1 }{ $date } dans ton journal. elle était peut-être en pause ou coupée, ou le téléphone n’a peut-être pas joint le journal. impossible de trancher.

journal.window.map.month.day.stay.readings = { $quantity ->
        [one] { $count } relevé de ton téléphone figure pour ce séjour
        [many] un séjour déduit par ton journal à partir de { $count } de relevés de ton téléphone
       *[other] un séjour déduit par ton journal à partir de { $count } relevés de ton téléphone
    }

journal.window.map.month.days.show.fewer = afficher moins de jours

journal.window.map.month.explanation.midnight = seul le temps en{ $slot1 }{ $month }{ $slot2 }compte. une visite commencée le{ $slot3 }{ $day }{ $slot4 }{ $previous }{ $slot5 }compte dès minuit.

journal.window.map.month.heading = { $month }{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = affichage de toutes les zones

journal.window.map.month.live.choice.none = aucune sélection

journal.window.map.month.live.fit = carte ajustée

journal.window.map.month.live.showing.choice = affichage de{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = affichage des alentours de { $area }

journal.window.map.month.location.gaps = { $quantity ->
        [one] aucune donnée de localisation conservée pendant { $count } jour.
        [many] aucune donnée de localisation conservée pendant { $count } de jours.
       *[other] aucune donnée de localisation conservée pendant { $count } jours.
    }

journal.window.map.month.map.area.summary = { $shaded_quantity ->
        [one] carte de { $area } : { $shaded_areas } zone ombrée, { $size } de large. la même zone figure dans "zones ce mois-ci".
        [many] carte de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune. les mêmes zones figurent dans "zones ce mois-ci".
       *[other] carte de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune. les mêmes zones figurent dans "zones ce mois-ci".
    }

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
        [one] carte des alentours de { $area } : { $shaded_areas } zone ombrée, { $size } de large. la même zone figure dans "zones ce mois-ci".
        [many] carte des alentours de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune. les mêmes zones figurent dans "zones ce mois-ci".
       *[other] carte des alentours de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune. les mêmes zones figurent dans "zones ce mois-ci".
    }

journal.window.map.month.map.group.summary = { $shaded_quantity ->
        [one] { $area_quantity ->
            [one] carte de { $area } : { $shaded_areas } zone ombrée, { $size } de large, qui contient la zone recensée dans "zones ce mois-ci" ({ $areas }).
            [many] carte de { $area } : { $shaded_areas } zone ombrée, { $size } de large, qui contient les { $areas } de zones recensées dans "zones ce mois-ci".
           *[other] carte de { $area } : { $shaded_areas } zone ombrée, { $size } de large, qui contient les { $areas } zones recensées dans "zones ce mois-ci".
        }
        [many] { $area_quantity ->
            [one] carte de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune, qui contiennent la zone recensée dans "zones ce mois-ci" ({ $areas }).
            [many] carte de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune, qui contiennent les { $areas } de zones recensées dans "zones ce mois-ci".
           *[other] carte de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune, qui contiennent les { $areas } zones recensées dans "zones ce mois-ci".
        }
       *[other] { $area_quantity ->
            [one] carte de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune, qui contiennent la zone recensée dans "zones ce mois-ci" ({ $areas }).
            [many] carte de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune, qui contiennent les { $areas } de zones recensées dans "zones ce mois-ci".
           *[other] carte de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune, qui contiennent les { $areas } zones recensées dans "zones ce mois-ci".
        }
    }

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
        [one] { $area_quantity ->
            [one] carte des alentours de { $area } : { $shaded_areas } zone ombrée, { $size } de large, qui contient la zone recensée dans "zones ce mois-ci" ({ $areas }).
            [many] carte des alentours de { $area } : { $shaded_areas } zone ombrée, { $size } de large, qui contient les { $areas } de zones recensées dans "zones ce mois-ci".
           *[other] carte des alentours de { $area } : { $shaded_areas } zone ombrée, { $size } de large, qui contient les { $areas } zones recensées dans "zones ce mois-ci".
        }
        [many] { $area_quantity ->
            [one] carte des alentours de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune, qui contiennent la zone recensée dans "zones ce mois-ci" ({ $areas }).
            [many] carte des alentours de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune, qui contiennent les { $areas } de zones recensées dans "zones ce mois-ci".
           *[other] carte des alentours de { $area } : { $shaded_areas } de zones ombrées, { $size } de large chacune, qui contiennent les { $areas } zones recensées dans "zones ce mois-ci".
        }
       *[other] { $area_quantity ->
            [one] carte des alentours de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune, qui contiennent la zone recensée dans "zones ce mois-ci" ({ $areas }).
            [many] carte des alentours de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune, qui contiennent les { $areas } de zones recensées dans "zones ce mois-ci".
           *[other] carte des alentours de { $area } : { $shaded_areas } zones ombrées, { $size } de large chacune, qui contiennent les { $areas } zones recensées dans "zones ce mois-ci".
        }
    }

journal.window.map.month.map.nothing.drawn = rien de tracé ici

journal.window.map.month.readings.undrawn = { $quantity ->
        [one] pas tracé : { $count } relevé.
        [many] pas tracé : { $count } de relevés.
       *[other] pas tracé : { $count } relevés.
    }

journal.window.map.month.stops.calendar = { $stops_quantity ->
        [one] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
        [many] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
       *[other] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
    }

journal.window.map.month.stops.glance = { $stops_quantity ->
        [one] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }.
        [many] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }.
       *[other] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }.
    }

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
        [one] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }, dont { $home_days } autour de { $home_area }.
        [many] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }, dont { $home_days } autour de { $home_area }.
       *[other] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }, dont { $home_days } autour de { $home_area }.
    }

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
        [one] { $stops_quantity ->
            [one] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
            [many] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
           *[other] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
        }, dont { $home_days } autour de { $home_area }, et { $trips } voyage à plus de { $distance }.
        [many] { $stops_quantity ->
            [one] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
            [many] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
           *[other] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
        }, dont { $home_days } autour de { $home_area }, et { $trips } de voyages à plus de { $distance }.
       *[other] { $stops_quantity ->
            [one] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
            [many] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
           *[other] jours avec des arrêts : { $days_with_stops } sur { $days_in_month }
        }, dont { $home_days } autour de { $home_area }, et { $trips } voyages à plus de { $distance }.
    }

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
        [one] { $count } lieu que tu as masqué
        [many] { $count } de lieux que tu as masqués
       *[other] { $count } lieux que tu as masqués
    }

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
        [one] { $count } arrêt dont la marge d’erreur dépasse { $margin } ou n’est pas indiquée
        [many] { $count } d’arrêts dont la marge d’erreur dépasse { $margin } ou n’est pas indiquée
       *[other] { $count } arrêts dont la marge d’erreur dépasse { $margin } ou n’est pas indiquée
    }

journal.window.map.month.strip.faded.bar = une barre en dégradé n’a pas d’arrivée ou de départ.

journal.window.map.month.strip.visits.and.stays = barres pleines : arrêts signalés. barres creuses : séjours déduits par ton journal.

journal.window.map.month.time.all.day = toute la journée

journal.window.map.month.time.from = depuis{ $slot1 }{ $time }

journal.window.map.month.time.until = jusqu’à{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = zoom avant.

journal.window.map.months.label.april = avril

journal.window.map.months.label.august = août

journal.window.map.months.label.december = décembre

journal.window.map.months.label.february = février

journal.window.map.months.label.january = janvier

journal.window.map.months.label.july = juillet

journal.window.map.months.label.june = juin

journal.window.map.months.label.march = mars

journal.window.map.months.label.may = mai

journal.window.map.months.label.november = novembre

journal.window.map.months.label.october = octobre

journal.window.map.months.label.september = septembre

journal.window.map.navigation.go.day = aller au { $date }

journal.window.map.navigation.go.month = aller à { $month } { $year }

journal.window.map.option.label.home = domicile

journal.window.map.option.label.nothing = rien

journal.window.map.option.label.work = travail

journal.window.map.place.named.link = un lieu que tu as nommé "{ $name }"

journal.window.map.place.named.reason = tu as nommé ce lieu "{ $name }".

journal.window.map.place.stays.show.more = afficher plus (encore { $remaining })

journal.window.map.place.visibility.hidden = · masqué

journal.window.map.response.accuracy.busy = téléchargement de la précision de localisation déjà en cours.

journal.window.map.response.accuracy.busy.detail = Un téléchargement est en cours

journal.window.map.response.accuracy.download.failed = impossible de télécharger la précision de localisation.

journal.window.map.response.accuracy.not.offered = aucun téléchargement de précision de localisation dans cette version de ton journal.

journal.window.map.response.accuracy.not.offered.detail = Aucun téléchargement proposé

journal.window.map.response.accuracy.remove.failed = impossible de retirer la précision de localisation.

journal.window.map.response.area.unavailable = impossible de lire les noms de lieux fournis avec ton journal.

journal.window.map.response.day.invalid = impossible d’utiliser ce jour.

journal.window.map.response.day.invalid.detail = Jour introuvable

journal.window.map.response.edit.alias = { $slot1 } doit valoir { $slot2 }, { $slot3 } ou { $slot4 }

journal.window.map.response.edit.body = Le corps de la requête doit être un objet { $slot1 }

journal.window.map.response.edit.failed = impossible d’enregistrer cette modification.

journal.window.map.response.edit.hidden = { $slot1 } doit valoir { $slot2 } ou { $slot3 }

journal.window.map.response.edit.invalid = impossible d’utiliser cette modification.

journal.window.map.response.edit.name = { $slot1 } doit être une chaîne ou { $slot2 }

journal.window.map.response.month.invalid = impossible d’utiliser ce mois.

journal.window.map.response.month.invalid.detail = Le mois doit être { $slot1 }

journal.window.map.response.place.unknown = ce lieu ne figure pas dans ton journal.

journal.window.map.response.place.unknown.detail = Lieu introuvable

journal.window.map.section.heading.areas.this.month = zones ce mois-ci

journal.window.map.section.heading.day.by.day = jour par jour

journal.window.map.section.heading.deleting.any.of.this = supprimer tout ou partie de ces données

journal.window.map.section.heading.edit.this.place = modifier ce lieu

journal.window.map.section.heading.location.accuracy = précision de localisation

journal.window.map.section.heading.the.day.in.order = la journée dans l’ordre

journal.window.map.section.heading.the.map = la carte

journal.window.map.section.heading.the.month.at.a.glance = le mois en un coup d’œil

journal.window.map.section.heading.visits.and.stays.here = visites et séjours ici

journal.window.map.status.text.couldn.t.open.this.month.s = impossible d’ouvrir les données de localisation de ce mois.

journal.window.map.text.loading = chargement en cours…

journal.window.map.text.loading.this.day.s.location = chargement de la localisation de ce jour…

journal.window.map.text.loading.your.journal.s.location = chargement de la localisation de ton journal…

journal.window.map.time.since = à partir de { $start }

journal.window.map.time.until = jusqu’à { $end }

journal.window.map.visible.text.a.hidden.place.is.off.the = un lieu masqué est hors de la carte. ton journal l’omet de ce qu’il écrit sur l’endroit où tu étais chaque jour : dans la recherche, pour les agents connectés et dans les activités. les nouveaux résumés quotidiens aussi.

journal.window.map.visible.text.a.place.is.a.spot.your = un lieu est un endroit où ton téléphone a signalé une visite ou est resté à deux dates distinctes, assez près pour n’en faire qu’un. aucun lieu ne vient de la localisation approximative.

journal.window.map.visible.text.a.place.lasts.as.long.as = un lieu dure tant qu’il reste un segment dont il est issu. supprime ces segments dans la vue souvenirs, et le lieu disparaît avec son nom.

journal.window.map.visible.text.a.place.starts.from.visits.within = un lieu naît de visites ou séjours à deux dates ou plus, à { $near } au plus les uns des autres et à plus de { $apart } de tout autre lieu. les suivants à { $near } au plus s’y ajoutent. un séjour ou une visite avec plus de { $near } de marge d’erreur ne crée ni ne rejoint jamais un lieu.

journal.window.map.visible.text.a.place.you.hid.isn.t = un lieu masqué n’apparaît pas sur la carte. ses visites restent dans la liste de chaque jour.

journal.window.map.visible.text.a.stay.is.worked.out.within = un séjour est déduit de relevés précis espacés de cinq minutes au plus et restés à { $distance } au plus du premier pendant au moins cinq minutes. les relevés approximatifs ne forment jamais un séjour. ses heures sont celles du premier et du dernier relevé.

journal.window.map.visible.text.a.stop.at.one.of.your.places = un arrêt à l’un de tes lieux est tracé à cet endroit. un lieu n’est donc jamais partagé entre deux zones. un arrêt dont la marge d’erreur n’est pas signalée, ou dépasse { $margin }, n’est pas tracé, ni le temps entre les arrêts.

journal.window.map.visible.text.also.in.this.area = aussi dans cette zone

journal.window.map.visible.text.checking.location.accuracy.before.using.it = vérification de la précision de localisation avant usage. tu peux continuer à utiliser ton journal.

journal.window.map.visible.text.days.here = jours ici

journal.window.map.visible.text.days.with.a.stop = jours avec un arrêt

journal.window.map.visible.text.each.area.is.about.across = chaque zone fait environ { $distance } de large. elle inclut les arrêts signalés et tout séjour déduit par ton journal.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = chaque élément ci-dessus s’ouvre dans la vue souvenirs, où tu supprimes ses segments comme les autres. un segment supprimé disparaît de la vue carte et de la recherche.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = barres pleines : arrêts signalés. barres creuses : séjours déduits par ton journal. choisis un jour pour voir ses relevés.

journal.window.map.visible.text.for.readings.the.times.are.the = pour les relevés, les heures sont celles du premier et du dernier de la ligne. elles ne disent pas combien de temps tu étais quelque part.

journal.window.map.visible.text.hidden = masqué

journal.window.map.visible.text.hours.are.shown.for.one.area = les heures sont affichées pour une zone à la fois, quand le début et la fin sont connus. elles ne sont pas additionnées entre zones, car deux signalements peuvent situer la même heure dans deux zones.

journal.window.map.visible.text.hours.with.both.ends.known = heures dont le début et la fin sont connus

journal.window.map.visible.text.location.accuracy.is.on = la précision de localisation est activée.

journal.window.map.visible.text.location.accuracy.is.unavailable = la précision de localisation est indisponible.

journal.window.map.visible.text.location.may.have.been.paused.or = la localisation était peut-être en pause ou coupée, ou le téléphone n’a peut-être pas joint ton journal. ton journal ne peut pas trancher.

journal.window.map.visible.text.location.was.kept.this.day.but = données de localisation conservées ce jour-là, sans arrêt.

journal.window.map.visible.text.named.features.only.streets.not.shown = seuls les éléments nommés apparaissent. les rues ne s’affichent pas.

journal.window.map.visible.text.nights = nuits

journal.window.map.visible.text.no.location.kept.for.this.day = aucune donnée de localisation conservée ce jour-là.

journal.window.map.visible.text.no.location.kept.for.this.month = aucune donnée de localisation conservée ce mois-ci.

journal.window.map.visible.text.no.places.yet = aucun lieu pour l’instant.

journal.window.map.visible.text.no.stops.to.draw.this.month = aucun arrêt à tracer ce mois-ci.

journal.window.map.visible.text.not.drawn.here = pas tracé ici :

journal.window.map.visible.text.nothing.drawn.here = · rien de tracé ici

journal.window.map.visible.text.on.the.map.a.run.of = sur la carte, une série de relevés précis devient un seul point, celui du milieu. la journée ne ressemble donc pas à un trajet. la liste compte chaque relevé.

journal.window.map.visible.text.saved = enregistré.

journal.window.map.visible.text.shades.run.from.day.lightest.through = les cinq nuances indiquent le nombre de jours avec un arrêt ici. les tranches sont : 1 jour, 2 à 3 jours, 4 à 7 jours, 8 à 14 jours et 15 jours ou plus.

journal.window.map.visible.text.show.fewer = afficher moins

journal.window.map.visible.text.stops = arrêts

journal.window.map.visible.text.stops.in.order = arrêts dans l’ordre

journal.window.map.visible.text.that.change.couldn.t.be.saved = impossible d’enregistrer cette modification.

journal.window.map.visible.text.the.shade.counts.days.not.hours = la teinte compte les jours, pas les heures. un jour compte une fois par zone, quel que soit le nombre de signalements. une visite compte pour son jour même si l’arrivée ou le départ est inconnu.

journal.window.map.visible.text.the.stops.your.journal.holds.for = arrêts que ton journal garde pour ce mois. la teinte de chaque zone dépend du nombre de jours avec un arrêt.

journal.window.map.visible.text.there.s.no.street.map.a = il n’y a pas de plan des rues. un plan des rues se charge morceau par morceau depuis un service de cartographie, et demander le bon morceau indique à ce service où tu étais.

journal.window.map.visible.text.there.s.no.street.map.the = il n’y a pas de plan des rues. les noms sont fournis avec ton journal ou téléchargés par toi. aucun service de cartographie n’est sollicité.

journal.window.map.visible.text.to.remove.a.visit.or.stay = pour retirer une visite ou un séjour, ouvre sa journée et supprime ses entrées dans la vue souvenirs. un lieu dure tant qu’il reste une visite ou un séjour à cet endroit.

journal.window.map.visible.text.what.you.call.a.place.a = le nom que tu donnes à un lieu, dont "domicile" ou "travail", sert à la recherche et à la réflexion de ton journal. un agent qui peut voir les transcriptions de tout ton journal peut le lire.

journal.window.map.visible.text.where = où

journal.window.map.visible.text.where.starts.around.the.area.within = "où" part de la zone qui compte le plus de jours et inclut chaque arrêt à { $distance } au plus. toute suite de jours avec un arrêt plus éloigné forme un voyage, nommé par ses dates.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = avec la précision de localisation, une visite peut indiquer "près de" pour les lieux compris dans la marge d’erreur de ton téléphone. chaque élément explique son libellé.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = avec la précision de localisation, une visite peut indiquer "à" si toute la marge d’erreur de ton téléphone tient dans le contour du lieu et "près de" pour les lieux dans cette marge. "dans" indique que toute la marge tient dans un contour plus large, un quartier ou une ville. chaque élément explique son libellé.

journal.window.map.visible.text.without.it.a.visit.is.named = sans cette précision, une visite prend le nom de la ville voisine.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = sans la précision de localisation, chaque relevé porte le nom de la ville qui représente le mieux sa zone. ce n’est pas toujours la ville où tu étais. d’où la mention "près de".

journal.window.map.visible.text.you.can.name.a.place.hiding.within = tu peux nommer un lieu, le définir comme domicile ou travail, ou le masquer. si tu le masques, rien à { $distance } au plus de ce lieu n’apparaît sur la carte. ton journal omet ce lieu de ce qu’il écrit sur l’endroit où tu étais chaque jour. la liste du jour continue de l’afficher.

journal.window.map.visible.text.your.journal.couldn.t.read.the = ton journal n’a pas pu lire les données de localisation conservées ce jour-là.

journal.window.map.visible.text.your.journal.draws.this.from.the = ton journal trace cette carte à partir des relevés reçus de ton téléphone et des noms fournis avec le journal ou que tu as téléchargés. aucun service de cartographie n’est sollicité.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = ton téléphone signale souvent une arrivée, puis la visite complète. les deux signalements comptent pour une seule visite.

journal.window.map.week.heading = la semaine du{ $slot1 }{ $date }

journal.window.map.week.readings.without.stops = { $quantity ->
        [one] { $count } relevé, aucune visite ni aucun séjour
        [many] { $count } de relevés, aucune visite ni aucun séjour
       *[other] { $count } relevés, aucune visite ni aucun séjour
    }

journal.window.map.window.explanation.a.place.in.your.journal = un lieu dans ton journal

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = un segment que ton journal n’a pas pu lire

journal.window.map.window.explanation.a.stay.your.journal.worked.out = un séjour déduit par ton journal

journal.window.map.window.explanation.a.visit.your.device.reported = une visite signalée par ton appareil

journal.window.map.window.explanation.a.visit.your.phone.reported = une visite signalée par ton téléphone

journal.window.map.window.explanation.approximate.location.each.reading.is.only = localisation approximative. chaque relevé est précis à quelques kilomètres près, assez pour nommer la ville, mais pas le bâtiment.

journal.window.map.window.explanation.approximate.location.miles = localisation approximative. chaque relevé est précis à quelques miles près, assez pour nommer la ville, mais pas le bâtiment.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = choisis un jour dans le calendrier.

journal.window.map.window.explanation.choose.an.area.on.the.map = choisis une zone sur la carte ou dans la liste, ou un jour dans le calendrier.

journal.window.map.window.explanation.each.bar.is.a.visit.your = chaque barre indique un arrêt signalé.

journal.window.map.window.explanation.from.a.checkin = d’après un check-in

journal.window.map.window.explanation.from.a.photo = d’après une photo
journal.window.map.window.explanation.hidden.from.the.map = masqué sur la carte

journal.window.map.window.explanation.in.the.chosen.area = dans la zone choisie

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = impossible de télécharger la précision de localisation. réessaie plus tard.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = impossible d’enregistrer la précision de localisation dans le dossier de ton journal.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = la précision de localisation n’a pas passé sa vérification. télécharge-la à nouveau avant de l’utiliser.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = la localisation vient de l’app solstone sur ton téléphone une fois que tu l’y actives. tout ce que l’app reçoit va dans ton journal et apparaît ici, jour par jour.

journal.window.map.window.explanation.location.couldn.t.be.read = données de localisation illisibles

journal.window.map.window.explanation.map.fitted.to.these.areas = carte ajustée à ces zones

journal.window.map.window.explanation.margin.of.error.over.or = marge d’erreur supérieure à { $margin } ou non indiquée

journal.window.map.window.explanation.no.named.town.nearby = aucune ville nommée à proximité

journal.window.map.window.explanation.open.it.in.transcripts.to.see = ouvre-le dans la vue souvenirs pour le voir ou le supprimer

journal.window.map.window.explanation.the.area.with.the.most.days = la zone avec le plus de jours

journal.window.map.window.explanation.this.trip.s.busiest.area = la zone la plus fréquentée de ce voyage

journal.window.map.window.explanation.this.version.of.your.journal.has = aucun téléchargement de précision de localisation dans cette version de ton journal.

journal.window.map.window.explanation.tied.for.the.most.days = à égalité pour le plus de jours

journal.window.map.window.explanation.where.two.reports.cover.the.same = quand deux signalements couvrent la même période, les heures ne comptent ce temps qu’une fois.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = ton journal n’a pas pu lire une partie des données de localisation de ce jour.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = ta montre ne donne qu’une localisation approximative. ses relevés nomment donc la ville, pas le bâtiment.

journal.window.entities.detail.tabs.label = sections de la fiche

journal.window.entities.detail.tab.voice = voix

journal.window.entities.detail.tab.manage = gérer

journal.window.entities.detail.hero.clue.badge = indice de facette

journal.window.entities.detail.hero.hidden.title = l’entité { $entity_name } est masquée

journal.window.entities.detail.hero.hidden.body = les notes enregistrées, et les détections de ce nom dans les facettes, restent hors de la recherche, et les agents connectés n’y ont pas accès. afficher l’entité à nouveau les remet en place.

journal.window.entities.detail.hero.id.title = ce nom ressemble à un identifiant

journal.window.entities.detail.hero.id.body = il n’y a pas encore de notes ici. tu peux masquer ce nom, ou

journal.window.entities.detail.hero.duplicate.title = doublon possible : { $other_name }

journal.window.entities.detail.hero.duplicate.review = examiner la fusion

journal.window.entities.detail.loading.named = chargement de { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = les notes restent masquées tant que l’entité { $entity_name } est masquée. réaffiche-la ci-dessus pour les faire revenir.

journal.window.entities.connections.direct.heading = preuves directes ({ $count })

journal.window.entities.connections.calendar.heading = uniquement depuis ton calendrier ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
    [one] { $events } uniquement par événements partagés
    [many] { $events } uniquement par événements partagés
   *[other] { $events } uniquement par événements partagés
}

journal.window.entities.voice.subtitle = l’audio se charge quand tu lis un échantillon. retire tout échantillon qui n’est pas de { $name }.

journal.window.entities.voice.subtitle.unnamed = l’audio se charge quand tu lis un échantillon. retire tout échantillon qui n’a pas sa place ici.

journal.window.entities.voice.play = lire l’échantillon

journal.window.entities.voice.stop = arrêter l’échantillon

journal.window.entities.voice.playing = lecture de l’échantillon…

journal.window.entities.voice.recording.removed = enregistrement retiré de ton journal

journal.window.entities.voice.audio.unavailable = échantillon audio indisponible

journal.window.entities.voice.removed.done = échantillon de voix retiré.

journal.window.entities.curation.notes.edit.helper.multi = cette action met à jour la note dans { $facets }. les mises à jour quotidiennes n’écrasent pas une note que tu as modifiée. relire les jours précédents ne rétablit pas l’ancien texte.

journal.window.entities.curation.notes.hide.toast.multi = note masquée dans { $facets }.

journal.window.entities.curation.notes.keep.effect = cette action garde cette note dans { $keep_facet } et la masque dans { $other_facets }.

journal.window.entities.curation.notes.keep.heading = garder cette note dans une seule facette

journal.window.entities.curation.notes.keep.submit = garder dans { $keep_facet }

journal.window.entities.curation.notes.keep.toast = gardée dans { $keep_facet } ; masquée dans { $other_facets }.

journal.window.entities.curation.notes.menu.keep = garder dans une seule facette…

journal.window.facets.activities.media.action.move = déplacer vers…

journal.window.facets.activities.media.action.move.label.photo = déplacer vers une autre activité : photo, { $time }

journal.window.facets.activities.media.action.move.label.screenshot = déplacer vers une autre activité : capture d’écran, { $time }

journal.window.facets.activities.media.action.remove = retirer

journal.window.facets.activities.media.action.remove.label.photo = retirer la photo, { $time }, de cette activité

journal.window.facets.activities.media.action.remove.label.screenshot = retirer la capture d’écran, { $time }, de cette activité

journal.window.facets.activities.media.action.restore = rétablir

journal.window.facets.activities.media.action.restore.label.photo = rétablir la photo, { $time }, dans cette activité

journal.window.facets.activities.media.action.restore.label.screenshot = rétablir la capture d’écran, { $time }, dans cette activité

journal.window.facets.activities.media.action.undo = annuler

journal.window.facets.activities.media.heading = images

journal.window.facets.activities.media.kind.photo = photo

journal.window.facets.activities.media.kind.screenshot = capture d’écran

journal.window.facets.activities.media.load.failed = impossible de charger l’image

journal.window.facets.activities.media.move.cancel = garder ici

journal.window.facets.activities.media.move.current = actuelle

journal.window.facets.activities.media.move.empty = aucune autre activité proche dans le temps vers laquelle déplacer cette image.

journal.window.facets.activities.media.move.error = impossible de déplacer cette image. réessaie.

journal.window.facets.activities.media.move.filter.empty = aucune activité ne correspond à cette recherche.

journal.window.facets.activities.media.move.filter.label = filtrer les activités

journal.window.facets.activities.media.move.filter.placeholder = rechercher par titre, facette ou heure

journal.window.facets.activities.media.move.group.nearby = proches dans le temps

journal.window.facets.activities.media.move.group.other = autres activités

journal.window.facets.activities.media.move.heading.photo = déplacer la photo ({ $time }) vers une autre activité

journal.window.facets.activities.media.move.heading.screenshot = déplacer la capture d’écran ({ $time }) vers une autre activité

journal.window.facets.activities.media.move.receipt = déplacée vers "{ $activity_title }".

journal.window.facets.activities.media.open.image = afficher en taille réelle

journal.window.facets.activities.media.open.label.photo = ouvrir la photo, { $time }

journal.window.facets.activities.media.open.label.photo.described = ouvrir la photo, { $time } : { $description }

journal.window.facets.activities.media.open.label.screenshot = ouvrir la capture d’écran, { $time }

journal.window.facets.activities.media.open.label.screenshot.described = ouvrir la capture d’écran, { $time } : { $description }

journal.window.facets.activities.media.relation.earlier = plus ancienne

journal.window.facets.activities.media.relation.justafter = juste après

journal.window.facets.activities.media.relation.justbefore = juste avant

journal.window.facets.activities.media.relation.nearby = proche dans le temps

journal.window.facets.activities.media.relation.ownerpinned = ajoutée par toi

journal.window.facets.activities.media.remove.error = impossible de retirer cette image. réessaie.

journal.window.facets.activities.media.remove.receipt.photo = retirée de cette activité. la photo reste dans ton journal.

journal.window.facets.activities.media.remove.receipt.screenshot = retirée de cette activité. la capture d’écran reste dans ton journal.

journal.window.facets.activities.media.removed.moved.to = déplacée vers "{ $activity_title }"

journal.window.facets.activities.media.removed.note = les images retirées restent dans ton journal et ne seront pas de nouveau liées à cette activité, sauf si tu les rétablis.

journal.window.facets.activities.media.removed.summary = { $quantity ->
    [one] { $count } image retirée
    [many] { $count } d’images retirées
   *[other] { $count } images retirées
    }

journal.window.facets.activities.media.restore.error = impossible de rétablir cette image. réessaie.

journal.window.facets.activities.media.restore.receipt = rétablie dans cette activité.

journal.window.facets.activities.media.show.all = { $quantity ->
    [one] afficher { $count } image
    [many] afficher les { $count } d’images
   *[other] afficher les { $count } images
    }

journal.window.facets.activities.media.show.fewer = afficher moins

journal.window.facets.activities.media.time.unknown = sans date

journal.window.facets.activities.media.viewer.label.photo = visionneuse de photos

journal.window.facets.activities.media.viewer.label.screenshot = visionneuse de captures d’écran

journal.window.entities.merge.keep.progress = { $total_quantity ->
        [one] maintien de { $total } paire séparée…
        [many] maintien de { $total } de paires séparées…
       *[other] maintien de { $total } paires séparées…
    }
journal.window.entities.observation.none.with.entity.shared = aucune note sur { $entity_name } ici pour l’instant. les liens ci-dessus proviennent d’évènements partagés.
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
    [one] { $resolved } choix enregistré comme { $candidate_name } ; { $remaining_quantity ->
        [one] { $remaining } restant dans ce groupe.
        [many] { $remaining } restants dans ce groupe.
       *[other] { $remaining } restants dans ce groupe.
    }
    [many] { $resolved } de choix enregistrés comme { $candidate_name } ; { $remaining_quantity ->
        [one] { $remaining } restant dans ce groupe.
        [many] { $remaining } restants dans ce groupe.
       *[other] { $remaining } restants dans ce groupe.
    }
   *[other] { $resolved } choix enregistrés comme { $candidate_name } ; { $remaining_quantity ->
        [one] { $remaining } restant dans ce groupe.
        [many] { $remaining } restants dans ce groupe.
       *[other] { $remaining } restants dans ce groupe.
    }
}
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
    [one] { $resolved } choix enregistré comme { $candidate_name }.
    [many] { $resolved } de choix enregistrés comme { $candidate_name }.
   *[other] { $resolved } choix enregistrés comme { $candidate_name }.
}
journal.window.facets.curation.set.aside.subtitle = traitées ou mises de côté automatiquement. rien ici n’attend de réponse.

journal.window.entities.connections.showing.count = { $shown_quantity ->
    [one] affichage de { $shown } sur { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] affichage de { $shown } sur { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] affichage de { $shown } sur { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
}
journal.window.entities.list.select.page.count = { $total_quantity ->
    [one] tout sélectionner sur cette page ({ $total })
    [many] tout sélectionner sur cette page ({ $total })
   *[other] tout sélectionner sur cette page ({ $total })
}
journal.window.facets.experiences.people.signin.required = connecte-toi avec Atmosphere ci-dessus pour lier une personne ou créer un groupe.

journal.window.entities.linkedin.connected = mise en relation sur LinkedIn le { $day }

journal.window.entities.linkedin.failed = impossible de modifier ça. réessaie.

journal.window.entities.linkedin.heading = de ton importation LinkedIn

journal.window.entities.linkedin.listed.both = LinkedIn indiquait { $title } chez { $company } : { $day }

journal.window.entities.linkedin.listed.one = LinkedIn indiquait { $value } : { $day }

journal.window.entities.linkedin.not.them = ce n’est pas cette personne

journal.window.entities.linkedin.open = ouvrir le jour de la mise en relation

journal.window.entities.linkedin.removed = tu as indiqué que la relation LinkedIn portant ce nom est quelqu’un d’autre.

journal.window.entities.linkedin.undo = annuler

journal.window.entities.detail.aliases.more = { $more_quantity ->
    [one] et { $more } de plus
    [many] et { $more } de plus
   *[other] et { $more } de plus
    }

journal.window.entities.detail.aliases.show.fewer = afficher moins

journal.window.entities.merge.suggestion.facets = dans { $facets }

journal.window.facets.activities.hide.failed = impossible de masquer ceci. l’activité est toujours affichée. réessaie.

journal.window.facets.activities.title.show.all = afficher le titre complet

journal.window.facets.activities.title.show.less = afficher moins

journal.window.facets.activities.unhide.failed = impossible d’afficher ceci à nouveau. l’activité est toujours masquée. réessaie.

journal.window.facets.curation.pair.more = autres enregistrements et détails

journal.window.facets.experiences.empty.day.today = les épisodes marquants d’aujourd’hui apparaissent une fois la journée terminée, ou tu peux en commencer un toi-même.

journal.window.facets.experiences.empty.day.today.heading = aucune expérience aujourd’hui pour l’instant

journal.window.map.disclosure.label.how.nights.are.counted = comment les nuits sont comptées

journal.window.map.place.recorded.range = { $first } – { $last }

journal.window.map.place.recorded.range.today = depuis { $first }

journal.window.map.visible.text.a.night.counts = une nuit compte lorsqu’une visite ou un séjour en un lieu couvre au moins deux heures entre { $from } et { $to }.

journal.window.map.visible.text.one.stop.one.row = quand plusieurs de tes appareils se trouvaient au même arrêt, cela compte pour une seule ligne. les mesures prises à cet endroit à ce moment-là y sont rattachées.

journal.window.entities.delete.erases.when = { $when ->
    [today] s’efface aujourd’hui sauf si tu la récupères.
    [tomorrow] s’efface demain sauf si tu la récupères.
   *[date] s’efface le { $erase_day } sauf si tu la récupères.
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] elles s’effacent aujourd’hui sauf si tu les récupères.
    [tomorrow] elles s’effacent demain sauf si tu les récupères.
   *[date] elles s’effacent le { $erase_day } sauf si tu les récupères.
    }

journal.window.entities.faces.self.chosen.alt = ta photo de profil

journal.window.entities.faces.self.confirmed.lede = tu as choisi cette image comme photo de profil.

journal.window.entities.faces.self.dismissed.lede = tu n’as choisi aucune photo de profil pour toi. si d’autres photos de profil qui pourraient te montrer apparaissent, elles s’afficheront peut-être ici.

journal.window.entities.faces.self.done.chosen = ta photo de profil est enregistrée.

journal.window.entities.faces.self.done.dismissed = aucune photo de profil enregistrée pour toi.

journal.window.entities.faces.self.done.rejected = d’accord, ce n’est pas toi.

journal.window.entities.faces.self.facet.hint = choisir ta photo de profil

journal.window.entities.faces.self.meeting.alt = photo de profil issue d’une réunion du { $day } qui pourrait te montrer

journal.window.entities.faces.self.not.them = ce n’est pas moi

journal.window.entities.faces.self.photo.alt = photo de profil issue d’une photo du { $day } qui pourrait te montrer

journal.window.entities.faces.self.possible.lede = ces photos de profil tirées de tes réunions pourraient te montrer. aucune n’est utilisée tant que tu n’en choisis pas une.

journal.window.entities.faces.self.possible.lede.photos = ces photos de profil tirées de tes réunions ou de tes photos pourraient te montrer. aucune n’est utilisée tant que tu n’en choisis pas une.

journal.window.entities.faces.self.possible.lede.photos.only = ces photos de profil tirées de tes photos pourraient te montrer. aucune n’est utilisée tant que tu n’en choisis pas une.

journal.window.entities.faces.self.possible.title = choisir ta photo de profil

journal.window.entities.faces.self.source.anchored = à côté de ton nom

journal.window.entities.faces.self.source.box = dans ta tuile vidéo

journal.window.entities.faces.self.suggested.title = est-ce que c’est toi ?

journal.window.facets.activities.place.device.then = { $device_name } se trouvait à ce moment-là : { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
    [one] voir l’activité
    [many] voir les activités
   *[other] voir les activités
    }

journal.window.facets.experiences.hide.activities.none = cette expérience est masquée.

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
    [one] cette expérience est masquée. { $count } activité y apparaît encore dans la recherche et pour les agents connectés. tu peux la masquer aussi.
    [many] cette expérience est masquée. { $count } d’activités y apparaissent encore dans la recherche et pour les agents connectés. tu peux les masquer aussi.
   *[other] cette expérience est masquée. { $count } activités y apparaissent encore dans la recherche et pour les agents connectés. tu peux les masquer aussi.
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
    [one] { $sent } partagée · { $got_quantity ->
        [one] { $got } reçue de sa part
        [many] { $got } reçues de sa part
       *[other] { $got } reçues de sa part
    }
    [many] { $sent } partagées · { $got_quantity ->
        [one] { $got } reçue de sa part
        [many] { $got } reçues de sa part
       *[other] { $got } reçues de sa part
    }
   *[other] { $sent } partagées · { $got_quantity ->
        [one] { $got } reçue de sa part
        [many] { $got } reçues de sa part
       *[other] { $got } reçues de sa part
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
    [one] { $people } personne · { $sent_quantity ->
        [one] { $sent } partagée
        [many] { $sent } partagées
       *[other] { $sent } partagées
    }
    [many] { $people } de personnes · { $sent_quantity ->
        [one] { $sent } partagée
        [many] { $sent } partagées
       *[other] { $sent } partagées
    }
   *[other] { $people } personnes · { $sent_quantity ->
        [one] { $sent } partagée
        [many] { $sent } partagées
       *[other] { $sent } partagées
    }
    }

journal.window.facets.experiences.story.none = il n’y a pas de récit ici.

journal.window.facets.experiences.story.waiting = ton journal n’a pas encore écrit ce récit.

journal.window.map.month.choice.trip.dates = lors du voyage ({ $date })

journal.window.map.month.live.zoomed.in = zoom avant effectué

journal.window.map.month.live.zoomed.out = zoom arrière effectué

journal.window.map.time.since.day = à partir du { $start }

journal.window.map.time.until.day = jusqu’au { $end }

journal.window.facets.curation.ambiguity.apply = enregistrer

journal.window.facets.curation.ambiguity.no = non

journal.window.facets.curation.ambiguity.origins = où ces noms sont apparus

journal.window.facets.curation.ambiguity.origins.one = où ce nom est apparu

journal.window.facets.curation.ambiguity.same = est-ce que "{ $ambiguous_name }" et { $candidate_name } désignent la même chose ?

journal.window.facets.curation.ambiguity.same.person = est-ce que "{ $ambiguous_name }" et { $candidate_name } désignent la même personne ?

journal.window.facets.curation.ambiguity.unticked = si tu en coches certains, les autres restent ici pour plus tard.

journal.window.facets.curation.ambiguity.which.names = lesquels de ces noms désignent { $candidate_name } ?

journal.window.facets.curation.ambiguity.which.ticked = quelle proposition correspond aux noms que tu coches ?

journal.window.facets.curation.ambiguity.yes = oui

journal.window.facets.curation.review.lead = les suggestions les plus fortes de ton journal arrivent en premier. les autres peuvent attendre, et rien ne casse si tu n’y réponds jamais.

journal.window.facets.activities.media.fit = adapter à la fenêtre
journal.window.facets.curation.answered.choice = tu as choisi : { $choice }
journal.window.facets.curation.answered.merged = fusionné dans { $name }.
journal.window.map.count.photo = { $quantity ->
    [one] { $count } photo
    [many] { $count } de photos
   *[other] { $count } photos
}
journal.window.map.count.photo.over = { $quantity ->
    [one] { $count } photo sur { $duration }
    [many] { $count } de photos sur { $duration }
   *[other] { $count } photos sur { $duration }
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        [one] { $entries } entrée · date la plus récente : { $day }
        [many] { $entries } d’entrées · date la plus récente : { $day }
        *[other] { $entries } entrées · date la plus récente : { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        [one] ces noms sont les correspondances les plus proches. { $waiting } autre nom suit.
        [many] ces noms sont les correspondances les plus proches. { $waiting } d’autres noms suivent.
        *[other] ces noms sont les correspondances les plus proches. { $waiting } autres noms suivent.
    }

journal.window.facets.experiences.edit.save.changed = cette expérience a changé pendant que tu la modifiais ; tes modifications n’ont pas été enregistrées. ce que tu as écrit est toujours là. copie tout ce que tu veux garder, puis annule et modifie à nouveau.

journal.window.facets.experiences.review.headings = { $quantity ->
        [one] { $count } titre d’activité
        [many] { $count } de titres d’activité
        *[other] { $count } titres d’activité
    }

journal.window.facets.experiences.review.summary = le résumé

journal.window.facets.experiences.review.title = le titre

journal.window.facets.experiences.shared.state.review.sent = une version antérieure de ton journal a peut-être déjà envoyé une partie de ces éléments à { $name }.

journal.window.facets.experiences.sheet.named.fix.photo = pour que le nom n’apparaisse pas dans la description d’une photo, exclus cette photo.

journal.window.facets.experiences.sheet.photo.text = chaque photo est partagée avec la description affichée à côté. si ton journal modifie une description plus tard, la photo est partagée sans cette description jusqu’à ce que tu enregistres ici à nouveau.

journal.window.facets.experiences.sheet.review.headings = le titre d’une activité est envoyé à { $name } quand tu enregistres. pour le changer d’abord, modifie le titre de l’activité. pour ne pas l’envoyer, exclus l’activité.

journal.window.facets.experiences.sheet.review.words = ce texte est envoyé à { $name } quand tu enregistres. pour le changer d’abord, modifie l’expérience.

journal.window.facets.experiences.where.photo = la description d’une photo

journal.window.entities.folder.filter = filtre : { $folder }

journal.window.entities.folder.filter.count = filtre : { $folder } ({ $count })

journal.window.facets.activities.journal.now = le journal indique maintenant : { $text }

journal.window.facets.activities.left.words = ce que tu as saisi

journal.window.facets.activities.linked.day = voir la journée

journal.window.facets.activities.linked.missing = impossible de trouver cette activité dans cette journée. elle a peut-être changé.

journal.window.facets.activities.linked.reason.facet = elle est dans { $facet }, pas dans la facette que tu regardes

journal.window.facets.activities.linked.reason.muted = elle est dans { $facet }, une facette que tu as mise en pause

journal.window.facets.activities.look.empty = rien d’autre n’est écrit sur cette activité.

journal.window.facets.curation.gone = une réponse a déjà été donnée, ou cette suggestion n’est plus proposée.

journal.window.facets.curation.gone.typed = ce que tu avais saisi ici : { $text }

journal.window.facets.curation.look.person = sur { $person_name }

journal.window.facets.experiences.error.share.changed.review = ce partage a changé. ouvre à nouveau le panneau de partage pour le vérifier.

journal.window.facets.experiences.error.share.updated.page = ton journal a été mis à jour. recharge la page et choisis ce que tu veux partager.

journal.window.facets.experiences.shared.state.review.body.more = une partie de cette expérience est en attente : { $parts }. rien de plus de cette partie ne va à { $name } tant que tu ne l’as pas vérifiée.

journal.window.facets.experiences.shared.state.review.deleted = une partie de cette expérience pourrait venir d’un élément supprimé : { $parts }. ton journal l’exclut maintenant de ce que { $name } reçoit, jusqu’à ce qu’il réécrive l’expérience sans ce qui a été supprimé ou que tu vérifies ceci.

journal.window.facets.experiences.shared.state.review.deleted.unsent = une partie de cette expérience pourrait venir d’un élément supprimé : { $parts }. la copie que { $name } possède peut encore inclure cela, tant que ton journal ne peut pas envoyer à nouveau.

journal.window.facets.experiences.sheet.changed.meanwhile = cette expérience a changé pendant que tu liais quelqu’un. tout élément nouveau ou reformulé est décoché au départ. le titre et le résumé sont toujours envoyés ; relis-les donc.

journal.window.facets.experiences.sheet.deleted.heading = pourrait venir d’un élément supprimé

journal.window.facets.experiences.sheet.deleted.title = le titre va toujours à { $name } quand tu enregistres. pour garder celui-ci à l’écart, modifie d’abord le titre de l’expérience, ou ferme sans enregistrer.

journal.window.facets.experiences.sheet.deleted.why = un élément utilisé pour créer cette expérience a été supprimé.

journal.window.facets.experiences.sheet.scope.deleted = le titre pourrait venir d’un élément supprimé.

journal.window.entities.field.label.label = libellé

journal.window.entities.folder.labels.common = libellés communs

journal.window.entities.folder.labels.show.all = afficher les { $count }

journal.window.entities.folder.labels.show.fewer = afficher moins

journal.window.entities.response.label.too.long = limite le libellé à { $maximum } caractères.

journal.window.entities.visible.text.label.hint = un ou deux mots pour décrire qui ou ce que c’est, comme ami, chat ou banque. si ce champ est vide, ton journal peut le remplir, même avec un mot que tu as effacé. ton journal ne modifie jamais un libellé que tu as saisi.

journal.window.map.place.reload = recharger ce lieu

journal.window.map.place.saved.unavailable = enregistré. ton journal n’a pas pu rouvrir ce lieu.

journal.window.map.response.places.unavailable = ton journal n’a pas pu lire ta liste de lieux ; la carte ne peut donc pas savoir lesquels tu as masqués.

journal.window.entities.delete.rest.unanswered = ton journal n’a pas répondu pour le reste ; certaines sont peut-être aussi dans la corbeille. recharge pour vérifier.

journal.window.entities.delete.rest.unanswered.erase = ton journal n’a pas répondu pour le reste ; certaines sont peut-être aussi effacées. recharge pour vérifier.

journal.window.entities.merge.preview.direction.same.name = deux entités nommées { $target_name } n’en forment plus qu’une

journal.window.entities.merge.preview.direction.same.name.linked = { $source_name } et { $target_name } ne forment plus qu’une entité. la seconde garde ses détails.

journal.window.entities.response.candidate.facet.candidate.restore.accepted = tu as déjà accepté cette suggestion, elle ne peut donc pas être restaurée.

journal.window.entities.response.candidate.facet.candidate.restore.failed = impossible de restaurer cette suggestion. réessaie.

journal.window.entities.response.detail.your.own.entity.is.a.person = c’est toi, et ta propre entité est toujours une personne.

journal.window.entities.response.merge.refusal.name.missing = { $name } est introuvable. si tu penses à { $other }, utilise l’identifiant { $id }.

journal.window.entities.response.merge.refusal.no.type = l’une d’elles n’a pas de type ; elle compte donc comme une personne. définis d’abord son type.

journal.window.entities.response.name.shared = plusieurs entités portent le nom { $name }. ouvre celle que tu veux, ou utilise son identifiant : { $ids }

journal.window.entities.trust.merge.action.same.name = fusionner en une seule

journal.window.entities.trust.merge.confirm.same.name = fusionner les deux entités nommées "{ $target_name }" en une seule ? cette action est irréversible. celle que tu as ouverte garde ses détails. leurs autres noms, adresses e-mail, notes, liens vers des facettes, échantillons de voix et photos sont réunis.

journal.window.entities.trust.merge.confirm.same.name.picked = fusionner les deux entités nommées "{ $target_name }" en une seule ? cette action est irréversible. celle que tu as choisie garde ses détails. leurs autres noms, adresses e-mail, notes, liens vers des facettes, échantillons de voix et photos sont réunis.

journal.window.entities.trust.merge.preview.also.joins.same.name = leurs notes, liens vers des facettes, échantillons de voix et photos sont réunis.

journal.window.entities.trust.merge.preview.photo.conflict.same.name = les deux entités ont une photo de profil choisie, donc celle de l’entité ouverte est conservée.

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = les deux entités ont une photo de profil choisie, donc celle de l’entité que tu as choisie est conservée.

journal.window.entities.trust.merge.swap.same.name = garder plutôt les détails de celle-ci

journal.window.entities.trust.merge.swap.same.name.picked = garder plutôt les détails de celle que tu as choisie

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
    [one] { $count } voix sans nom
    [many] { $count } de voix sans nom
   *[other] { $count } voix sans nom
}

journal.window.map.search.unmatched = ton journal n’a pas pu faire correspondre ce résultat de recherche à un endroit précis sur la carte. voici toute la journée.
