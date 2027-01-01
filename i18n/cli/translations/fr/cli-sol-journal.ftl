journal.cli.journal.archive.argument = argument inattendu

journal.cli.journal.archive.day.exclusive = { $day_flag } ne peut pas être combiné avec { $from_flag } ni { $to_flag }

journal.cli.journal.archive.day.invalid = { $token_day } doit être une date valide au format { $token_yyyymmdd }

journal.cli.journal.archive.day.required = { $day_flag } exige { $token_yyyymmdd }

journal.cli.journal.archive.encode.finish.body = finalisation du corps de l’archive : { $detail }

journal.cli.journal.archive.encode.finish.finalize = finalisation de l’archive : { $detail }

journal.cli.journal.archive.encode.member = écriture de { $member } dans l’archive : { $detail }

journal.cli.journal.archive.encode.metadata = métadonnée d’archive non valide { $field } { $value } : { $reason }

journal.cli.journal.archive.encode.source = source de l’archive : { $detail }

journal.cli.journal.archive.encode.write = écriture de l’archive : { $detail }

journal.cli.journal.archive.encode.writer = fichier de sortie de l’archive non valide : { $reason }

journal.cli.journal.archive.export.help = Usage: { $syntax }{ $line_break }{ $line_break }crée une archive { $token_zip } de ton journal, avec ses paramètres et ses identifiants.{ $line_break }les logs de traitement, les index et caches reconstructibles, les verrous et les fichiers temporaires sont exclus.{ $line_break }avec un filtre de dates, seuls les jours sélectionnés sont inclus.

journal.cli.journal.archive.export.help.v2 = Usage: { $syntax }{ $line_break }{ $line_break }crée une archive portable { $token_zip } de ton journal, avec ses paramètres et ses identifiants.{ $line_break }les logs de traitement, les index de recherche reconstructibles, les caches, les fichiers de verrouillage et les fichiers temporaires sont exclus.{ $line_break }avec { $flag_without_processed_media }, l’audio et la vidéo déjà traités (y compris l’audio importé) sont exclus. Les transcriptions, résumés, photos, imports hors médias, fichiers d’origine conservés et médias non traités ou en échec restent inclus.{ $line_break }avec un filtre de dates, seuls les jours sélectionnés sont inclus, sans les paramètres, identifiants, entités, facettes ni imports.

journal.cli.journal.archive.exports.unsafe = répertoire d’exportation non sûr : { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = le chemin de sortie de l’archive contient un octet nul

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = le chemin de sortie de l’archive finit par un séparateur

journal.cli.journal.archive.fact.archive.output.has.no.file.name = le chemin de sortie de l’archive n’a pas de nom de fichier

journal.cli.journal.archive.fact.archive.output.has.no.parent = la sortie de l’archive n’a pas de répertoire parent

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = la sortie de l’archive doit être un seul nom de fichier

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = répertoire parent de l’archive manquant ou non sûr

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = le chemin de sortie de l’archive n’est pas en { $token_utf_8 } valide

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = le chemin de sortie de l’archive utilise un préfixe non pris en charge

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = composant du chemin parent de l’archive non valide

journal.cli.journal.archive.fact.block.device = périphérique bloc

journal.cli.journal.archive.fact.character.device = périphérique de caractères

journal.cli.journal.archive.fact.could.not.determine.writer.position = impossible de déterminer la position d’écriture

journal.cli.journal.archive.fact.could.not.read.writer.flags = impossible de lire les indicateurs d’écriture

journal.cli.journal.archive.fact.could.not.stat.writer = impossible de lire les attributs du fichier de sortie

journal.cli.journal.archive.fact.directory = répertoire

journal.cli.journal.archive.fact.fifo = fifo

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = la racine du système de fichiers n’est pas un répertoire

journal.cli.journal.archive.fact.has.no.parent.directory = n’a pas de répertoire parent

journal.cli.journal.archive.fact.must.be.a.regular.file = doit être un fichier ordinaire

journal.cli.journal.archive.fact.must.be.empty = doit être vide

journal.cli.journal.archive.fact.must.be.opened.for.writing = doit être ouvert en écriture

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = doit être positionné au début

journal.cli.journal.archive.fact.must.be.valid.utf8 = doit être en { $token_utf_8 } valide

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = doit désigner un seul nom de fichier ordinaire

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = ne doit pas être ouvert en mode ajout

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = doit se résoudre en chemin absolu

journal.cli.journal.archive.fact.other = autre

journal.cli.journal.archive.fact.regular.file = fichier ordinaire

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = une sortie d’archive relative exige un répertoire courant absolu

journal.cli.journal.archive.fact.socket = socket

journal.cli.journal.archive.fact.symlink = lien symbolique

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = le chemin { $token_utf_8 } de l’entrée dépasse la limite en octets { $token_u16 } du format { $token_zip }

journal.cli.journal.archive.from.invalid = { $token_from } doit être une date valide au format { $token_yyyymmdd }

journal.cli.journal.archive.from.required = { $from_flag } exige { $token_yyyymmdd }

journal.cli.journal.archive.import.ambiguities = type différent à { $token_entities_ambiguities_jsonl }

journal.cli.journal.archive.import.appeared = { $relative } est apparu pendant l’importation

journal.cli.journal.archive.import.busy = verrou de fusion d’archive occupé à { $path } : { $detail }

journal.cli.journal.archive.import.cleanup = impossible de nettoyer le contenu extrait à { $path } : { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
    [one] l’archive { $path } fait { $bytes } octet ; maximum : { $maximum }
    [many] l’archive { $path } fait { $bytes } d’octets ; maximum : { $maximum }
   *[other] l’archive { $path } fait { $bytes } octets ; maximum : { $maximum }
}

journal.cli.journal.archive.import.coordinate = coordonnée de segment planifiée non valide

journal.cli.journal.archive.import.directory.remains = le répertoire subsiste

journal.cli.journal.archive.import.encrypted.extraction = entrée d’archive chiffrée lors de l’extraction : { $entry }

journal.cli.journal.archive.import.encrypted.validation = entrée d’archive chiffrée lors de la validation : { $entry }

journal.cli.journal.archive.import.entity = impossible de fusionner l’entité { $entity_id } : { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
    [one] l’archive décompressée fait { $bytes } octet ; maximum : { $maximum }
    [many] l’archive décompressée fait { $bytes } d’octets ; maximum : { $maximum }
   *[other] l’archive décompressée fait { $bytes } octets ; maximum : { $maximum }
}

journal.cli.journal.archive.import.extract = impossible d’extraire { $archive } dans { $dir } : { $detail }

journal.cli.journal.archive.import.facet = impossible de fusionner la facette { $facet } : { $detail }

journal.cli.journal.archive.import.handling = pendant le traitement de { $path } : { $detail }

journal.cli.journal.archive.import.hidden.archive = impossible de lire les jours de données du corps masqués dans cette archive. cette archive ne peut pas être importée.

journal.cli.journal.archive.import.hidden.details = { $detail } ; { $warning }

journal.cli.journal.archive.import.hidden.target = ce journal ne peut pas lire quels jours de données du corps tu as masqués. cette archive ne peut pas être importée.

journal.cli.journal.archive.import.hidden.warning = { $days ->
    [one] { $days } jour de données du corps était masqué dans l’archive. Il l’est donc aussi dans ce journal. Tu peux l’afficher à nouveau sur la page corps.
    [many] { $days } de jours de données du corps étaient masqués dans l’archive. Ils le sont donc aussi dans ce journal. Tu peux les afficher à nouveau sur la page corps.
   *[other] { $days } jours de données du corps étaient masqués dans l’archive. Ils le sont donc aussi dans ce journal. Tu peux les afficher à nouveau sur la page corps.
}

journal.cli.journal.archive.import.invalid = archive non valide { $path } : { $detail }

journal.cli.journal.archive.import.kind = type différent à { $relative }

journal.cli.journal.archive.import.legacy = les archives { $token_tgz } et { $token_tar_gz } ne sont pas prises en charge. s’il s’agit d’une ancienne archive de transfert, réexporte ce jour depuis le journal d’origine au format { $token_zip }, puis fusionne cette archive. tu peux aussi fusionner ce fichier dans un journal vide avec une version { $token_2_x } antérieure, exporter ce journal au format { $token_zip } et fusionner cette archive { $token_zip } dans ton journal

journal.cli.journal.archive.import.lock = impossible de verrouiller la fusion d’archive à { $path } : { $detail }

journal.cli.journal.archive.import.log = impossible d’écrire le log des décisions à { $path } : { $detail }

journal.cli.journal.archive.import.magic = signature de format d’archive inconnue

journal.cli.journal.archive.import.marker = le contenu de l’archive est dans le journal, mais la mise à jour du registre du journal a ensuite échoué : { $detail }

journal.cli.journal.archive.import.marker.day = { $day } : { $detail }

journal.cli.journal.archive.import.merge = impossible de fusionner l’importation à { $path } : { $detail }

journal.cli.journal.archive.import.missing = archive introuvable : { $path }

journal.cli.journal.archive.import.name = nom de chemin manquant ou non codé en { $token_utf_8 }

journal.cli.journal.archive.import.owner = attends le détenteur, ou n’inspecte et ne retire à { $path } que des métadonnées de propriétaire périmées vérifiées

journal.cli.journal.archive.import.path.encoding = { $path } n’est pas en { $token_utf_8 }

journal.cli.journal.archive.import.path.outside = { $path } se trouve hors du journal

journal.cli.journal.archive.import.publish = la fusion de l’archive ne s’est pas terminée : { $detail }

journal.cli.journal.archive.import.redirect.entity = ce journal a fusionné "{ $source_id }" dans "{ $survivor }". les fusions sont définitives, donc cette archive ne peut pas être importée

journal.cli.journal.archive.import.redirect.facet = ce journal avait une facette nommée "{ $facet }", fusionnée avec une autre ou renommée. ce nom renvoie maintenant à cette autre facette, donc cette archive ne peut pas être importée

journal.cli.journal.archive.import.segment = impossible de fusionner le segment à { $path } : { $detail }

journal.cli.journal.archive.import.segment.appeared = un segment est apparu dans le journal pendant l’importation

journal.cli.journal.archive.import.segment.changed = un segment a changé pendant l’importation

journal.cli.journal.archive.import.segment.symlink = lien symbolique dans le segment

journal.cli.journal.archive.import.space = espace libre insuffisant à { $path } : { $available } disponibles, { $required } nécessaires

journal.cli.journal.archive.import.stage = impossible d’écrire dans la zone de préparation à { $path } : { $detail }

journal.cli.journal.archive.import.stage.changed = le répertoire parent de la zone de préparation a changé

journal.cli.journal.archive.import.stopped = importation arrêtée

journal.cli.journal.archive.import.symlink = lien symbolique

journal.cli.journal.archive.import.traversal = chemin absolu ou chemin remontant au répertoire parent

journal.cli.journal.archive.import.unambiguous = impossible d’identifier une seule racine de journal dans l’archive

journal.cli.journal.archive.import.undo = { $detail } ; annulation incomplète : { $failures }

journal.cli.journal.archive.import.undo.coordinate = coordonnée { $relative } : { $detail }

journal.cli.journal.archive.import.undo.restore = restauration de { $relative } : { $detail }

journal.cli.journal.archive.import.undo.rewrite = réécriture de la table des identités : { $detail }

journal.cli.journal.archive.import.undo.unlink = suppression de { $relative } : { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: non implémenté : { $module }

journal.cli.journal.archive.import.unsafe.extraction = entrée d’archive non sûre lors de l’extraction : { $entry } : { $detail }

journal.cli.journal.archive.import.unsafe.validation = entrée d’archive non sûre lors de la validation : { $entry } : { $detail }

journal.cli.journal.archive.incomplete = intégrés : { $committed }, éléments ignorés : { $skipped }, échecs : { $failed }

journal.cli.journal.archive.ios = indisponible sur { $token_ios }

journal.cli.journal.archive.merge.help = Utilisation : { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = date ou heure non valide

journal.cli.journal.archive.metadata.reason.invalid.day = jour non valide

journal.cli.journal.archive.metadata.reason.invalid.hour = heure non valide

journal.cli.journal.archive.metadata.reason.invalid.minute = minute non valide

journal.cli.journal.archive.metadata.reason.invalid.month = mois non valide

journal.cli.journal.archive.metadata.reason.invalid.second = seconde non valide

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = les positions numériques doivent contenir des chiffres

journal.cli.journal.archive.metadata.reason.must.not.be.empty = ne doit pas être vide

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = ne doit pas contenir de caractères de contrôle ASCII

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = doit utiliser YYYY-MM-DDTHH:MM:SSZ

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = la seconde doit être dans l’intervalle 0..=59

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = l’année doit être dans l’intervalle 1980..=2107

journal.cli.journal.archive.negative.identity = l’identité de la source est négative

journal.cli.journal.archive.negative.size = la taille du fichier ordinaire est négative

journal.cli.journal.archive.offload.degraded = avertissement : impossible de lire le registre complet des libérations d’espace. certains anciens enregistrements se trouvent peut-être uniquement dans ta sauvegarde et pas dans cette archive { $token_zip }. garde ta sauvegarde et demande de l’aide avant de mettre ce journal hors service.

journal.cli.journal.archive.offload.note = { $days ->
    [one] à noter : { $days } jour ({ $size }) d’enregistrements anciens a été déplacé vers ta sauvegarde et ne figure pas dans cette archive { $token_zip }. ouvre la sauvegarde dans ton journal pour le vérifier ou le restaurer.
    [many] à noter : { $days } de jours ({ $size }) d’enregistrements anciens ont été déplacés vers ta sauvegarde et ne figurent pas dans cette archive { $token_zip }. ouvre la sauvegarde dans ton journal pour les vérifier ou les restaurer.
   *[other] à noter : { $days } jours ({ $size }) d’enregistrements anciens ont été déplacés vers ta sauvegarde et ne figurent pas dans cette archive { $token_zip }. ouvre la sauvegarde dans ton journal pour les vérifier ou les restaurer.
}

journal.cli.journal.archive.omitted.media = { $files ->
    [one] audio et vidéo traités exclus : { $size } ({ $files } fichier)
    [many] audio et vidéo traités exclus : { $size } ({ $files } de fichiers)
   *[other] audio et vidéo traités exclus : { $size } ({ $files } fichiers)
}

journal.cli.journal.archive.out.required = { $out_flag } exige { $token_path }

journal.cli.journal.archive.output.parent = la sortie de l’archive n’a pas de répertoire parent

journal.cli.journal.archive.output.tree = la sortie se trouve dans l’arborescence { $family } exportée

journal.cli.journal.archive.preview = Fusion d’archive (jours : { $days }) : 0 intégrés, { $skipped } éléments ignorés, 0 échecs.

journal.cli.journal.archive.publish.cleanup = nettoyage du fichier temporaire d’archive : { $detail }

journal.cli.journal.archive.publish.createtemp = création du fichier temporaire d’archive : { $detail }

journal.cli.journal.archive.publish.publish = enregistrement de l’archive à son emplacement final : { $detail }

journal.cli.journal.archive.publish.syncdirectory = synchronisation du répertoire d’archive : { $detail }

journal.cli.journal.archive.publish.synctemp = synchronisation du fichier temporaire d’archive : { $detail }

journal.cli.journal.archive.range = { $from_flag } doit être antérieur ou égal à { $to_flag }

journal.cli.journal.archive.root.name = la racine du journal n’a pas de nom de fichier

journal.cli.journal.archive.root.parent = la racine du journal n’a pas de répertoire parent

journal.cli.journal.archive.scratch.name = impossible de réserver un fichier temporaire exclusif pour l’archive

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export } : entrées de premier niveau ignorées : { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
    [one] à noter : { $count } lien symbolique ignoré ({ $paths }). Les exportations ne suivent pas les liens symboliques.
    [many] à noter : { $count } de liens symboliques ignorés ({ $paths }). Les exportations ne suivent pas les liens symboliques.
   *[other] à noter : { $count } liens symboliques ignorés ({ $paths }). Les exportations ne suivent pas les liens symboliques.
}

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
    [one] à noter : { $count } liens symboliques ignorés ({ $paths } et { $more } autre). Les exportations ne suivent pas les liens symboliques.
    [many] à noter : { $count } liens symboliques ignorés ({ $paths } et { $more } de plus). Les exportations ne suivent pas les liens symboliques.
   *[other] à noter : { $count } liens symboliques ignorés ({ $paths } et { $more } autres). Les exportations ne suivent pas les liens symboliques.
}

journal.cli.journal.archive.source.budget = racine du journal non prise en charge { $path } : la source dépasse la limite d’inventaire de l’archive

journal.cli.journal.archive.source.changed = la source du journal a changé à { $member }

journal.cli.journal.archive.source.io.list.journal.directory = lecture du contenu du répertoire du journal : { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = lecture du contenu du répertoire du journal { $member } : { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member } : { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = ouverture du répertoire du journal pour en lister le contenu : { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = ouverture du répertoire du journal { $member } pour en lister le contenu : { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = ouverture du répertoire du journal { $member } : { $detail }

journal.cli.journal.archive.source.io.open.journal.file = ouverture du fichier du journal : { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = ouverture du fichier du journal { $member } : { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = ouverture de la racine conservée du journal : { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = ouverture de la racine conservée du journal { $member } : { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = lecture du fichier inventorié : { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = lecture du fichier inventorié { $member } : { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = lecture de la taille du fichier ordinaire : { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = lecture de la taille du fichier ordinaire { $member } : { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = lecture de l’identité du fichier source { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = lecture des attributs du répertoire inventorié : { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = lecture des attributs du répertoire inventorié { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = lecture des attributs du fichier inventorié : { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = lecture des attributs du fichier inventorié { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = lecture des attributs d’une entrée du journal : { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = lecture des attributs de l’entrée du journal { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = lecture des attributs du répertoire inventorié ouvert : { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = lecture des attributs du répertoire inventorié ouvert { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = lecture des attributs du fichier inventorié ouvert : { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = lecture des attributs du fichier inventorié ouvert { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = lecture des attributs du répertoire du journal ouvert : { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = lecture des attributs du répertoire du journal ouvert { $member } : { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = lecture des attributs du fichier du journal ouvert : { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = lecture des attributs du fichier du journal ouvert { $member } : { $detail }

journal.cli.journal.archive.source.missing = { $token_source } n’existe pas : { $path }

journal.cli.journal.archive.source.regular = { $token_source } doit être un fichier ordinaire

journal.cli.journal.archive.source.required = { $token_source } est obligatoire

journal.cli.journal.archive.source.unsafe = entrée de journal non sûre { $member } : { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = activation du suivi récursif des changements de noms : { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = activation du suivi récursif des changements de noms { $member } : { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = emprunt de la racine admise du journal : { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = emprunt de la racine admise du journal { $member } : { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = emprunt du suivi des changements de noms sous la racine admise du journal : { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = emprunt du suivi des changements de noms sous la racine admise du journal { $member } : { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = annulation du suivi récursif des changements de noms : { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = annulation du suivi récursif des changements de noms { $member } : { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = vérification du suivi récursif des changements de noms : { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = vérification du suivi récursif des changements de noms { $member } : { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = création de l’évènement du suivi récursif des changements de noms : { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = création de l’évènement du suivi récursif des changements de noms { $member } : { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = vidage du suivi récursif des changements de noms : { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = vidage du suivi récursif des changements de noms { $member } : { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = lecture du contenu du répertoire conservé : { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = lecture du contenu du répertoire conservé { $member } : { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = ouverture de l’entrée relative conservée : { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = ouverture de l’entrée relative conservée { $member } : { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = analyse de la liste du répertoire conservé : { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = analyse de la liste du répertoire conservé { $member } : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = lecture des attributs de l’entrée conservée : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = lecture des attributs de l’entrée conservée { $member } : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = lecture de l’identité de l’entrée conservée : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = lecture de l’identité de l’entrée conservée { $member } : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = lecture des métadonnées de l’entrée conservée : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = lecture des métadonnées de l’entrée conservée { $member } : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = lecture du type de l’entrée conservée : { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = lecture du type de l’entrée conservée { $member } : { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = lecture du fichier observé : { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = lecture du fichier observé { $member } : { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = nouvelle vérification de l’identité du répertoire relatif conservé : { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = nouvelle vérification de l’identité du répertoire relatif conservé { $member } : { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = dimensionnement du tampon de lecture contrôlée : { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = dimensionnement du tampon de lecture contrôlée { $member } : { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = traçage de l’ouverture du répertoire relatif conservé pour lister son contenu : { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = traçage de l’ouverture du répertoire relatif conservé { $member } pour lister son contenu : { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = racine du journal non prise en charge { $path } : activation du suivi récursif des changements de noms

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = racine du journal non prise en charge { $path } : annulation du suivi récursif des changements de noms

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = racine du journal non prise en charge { $path } : vérification du suivi récursif des changements de noms

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = racine du journal non prise en charge { $path } : vidage du suivi récursif des changements de noms

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = racine du journal non prise en charge { $path } : attente du suivi récursif des changements de noms

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = attente du suivi récursif des changements de noms : { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = attente du suivi récursif des changements de noms { $member } : { $detail }

journal.cli.journal.archive.space.overflow = dépassement lors du calcul de l’espace disque libre

journal.cli.journal.archive.space.platform = la vérification de l’espace disque n’est pas prise en charge sur cette plateforme

journal.cli.journal.archive.summary = Fusion d’archive : { $committed } intégrés, { $skipped } éléments ignorés, { $failed } échecs.

journal.cli.journal.archive.target.changed = le chemin de sortie de l’archive a changé pendant l’exportation : { $path }

journal.cli.journal.archive.target.collision = la sortie de l’archive existe déjà : { $path }

journal.cli.journal.archive.target.invalid = sortie d’archive non valide { $path } : { $reason }

journal.cli.journal.archive.target.io = échec de l’opération { $operation } pour { $path } : { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = impossible d’ouvrir la racine du système de fichiers de sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = impossible d’ouvrir le répertoire parent de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = impossible de conserver le répertoire parent admis de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = impossible de revalider le répertoire parent admis de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = impossible de lire les attributs du répertoire parent admis de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = impossible de lire les attributs de la racine du système de fichiers de sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = impossible de lire les attributs du nom final de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = impossible de lire les attributs du répertoire parent de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = impossible de lire les attributs du répertoire parent ouvert de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = impossible de lire les attributs du répertoire parent conservé de la sortie de l’archive pour { $path } : { $detail }

journal.cli.journal.archive.target.unsafe = type de sortie d’archive non sûr ({ $kind }) : { $path }

journal.cli.journal.archive.target.windows.changed = la sortie de l’archive a changé : { $path }

journal.cli.journal.archive.target.windows.io = sortie de l’archive { $path } : { $detail }

journal.cli.journal.archive.target.windows.unsafe = sortie d’archive non sûre { $path } : { $reason }

journal.cli.journal.archive.temp.name = impossible de réserver un nom temporaire unique pour l’archive

journal.cli.journal.archive.to.invalid = { $token_to } doit être une date valide au format { $token_yyyymmdd }

journal.cli.journal.archive.to.required = { $to_flag } exige { $token_yyyymmdd }

journal.cli.journal.archive.zero.write = l’écriture dans l’archive a renvoyé zéro octet pour des données non vides

journal.cli.journal.facet.argument.ios = indisponible sur { $platform }

journal.cli.journal.facet.argument.unexpected = argument inattendu

journal.cli.journal.facet.content.unsafe = contenu de facette non sûr : { $path }

journal.cli.journal.facet.doctor.adopted.heading = Facettes orphelines adoptées

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (échec de l’adoption : { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
    [one] { $destination } (échec de l’adoption : { $error } ; répertoire non fusionné : { $unmerged })
    [many] { $destination } (échec de l’adoption : { $error } ; répertoires non fusionnés : { $unmerged })
   *[other] { $destination } (échec de l’adoption : { $error } ; répertoires non fusionnés : { $unmerged })
}

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } exige { $adopt_flag }

journal.cli.journal.facet.doctor.collision.heading = Conflits de fichiers ordinaires

journal.cli.journal.facet.doctor.empty = Rien à signaler.

journal.cli.journal.facet.doctor.failed.heading = Échecs sur les facettes orphelines

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag } est indisponible sur { $platform }

journal.cli.journal.facet.doctor.folders.hidden = Les dossiers dont le nom commence par un point ne sont jamais des facettes. Ces déclarations de facette sont donc ignorées : { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members } : nom proche de { $facets }. renomme le dossier pour qu’il corresponde à l’une de ces facettes, puis relance avec { $adopt_flag } { $merge_flag }

journal.cli.journal.facet.doctor.group.damaged = { $members } : nom proche de { $facets }. répare d’abord le fichier { $declaration } de ces facettes

journal.cli.journal.facet.doctor.help = Utilisation : { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = impossible de parcourir le log des actions : { $error }

journal.cli.journal.facet.doctor.history.merged = { $name } a été fusionnée dans { $destination }

journal.cli.journal.facet.doctor.history.recorded = Noms de facettes retirés retrouvés et consignés à partir des logs d’actions :

journal.cli.journal.facet.doctor.history.renamed = { $name } a été renommée en { $destination }

journal.cli.journal.facet.doctor.history.reused = Ces facettes ont été renommées ou fusionnées, puis leur nom a été réutilisé pour une nouvelle facette. Impossible de distinguer le contenu ancien qui les nomme. Aucun changement : { $names }

journal.cli.journal.facet.doctor.history.unknown = Les logs d’actions citent ces noms sans indiquer où ils mènent : { $names }. Si du contenu utilise encore l’un d’eux, consigne-le avec { $retire_arguments } ou { $deleted_flag }.

journal.cli.journal.facet.doctor.history.unrecorded = Noms de facettes retirés d’après les logs d’actions, mais non consignés (relance avec { $fix_flag } pour les consigner) :

journal.cli.journal.facet.doctor.leftovers.failed = impossible de lire les restes de la fusion : { $error }

journal.cli.journal.facet.doctor.leftovers.kept = Ces dossiers restés après une fusion de facettes peuvent contenir l’unique copie de certains fichiers. Ne les supprime pas. Relance avec { $fix_flag } pour les mettre à la corbeille : { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = Dossiers restés après une fusion de facettes, déplacés tels quels dans la corbeille : { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = Dossiers restés après une fusion de facettes interrompue. Tu peux les supprimer dès qu’aucune fusion n’est en cours : { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet } : plusieurs dossiers pointent vers "{ $id }" ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet } : plusieurs dossiers pointaient vers "{ $id }" ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
    [one] { $facet } : "{ $id }" a été fusionnée dans "{ $successor }", et le dossier { $folders } pointe encore vers elle
    [many] { $facet } : "{ $id }" a été fusionnée dans "{ $successor }", et ces dossiers pointent encore vers elle : { $folders }
   *[other] { $facet } : "{ $id }" a été fusionnée dans "{ $successor }", et ces dossiers pointent encore vers elle : { $folders }
}

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
    [one] { $facet } : "{ $id }" a été fusionnée dans "{ $successor }", et le dossier { $folders } pointait vers l’entité d’origine
    [many] { $facet } : "{ $id }" a été fusionnée dans "{ $successor }", et ces dossiers pointaient vers l’entité d’origine : { $folders }
   *[other] { $facet } : "{ $id }" a été fusionnée dans "{ $successor }", et ces dossiers pointaient vers l’entité d’origine : { $folders }
}

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet } : "{ $id }" est lié depuis le dossier { $folders } plutôt que depuis un dossier du même nom

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet } : "{ $id }" était lié depuis le dossier { $folders } plutôt que depuis un dossier du même nom

journal.cli.journal.facet.doctor.link.unreadable = { $facet } : le dossier { $folders } contient un lien illisible ou inutilisable

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet } : le dossier { $folders } contient un lien illisible ou inutilisable ; { $fix_flag } n’y change rien

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet } : le dossier { $folders } contient un lien illisible ou inutilisable. { $fix_flag } ne peut pas déterminer l’entité liée et laisse donc le lien en place

journal.cli.journal.facet.doctor.links.check = Liens vers des entités à réparer (relance avec { $fix_flag } pour réparer ceux qui peuvent l’être) :

journal.cli.journal.facet.doctor.links.check.failed = impossible de vérifier les liens vers les entités : { $error }

journal.cli.journal.facet.doctor.links.left = Liens vers les entités laissés tels quels :

journal.cli.journal.facet.doctor.links.repair.failed = impossible de réparer les liens vers les entités : { $error }

journal.cli.journal.facet.doctor.links.repaired = Liens vers les entités réparés :

journal.cli.journal.facet.doctor.links.rescan = Lance "{ $rescan_command }" pour actualiser l’index.

journal.cli.journal.facet.doctor.lock.failed = impossible d’obtenir le verrou de la facette : { $error }

journal.cli.journal.facet.doctor.maintenance.heading = Échecs de maintenance après fusion validée

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination } : { $path } (copie conservée : { $retained })

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (échec avant validation de la fusion : { $error })

journal.cli.journal.facet.doctor.merge.ios = fusion de facettes indisponible sur { $platform }

journal.cli.journal.facet.doctor.merged.heading = Facettes orphelines fusionnées

journal.cli.journal.facet.doctor.merged.none = Aucune facette orpheline n’a été inscrite ni fusionnée.

journal.cli.journal.facet.doctor.merges.incomplete = une ou plusieurs fusions de facettes orphelines ont abouti, avec des échecs de maintenance

journal.cli.journal.facet.doctor.orphans.count = { $count ->
    [one] { $count } facette orpheline trouvée. Relance avec { $adopt_flag } pour l’inscrire.
    [many] { $count } de facettes orphelines trouvées. Relance avec { $adopt_flag } pour les inscrire.
   *[other] { $count } facettes orphelines trouvées. Relance avec { $adopt_flag } pour les inscrire.
}

journal.cli.journal.facet.doctor.orphans.heading = Facettes orphelines :

journal.cli.journal.facet.doctor.orphans.held = Les logs d’actions indiquent que ces noms de facettes ont été retirés. Leurs dossiers ne sont pas inscrits. Relance avec { $fix_flag } pour consigner ces noms : { $folders }

journal.cli.journal.facet.doctor.orphans.none = Aucune facette orpheline trouvée.

journal.cli.journal.facet.doctor.orphans.retired = Ces dossiers contiennent du contenu sous des noms de facettes fusionnées ou renommées. Ils ne sont donc pas inscrits comme facettes et leurs fichiers restent en place : { $folders }

journal.cli.journal.facet.doctor.queue.failed = la réparation est terminée, mais impossible d’ajouter la mise à jour de la recherche à la file d’attente : { $error }

journal.cli.journal.facet.doctor.reference = - { $name } : { $count } (de { $first } à { $last })

journal.cli.journal.facet.doctor.references.command = Pour rétablir l’accès à l’une d’elles, lance : { $retire_command }

journal.cli.journal.facet.doctor.references.failed = impossible de rechercher les références : { $error }

journal.cli.journal.facet.doctor.references.missing = Des segments nomment ces facettes, qui n’existent pas et ne sont pas consignées comme retirées. Les agents limités aux facettes choisies ne voient pas ce contenu. Tout le reste peut le voir :

journal.cli.journal.facet.doctor.registered.none = Aucune facette orpheline n’a été inscrite.

journal.cli.journal.facet.doctor.registration.failed = facette { $slug } inscrite, mais impossible d’écrire son enregistrement : { $error }

journal.cli.journal.facet.doctor.repair.failed = impossible de réparer les noms de facettes retirés : { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
    [one] { $repaired } facette orpheline réparée. l’index de recherche se met à jour.
    [many] { $repaired } de facettes orphelines réparées. l’index de recherche se met à jour.
   *[other] { $repaired } facettes orphelines réparées. l’index de recherche se met à jour.
}

journal.cli.journal.facet.doctor.repaired.heading = Facettes orphelines réparées :

journal.cli.journal.facet.doctor.repairs.failed = la réparation d’une ou de plusieurs facettes orphelines a échoué

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
    [one] { $failed_orphans ->
        [one] { $repaired } facette orpheline réparée ; { $failed_orphans } facette orpheline en échec. Lance "{ $rescan_command }" pour actualiser l’index.
        [many] { $repaired } facette orpheline réparée ; { $failed_orphans } de facettes orphelines en échec. Lance "{ $rescan_command }" pour actualiser l’index.
       *[other] { $repaired } facette orpheline réparée ; { $failed_orphans } facettes orphelines en échec. Lance "{ $rescan_command }" pour actualiser l’index.
        }
    [many] { $failed_orphans ->
        [one] { $repaired } de facettes orphelines réparées ; { $failed_orphans } facette orpheline en échec. Lance "{ $rescan_command }" pour actualiser l’index.
        [many] { $repaired } de facettes orphelines réparées ; { $failed_orphans } de facettes orphelines en échec. Lance "{ $rescan_command }" pour actualiser l’index.
       *[other] { $repaired } de facettes orphelines réparées ; { $failed_orphans } facettes orphelines en échec. Lance "{ $rescan_command }" pour actualiser l’index.
        }
   *[other] { $failed_orphans ->
        [one] { $repaired } facettes orphelines réparées ; { $failed_orphans } facette orpheline en échec. Lance "{ $rescan_command }" pour actualiser l’index.
        [many] { $repaired } facettes orphelines réparées ; { $failed_orphans } de facettes orphelines en échec. Lance "{ $rescan_command }" pour actualiser l’index.
       *[other] { $repaired } facettes orphelines réparées ; { $failed_orphans } facettes orphelines en échec. Lance "{ $rescan_command }" pour actualiser l’index.
        }
}

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
    [one] { $merges ->
        [one] { $repaired } facette orpheline réparée ; { $merges } fusion validée a signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
        [many] { $repaired } facette orpheline réparée ; { $merges } de fusions validées ont signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
       *[other] { $repaired } facette orpheline réparée ; { $merges } fusions validées ont signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
        }
    [many] { $merges ->
        [one] { $repaired } de facettes orphelines réparées ; { $merges } fusion validée a signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
        [many] { $repaired } de facettes orphelines réparées ; { $merges } de fusions validées ont signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
       *[other] { $repaired } de facettes orphelines réparées ; { $merges } fusions validées ont signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
        }
   *[other] { $merges ->
        [one] { $repaired } facettes orphelines réparées ; { $merges } fusion validée a signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
        [many] { $repaired } facettes orphelines réparées ; { $merges } de fusions validées ont signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
       *[other] { $repaired } facettes orphelines réparées ; { $merges } fusions validées ont signalé un échec de maintenance après validation. Voir "Échecs de maintenance après fusion validée" ci-dessus. Lance "{ $rescan_command }" pour actualiser l’index.
        }
}

journal.cli.journal.facet.doctor.retired.malformed = Impossible d’analyser { $retired_path } ({ $detail }). Relance avec { $fix_flag } pour le reconstruire. Les noms qu’il réserve restent réservés.

journal.cli.journal.facet.doctor.retired.rebuilt = impossible d’analyser { $retired_path } ({ $detail }). le fichier a été déplacé vers { $path } puis reconstruit.

journal.cli.journal.facet.doctor.retired.reserved = Ces noms n’ont pas pu être retracés et sont consignés comme supprimés : { $names }.

journal.cli.journal.facet.doctor.retired.unreadable = Impossible de lire { $retired_path } ({ $detail }). Vérifie ses autorisations. Le fichier est resté tel quel.

journal.cli.journal.facet.doctor.search.failed = mise à jour de la recherche non mise en file d’attente : { $error }

journal.cli.journal.facet.doctor.search.queued = l’index de recherche se met à jour avec les changements de facettes.

journal.cli.journal.facet.doctor.search.skipped = La recherche n’a pas été mise à jour, car { $retired_path } n’est pas encore utilisable.

journal.cli.journal.facet.doctor.twins.heading = Dossiers portant un nom proche d’une de tes facettes :

journal.cli.journal.facet.doctor.twins.merge = Ces dossiers ne sont jamais inscrits à côté d’elle. Relance avec { $adopt_flag } { $merge_flag } pour les y fusionner. Fusion définitive. Si un fichier existe des deux côtés, la copie de la facette est conservée.

journal.cli.journal.facet.doctor.twins.preview = Pour voir d’abord ce qu’un dossier apporterait : { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = Dossiers laissés tels quels

journal.cli.journal.facet.doctor.variants.heading = Groupes de variantes d’un même nom :

journal.cli.journal.facet.doctor.variants.merge = Ces dossiers n’ont pas été inscrits. Relance avec { $adopt_flag } { $merge_flag } pour les regrouper en un seul.

journal.cli.journal.facet.doctor.variants.register = Relance avec { $adopt_flag } { $merge_flag } pour regrouper les variantes de nom avant de les inscrire.

journal.cli.journal.facet.entry.unsafe = entrée de facette non sûre : { $path }

journal.cli.journal.facet.hidden.damaged = impossible de lire les noms masqués à { $path }. aucun changement : { $detail }

journal.cli.journal.facet.hidden.empty = aucun nom indiqué

journal.cli.journal.facet.hidden.field.text = { $key } n’est pas du texte

journal.cli.journal.facet.hidden.field.unknown = champ inconnu { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } n’est pas une liste

journal.cli.journal.facet.hidden.row.empty = le nom est vide

journal.cli.journal.facet.hidden.row.error = nom { $index } : { $detail }

journal.cli.journal.facet.hidden.row.object = ce n’est pas un objet

journal.cli.journal.facet.json.object = { $path } n’est pas un objet { $json_format }

journal.cli.journal.facet.link.conflict = le contenu de { $path } diffère entre les dossiers à combiner. aucun regroupement n’a eu lieu

journal.cli.journal.facet.link.file.encoding = { $path } n’est pas du texte en { $encoding }

journal.cli.journal.facet.link.ids.exhausted = plus aucun identifiant numérique n’est disponible pour les notes

journal.cli.journal.facet.link.invalid.name = "{ $name }" ne peut pas servir d’identifiant d’entité

journal.cli.journal.facet.link.not.file = { $path } est un dossier ou un lien, pas un fichier. aucun regroupement n’a eu lieu

journal.cli.journal.facet.link.observation.corrupt = observation corrompue dans { $source } : { $detail }

journal.cli.journal.facet.link.observation.malformed = observation mal formée dans { $source } à la ligne { $line } : { $reason }

journal.cli.journal.facet.link.occupied = le dossier "{ $id }" contient une autre entité ou est illisible

journal.cli.journal.facet.link.repair.destination = le dossier de "{ $id }" dans la facette de destination contient une autre entité ou est illisible. aucun changement. lance "{ $doctor_command }" pour voir quoi réparer

journal.cli.journal.facet.link.repair.named = le dossier de "{ $id }" dans la facette "{ $facet }" contient une autre entité ou est illisible. aucun changement. lance "{ $doctor_command }" pour voir quoi réparer

journal.cli.journal.facet.link.successor.missing = impossible de trouver l’entité dans laquelle elle a fusionné

journal.cli.journal.facet.log.action.queue = mise à jour de recherche pour les logs d’actions non mise en file d’attente : { $error }

journal.cli.journal.facet.log.detections.queue = détections de facette non ajoutées à la file de recherche facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = élément { $id } : déplacé dans la corbeille, finalisation plus tard : { $error }

journal.cli.journal.facet.merge.argument.confirm = une fusion est définitive. vérifie ce qu’elle ferait avec { $dry_run_flag }, puis relance avec { $yes_flag }

journal.cli.journal.facet.merge.argument.dest = { $into_flag } exige { $destination_argument }

journal.cli.journal.facet.merge.argument.into = { $into_dest } est obligatoire

journal.cli.journal.facet.merge.argument.invalid = { $source_argument } ou { $destination_argument } non valide

journal.cli.journal.facet.merge.argument.source = { $source_argument } est obligatoire

journal.cli.journal.facet.merge.cleanup.failed = la fusion est terminée, mais impossible de supprimer les dossiers restants : { $error }. lance "{ $repair_command }" pour les ranger

journal.cli.journal.facet.merge.collisions.kept = Les deux facettes contenaient ces fichiers. "{ $destination }" a gardé sa propre copie. La copie dans "{ $source }" a été conservée. "{ $repair_command }" la déplace dans la corbeille :

journal.cli.journal.facet.merge.collisions.trashed = Les deux facettes contenaient ces fichiers. "{ $destination }" a gardé sa propre copie, et celle dans "{ $source }" est dans la corbeille :

journal.cli.journal.facet.merge.complete = Fusion de "{ $source }" dans "{ $destination }" terminée. L’index a été reconstruit.

journal.cli.journal.facet.merge.destination.absent = "{ $destination }" n’est pas une facette

journal.cli.journal.facet.merge.destination.id = "{ $destination }" n’a pas encore d’identifiant stable. lance d’abord "{ $backfill_command }"

journal.cli.journal.facet.merge.destination.retired = "{ $destination }" est consigné comme nom de facette retiré. lance "{ $doctor_command }" pour en savoir plus

journal.cli.journal.facet.merge.detections.failed = ses détections n’ont pas été mises en file d’attente

journal.cli.journal.facet.merge.failed = impossible de fusionner la facette

journal.cli.journal.facet.merge.help = Utilisation : { $syntax }

journal.cli.journal.facet.merge.preview.empty = Rien.

journal.cli.journal.facet.merge.preview.entities = { $count ->
    [one] { $count } entité est liée dans les deux facettes. Elle n’aurait plus qu’un lien et garderait toutes ses notes.
    [many] { $count } d’entités sont liées dans les deux facettes. Chacune n’aurait plus qu’un lien et garderait toutes ses notes.
   *[other] { $count } entités sont liées dans les deux facettes. Chacune n’aurait plus qu’un lien et garderait toutes ses notes.
}

journal.cli.journal.facet.merge.preview.fields = Champs d’entité pour lesquels "{ $destination }" garderait sa propre valeur, qui diffère :

journal.cli.journal.facet.merge.preview.files = Fichiers présents dans les deux facettes et impossibles à combiner. "{ $destination }" garderait sa propre copie, et celle dans "{ $source }" irait à la corbeille :

journal.cli.journal.facet.merge.preview.heading = Simulation. Aucun changement. Voici ce que la fusion de "{ $source }" dans "{ $destination }" ferait perdre :

journal.cli.journal.facet.merge.preview.notes = { $count ->
    [one] { $count } note recevrait un nouveau numéro après les notes déjà présentes.
    [many] { $count } de notes recevraient de nouveaux numéros après les notes déjà présentes.
   *[other] { $count } notes recevraient de nouveaux numéros après les notes déjà présentes.
}

journal.cli.journal.facet.merge.preview.records = Éléments qui seraient écartés parce qu’un autre élément porte le même identifiant (seul le premier est conservé, en lisant "{ $destination }" en premier) :

journal.cli.journal.facet.merge.preview.settings = Paramètres du fichier { $declaration } de "{ $source }" qui ne seraient pas repris.

journal.cli.journal.facet.merge.queue.failed = la réparation est terminée, mais impossible d’ajouter la mise à jour de la recherche à la file d’attente : { $error }

journal.cli.journal.facet.merge.scratch.failed = impossible de supprimer la copie temporaire de la simulation à { $path } : { $error }. aucun autre changement. tu peux supprimer ce dossier

journal.cli.journal.facet.merge.source.absent = "{ $source }" n’est pas une facette

journal.cli.journal.facet.merge.source.declared = "{ $source }" est une facette déclarée. son dossier n’est pas orphelin

journal.cli.journal.facet.merge.source.only = "{ $source }" est la seule facette active, et le journal en garde au moins une. réactive d’abord "{ $destination }"

journal.cli.journal.facet.merge.source.retired = "{ $source }" est un nom de facette retiré

journal.cli.journal.facet.merge.trash.failed = la fusion est terminée, mais impossible de mettre les fichiers remplacés à la corbeille : { $error }. ils sont conservés et "{ $repair_command }" les met à la corbeille

journal.cli.journal.facet.name.encoding = le nom de facette n’est pas en { $encoding }

journal.cli.journal.facet.name.unsafe = déclaration de facette non sûre pour { $slug }

journal.cli.journal.facet.notify.queue = mise à jour de la recherche non mise en file d’attente : { $error }

journal.cli.journal.facet.notify.search = la recherche n’a pas été mise à jour : { $reason }

journal.cli.journal.facet.path.encoding = { $path } n’est pas en { $encoding }

journal.cli.journal.facet.path.plain = { $path } n’est pas un chemin ordinaire

journal.cli.journal.facet.record.declaration.damaged = déclaration de facette endommagée : { $detail }

journal.cli.journal.facet.record.declaration.exists = la déclaration de facette existe déjà : { $path }

journal.cli.journal.facet.record.declaration.invalid = la déclaration de facette n’est pas un objet : { $path }

journal.cli.journal.facet.record.declaration.missing = déclaration de facette manquante : { $path }

journal.cli.journal.facet.record.declaration.unreadable = impossible de lire la déclaration de facette : { $detail }

journal.cli.journal.facet.record.id.duplicate = identifiant de facette bien formé déjà présent sur le disque : { $id }

journal.cli.journal.facet.record.id.entropy = impossible d’obtenir des octets aléatoires pour l’identifiant : { $error }

journal.cli.journal.facet.record.id.exhausted = toutes les tentatives de génération d’un identifiant de facette unique ont échoué

journal.cli.journal.facet.record.link.invalid = le lien vers une entité de la facette n’est pas un objet : { $path }

journal.cli.journal.facet.record.malformed.activity = impossible de lire les définitions d’activité à { $path }, ligne { $line } : { $reason }

journal.cli.journal.facet.record.malformed.observation = observation mal formée ({ $source }), ligne { $line } : { $reason }

journal.cli.journal.facet.record.marker.invalid = le repère de fin de réparation du lien vers une entité est vide ou mal formé : { $path }

journal.cli.journal.facet.record.minimum = la facette "{ $facet }" est la seule active. le journal en garde au moins une

journal.cli.journal.facet.record.missing.names = objet { $names_field } manquant

journal.cli.journal.facet.record.name.retired = le nom "{ $name }" appartenait à une facette fusionnée ou renommée. il renvoie maintenant à cette autre facette

journal.cli.journal.facet.record.not.object = ce n’est pas un objet { $json_format }

journal.cli.journal.facet.record.reason.content = objet attendu avec du contenu textuel non vide

journal.cli.journal.facet.record.reason.history = champ { $history_field } non valide

journal.cli.journal.facet.record.reason.id = { $id_field } doit être un entier non signé

journal.cli.journal.facet.record.reason.json = { $json_format } non valide

journal.cli.journal.facet.record.reason.object = objet attendu

journal.cli.journal.facet.record.reason.relation = objet attendu avec un contenu sous forme de chaîne non vide ou une relation

journal.cli.journal.facet.record.reason.retired = champ { $retired_field } non valide

journal.cli.journal.facet.record.retired.conflict = le nom de facette "{ $name }" est déjà consigné comme retiré avec un autre résultat

journal.cli.journal.facet.record.retired.damaged = impossible de lire { $retired_path } ({ $detail }). lance "{ $repair_command }"

journal.cli.journal.facet.record.source.snapshot = instantané

journal.cli.journal.facet.retire.argument = { $retire_flag } exige { $name_argument }, suivi de { $into_facet } ou de { $deleted_flag }

journal.cli.journal.facet.retire.deleted = "{ $name }" est consigné comme supprimé. l’index de recherche se met à jour.

journal.cli.journal.facet.retire.encoding = les noms doivent être en { $encoding }

journal.cli.journal.facet.retire.folder = "{ $name }" est un dossier de ce journal. seul un nom qui n’existe plus peut être retiré

journal.cli.journal.facet.retire.merged = "{ $name }" est consigné comme fusionné dans "{ $target }". l’index de recherche se met à jour.

journal.cli.journal.facet.retire.name = "{ $name }" n’est pas un nom de facette

journal.cli.journal.facet.retire.target = "{ $target }" n’est pas une facette dotée d’un identifiant stable. lance d’abord "{ $backfill_command }"

journal.cli.journal.facet.transaction.exists = le chemin de transaction existe déjà : { $path }

journal.cli.journal.facet.transaction.rollback = échec de la transaction, qui a été annulée : { $primary }

journal.cli.journal.facet.transaction.rollback.failed = échec de la transaction ({ $primary }). son annulation a aussi échoué ({ $rollback_error })

journal.cli.journal.facet.trash.absent = cet élément n’est plus dans la corbeille

journal.cli.journal.facet.trash.busy = cet élément est déjà en cours de récupération ou d’effacement

journal.cli.journal.facet.trash.io = impossible de modifier ta corbeille : { $error }

journal.cli.journal.facet.trash.missing = il n’y a pas de tel { $item } dans ton journal

journal.cli.journal.facet.trash.unfinished = c’est dans la corbeille, qui finira de le ranger.

journal.cli.journal.facet.trash.unknown = cette version ne peut pas récupérer cet élément

journal.cli.journal.help.desc.doctor = vérifier l’état du journal et les prérequis locaux

journal.cli.journal.help.desc.down = arrêter ton journal

journal.cli.journal.help.desc.mcp = connecter des agents de programmation et examiner les modes de connexion { $term } locaux ou distants

journal.cli.journal.help.desc.open = ouvrir ton journal dans ton navigateur (par exemple : { $example_cmd })

journal.cli.journal.help.desc.setup = configurer ton journal sur cet ordinateur

journal.cli.journal.help.desc.status = indiquer si ton journal existe et combien de jours il contient

journal.cli.journal.help.desc.up = démarrer ton journal et attendre qu’il soit prêt

journal.cli.journal.help.overview = { $invocation } - le journal sur cet ordinateur{ $line_break }{ $line_break }Usage: { $syntax }{ $line_break }{ $line_break }{ $old_command } est devenu "{ $invocation }". Utilise cette commande pour les opérations sur le journal local.{ $line_break }{ $line_break }Commandes locales :{ $line_break }{ $commands }{ $line_break }{ $line_break }Commandes de gestion des processus :{ $line_break }{ $processes }{ $line_break }{ $line_break }Commandes propres au journal :{ $line_break }{ $local }{ $line_break }{ $line_break }Options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }Afficher cette aide{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }

journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }Afficher le chemin résolu du journal.

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }Afficher la racine du projet.

journal.cli.journal.help.setup.copy = utilisation : { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }Indiquer si le journal existe et combien de jours il contient.

journal.cli.journal.help.usage = Utilisation : { $syntax }

journal.cli.journal.helper.inspect = { $code } : impossible d’inspecter l’exécutable natif du journal : { $error }

journal.cli.journal.helper.missing.mac = { $code } : { $path }. Réinstalle l’app journal.

journal.cli.journal.helper.missing.other = { $code } : { $path }. Réinstalle { $package }.

journal.cli.journal.helper.mode.mac = { $code } : { $path }. Réinstalle l’app journal.

journal.cli.journal.helper.mode.other = { $code } : { $path }. Réinstalle { $package }.

journal.cli.journal.host.path.utf8 = impossible de résoudre le chemin natif du journal : le chemin résolu n’est pas en UTF-8 valide

journal.cli.journal.host.status.absent = Journal : { $path }{ $line_break }Source : { $source }{ $line_break }Existe : non{ $line_break }Jours : { $days }

journal.cli.journal.host.status.directory = impossible de lire l’état du journal natif : la racine du journal n’est pas un répertoire : { $path }

journal.cli.journal.host.status.exists = Journal : { $path }{ $line_break }Source : { $source }{ $line_break }Existe : oui{ $line_break }Jours : { $days }

journal.cli.journal.host.status.inspect = impossible de lire l’état du journal natif : impossible d’inspecter { $path } : { $error }

journal.cli.journal.host.status.mark = Marque : { $mark }

journal.cli.journal.host.status.mark.unavailable = indisponible pour l’instant

journal.cli.journal.host.status.utf8 = impossible de lire l’état du journal natif : le chemin résolu du journal n’est pas en UTF-8 valide

journal.cli.journal.indexer.argument.argument = argument inattendu

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } exige un nombre positif

journal.cli.journal.indexer.argument.drain = { $drain_flag } exige { $apply_flag }

journal.cli.journal.indexer.argument.duplicate = argument inattendu ou en double

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } exige { $path }

journal.cli.journal.indexer.argument.ios = indisponible sur { $ios }

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } exige { $agent }

journal.cli.journal.indexer.argument.missing.day = { $day_flag } exige { $day }

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } exige { $day }

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } exige { $day }

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } exige { $facet }

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } exige un entier positif ou nul

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } exige un entier positif ou nul

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } exige { $stream }

journal.cli.journal.indexer.argument.missing.top = { $top_flag } exige un entier positif ou nul

journal.cli.journal.indexer.argument.rescan.conflict = { $rescan_file_flag } ne peut pas être combiné avec { $rescan_flag } ni { $rescan_full_flag }

journal.cli.journal.indexer.argument.unsupported = fichier non pris en charge

journal.cli.journal.indexer.build.building = construction : en cours

journal.cli.journal.indexer.build.complete = construction : terminée

journal.cli.journal.indexer.build.unknown = construction : état inconnu

journal.cli.journal.indexer.calendar.at = ligne { $line } : { $reason }

journal.cli.journal.indexer.calendar.import = notes de calendrier ignorées dans { $rel } : { $error }

journal.cli.journal.indexer.calendar.line.repeat = la ligne { $line } de la note de calendrier répète un évènement

journal.cli.journal.indexer.calendar.line.skip = ligne { $line } de la note de calendrier ignorée : { $reason }

journal.cli.journal.indexer.calendar.segment = notes de calendrier ignorées : { $rel } ne se trouve pas dans un segment

journal.cli.journal.indexer.calendar.settings = l’évènement de calendrier dans { $path } sera listé dès que le fichier de paramètres sera lisible : { $error }

journal.cli.journal.indexer.calendar.source = seuls les flux et importations de calendrier servent à lire les notes de calendrier : { $rel }

journal.cli.journal.indexer.calendar.unlisted = note de calendrier non listée dans { $path } : { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } doit être une chaîne ou { $null_key }

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } doit valoir { $true_key } ou { $false_key }

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = le champ { $status_field } de la personne invitée doit être une chaîne ou { $null_key }

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = le champ { $you_field } de la personne invitée doit valoir { $true_key } ou { $false_key }

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } doit être un tableau

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } doit valoir { $added_changed_or_removed_key }

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } est hors de la plage horaire du segment

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } doit être une heure avec un décalage UTC

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = chaque personne invitée doit être représentée par un objet

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = impossible d’interpréter { $end_field } comme une date ou une heure

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } est antérieur au début

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } doit être une chaîne ou { $null_key }

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } et occurrence sont identiques à une ligne précédente

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } doit être une chaîne non vide

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field } doit valoir { $true_key } quand ce champ est présent

journal.cli.journal.indexer.calendar.validation.field.missing = { $key } est manquant

journal.cli.journal.indexer.calendar.validation.field.type = { $key } doit être une chaîne ou { $null_input }

journal.cli.journal.indexer.calendar.validation.file.encoding = le fichier n’est pas en { $encoding }

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = le fichier ne contient aucune note

journal.cli.journal.indexer.calendar.validation.file.lines = le fichier contient plus de 5 000 notes

journal.cli.journal.indexer.calendar.validation.file.size = le fichier contient plus de 8 { $unit }

journal.cli.journal.indexer.calendar.validation.filename = le nom du fichier doit être { $prefix }, suivi de 64 chiffres hexadécimaux en minuscules puis de { $suffix }

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } doit être une chaîne non vide

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } doit être une heure avec un décalage UTC

journal.cli.journal.indexer.calendar.validation.line.is.empty = la ligne est vide

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = la ligne n’est pas un objet { $json_key }

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = impossible d’interpréter { $occurrence_field } comme une date ou une heure

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } doit être une chaîne ou { $null_key }

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } doit être un objet ou { $null_key }

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } doit être une chaîne ou { $null_input }

journal.cli.journal.indexer.calendar.validation.segment.grid = le segment doit désigner une plage de 300 secondes sur la grille horaire du journal

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = le segment doit désigner une plage sur le jour correspondant

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $start_field } et { $end_field } doivent être des dates si et seulement si { $all_day_field } vaut { $true_key }

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } et { $end_field } doivent tous deux indiquer un décalage UTC ou n’en indiquer aucun

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = impossible d’interpréter { $start_field } comme une date ou une heure

journal.cli.journal.indexer.calendar.validation.start.is.missing = { $start_field } est manquant

journal.cli.journal.indexer.calendar.validation.version = { $v_field } doit valoir 1

journal.cli.journal.indexer.chunker.activity = version de l’activité du bureau non prise en charge

journal.cli.journal.indexer.chunker.calendar = note de calendrier ignorée : { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
    [one] Espaces réduits sur { $collapsed } ligne Markdown trop longue pendant l’indexation
    [many] Espaces réduits sur { $collapsed } de lignes Markdown trop longues pendant l’indexation
   *[other] Espaces réduits sur { $collapsed } lignes Markdown trop longues pendant l’indexation
}

journal.cli.journal.indexer.classification.absent = classifications : base de données absente

journal.cli.journal.indexer.classification.complete = classifications : terminées ({ $processed } traités, { $unclassified } sans classification)

journal.cli.journal.indexer.classification.incomplete = classifications : fichier annexe incomplet à la position "{ $cursor }" (lance "{ $repair }")

journal.cli.journal.indexer.classification.mismatch = classifications : couverture incohérente à la position "{ $cursor }" (traités : { $processed }, restants : { $remaining }, manquants : { $missing }, sans classification : { $unclassified })

journal.cli.journal.indexer.classification.missing = { $missing ->
    [one] couverture incohérente des classifications de blocs : { $missing } ligne manquante
    [many] couverture incohérente des classifications de blocs : { $missing } de lignes manquantes
   *[other] couverture incohérente des classifications de blocs : { $missing } lignes manquantes
}

journal.cli.journal.indexer.classification.progress = classifications : en cours à la position "{ $cursor }" (traités : { $processed }, restants : { $remaining }, manquants : { $missing }, sans classification : { $unclassified })

journal.cli.journal.indexer.classification.stall = traitement rétroactif de la classification des blocs bloqué : { $err }

journal.cli.journal.indexer.classification.stalled = classifications : bloquées à "{ $path }" (traités : { $processed }, restants : { $remaining }, manquants : { $missing }, sans classification : { $unclassified })

journal.cli.journal.indexer.classification.unready = classifications : pas prêtes à la position "{ $cursor }" (lance "{ $repair_command }")

journal.cli.journal.indexer.database.absent = index : absent

journal.cli.journal.indexer.database.files = fichiers : { $discovered } sur le disque, { $indexed } indexés, { $current } à jour, { $stale } obsolètes, { $missing } manquants, { $failed } en échec, { $orphaned } orphelins, { $retained } gardés jusqu’au réexamen complet, { $ineligible_rows } devenus non indexables mais toujours présents dans la recherche, { $unreadable } illisibles, { $ineligible } non indexables

journal.cli.journal.indexer.database.present = index : présent

journal.cli.journal.indexer.database.sqlite = ce n’est pas une base de données { $sqlite }

journal.cli.journal.indexer.database.unreadable = index : illisible ({ $reason })

journal.cli.journal.indexer.discovery.listing = impossible de parcourir le motif glob : erreur de lecture de `{ $path }` : { $error }

journal.cli.journal.indexer.discovery.pattern = motif glob non valide : { $error }

journal.cli.journal.indexer.discovery.prefix = le chemin trouvé { $path } ne se trouve pas sous la racine { $root }

journal.cli.journal.indexer.discovery.relative = le chemin trouvé n’est pas en { $encoding } valide : { $path }

journal.cli.journal.indexer.discovery.root = la racine du motif glob n’est pas en { $encoding } valide : { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
    [one] { $processed } mise à jour de recherche appliquée ; échecs : { $failed } ; encore en attente : { $remaining } { $remaining ->
        [one] entrée
        [many] d’entrées
       *[other] entrées
        }.
    [many] { $processed } de mises à jour de recherche appliquées ; échecs : { $failed } ; encore en attente : { $remaining } { $remaining ->
        [one] entrée
        [many] d’entrées
       *[other] entrées
        }.
   *[other] { $processed } mises à jour de recherche appliquées ; échecs : { $failed } ; encore en attente : { $remaining } { $remaining ->
        [one] entrée
        [many] d’entrées
       *[other] entrées
        }.
}

journal.cli.journal.indexer.edge.blob = la ligne du lien contient un blob non pris en charge

journal.cli.journal.indexer.edge.day = Jour du lien non valide : { $day }

journal.cli.journal.indexer.edge.dst = la ligne du lien exige une chaîne { $dst_field } non vide

journal.cli.journal.indexer.edge.event = l’horodatage de l’évènement est hors de la plage { $integer }

journal.cli.journal.indexer.edge.integer = le champ entier { $field } du lien est hors de la plage { $integer }

journal.cli.journal.indexer.edge.json = impossible d’analyser la source { $json } du lien pour { $path } : { $error }

journal.cli.journal.indexer.edge.kind = Type de lien inconnu : { $kind }

journal.cli.journal.indexer.edge.path = chemin des observations non valide : { $path }

journal.cli.journal.indexer.edge.payload = la charge utile de { $source } doit être un objet { $json }. type reçu : { $value_type }

journal.cli.journal.indexer.edge.refresh = Mise à jour des liens ignorée pour { $rel } : { $error }

journal.cli.journal.indexer.edge.relation = il manque { $kind_field } dans la relation de l’observation

journal.cli.journal.indexer.edge.segment.day = Jour du segment non valide : { $day }

journal.cli.journal.indexer.edge.segment.key = Clé de segment non valide : { $segment }

journal.cli.journal.indexer.edge.segment.time = l’horodatage du segment est hors de la plage { $integer }

journal.cli.journal.indexer.edge.src = la ligne du lien exige une chaîne { $src_field } non vide

journal.cli.journal.indexer.edge.string = impossible de reproduire { $python } pour la valeur de type { $value_type } du champ { $field }

journal.cli.journal.indexer.edge.target = { $target_field } de la relation de l’observation doit être une chaîne non vide

journal.cli.journal.indexer.edge.type = le type de lien pour { $source } doit être une chaîne. type reçu : { $value_type }

journal.cli.journal.indexer.edge.unsupported = le champ de lien { $field } ne prend pas en charge { $value_type }

journal.cli.journal.indexer.error.file = échec de rescan-file : { $detail }

journal.cli.journal.indexer.error.rebuild = impossible de reconstruire les liens : { $detail }

journal.cli.journal.indexer.error.reset = échec de la réinitialisation : { $detail }

journal.cli.journal.indexer.error.scan = échec de l’analyse : { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = impossible d’ajouter l’appartenance de l’activité pour { $rel } : { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = impossible d’ajouter la provenance de l’activité pour { $rel } : { $error }

journal.cli.journal.indexer.files.calendar.listing = impossible de lister le calendrier pour { $rel } : { $error }

journal.cli.journal.indexer.files.calendar.note.insert = impossible d’ajouter la note de calendrier pour { $rel } : { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = impossible d’ajouter le décalage du groupe de blocs pour { $rel } : { $error }

journal.cli.journal.indexer.files.chunk.insert = impossible d’ajouter le bloc pour { $rel } : { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = impossible d’associer le bloc à sa source pour { $rel } : { $error }

journal.cli.journal.indexer.files.classification.insert = impossible d’ajouter la classification pour { $rel } : { $error }

journal.cli.journal.indexer.files.content.read = impossible de lire le contenu de { $rel } : { $error }

journal.cli.journal.indexer.files.facet = impossible d’analyser la déclaration de facette pour { $rel } : { $error }

journal.cli.journal.indexer.files.hidden = { $rel } est pour l’instant exclu de la recherche : { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = impossible de sérialiser la chaîne du souvenir pour { $rel } : { $error }

journal.cli.journal.indexer.files.memory.missing = original validé du souvenir manquant pour { $rel }

journal.cli.journal.indexer.files.memory.origin.serialization = impossible de sérialiser l’origine du souvenir pour { $rel } : { $error }

journal.cli.journal.indexer.files.memory.original.insert = impossible d’ajouter l’original du souvenir pour { $rel } : { $error }

journal.cli.journal.indexer.files.memory.utf = l’original du souvenir pour { $rel } n’est pas en { $utf } : { $error }

journal.cli.journal.indexer.files.partial = { $rel } est pour l’instant partiellement exclu de la recherche : { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = impossible d’ajouter la source du texte à l’écran pour { $rel } : { $error }

journal.cli.journal.indexer.generation.locked = génération : { $generation } (cette version lit jusqu’à { $known } ; écriture : non)

journal.cli.journal.indexer.generation.writable = génération : { $generation } (cette version lit jusqu’à { $known } ; écriture : oui)

journal.cli.journal.indexer.help.drain = Usage: { $syntax }{ $line_break }applique les mises à jour de recherche en attente. { $force_flag } inclut les nouvelles tentatives différées.{ $line_break }{ $budget_seconds_flag } arrête le traitement de la file après N secondes. Une mise à jour de tout le journal ne démarre pas s’il reste moins de 300 secondes et reste en attente.

journal.cli.journal.indexer.help.main = Utilisation : { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = Utilisation : { $syntax }

journal.cli.journal.indexer.help.status = Utilisation : { $syntax }

journal.cli.journal.indexer.hidden.activity = impossible de savoir si cette activité est masquée : { $rel } est illisible : { $error }

journal.cli.journal.indexer.hidden.damaged = impossible de savoir si cette activité est masquée : { $path } a une ligne qui n’est pas un élément

journal.cli.journal.indexer.hidden.days = impossible de savoir quels jours de données du corps sont masqués : { $path } est illisible

journal.cli.journal.indexer.hidden.trash = impossible de savoir ce que le journal recrée : { $error }

journal.cli.journal.indexer.hidden.week = impossible de savoir ce qui est exclu de la page de cette semaine : { $path } est illisible

journal.cli.journal.indexer.hidden.weeks = impossible de savoir ce qui est exclu des pages hebdomadaires : { $path } est illisible

journal.cli.journal.indexer.merge.commit = l’index est correct et a seulement besoin d’être compacté : impossible de valider la fusion { $fts } : { $error }

journal.cli.journal.indexer.merge.failed = l’index est correct et a seulement besoin d’être compacté : échec de la fusion { $fts } : { $error }

journal.cli.journal.indexer.merge.start = l’index est correct et a seulement besoin d’être compacté : impossible de démarrer la transaction de fusion { $fts } : { $error }

journal.cli.journal.indexer.migration.child = la migration des données agrégées du segment a conservé { $rel_segment } : fichier enfant obsolète { $rel }

journal.cli.journal.indexer.migration.discovery = la migration des données agrégées du segment a conservé { $rel_segment } : échec de la découverte des talents : { $error }

journal.cli.journal.indexer.migration.files = des fichiers d’index subsistent après la migration : { $paths }

journal.cli.journal.indexer.migration.mtime = la migration des données agrégées du segment a conservé { $rel_segment } : impossible de lire la date de modification de { $rel } : { $error }

journal.cli.journal.indexer.migration.retained = la migration des données agrégées du segment a conservé { $rel } : { $error }

journal.cli.journal.indexer.migration.unclassified = la migration des données agrégées du segment a conservé { $rel_segment } : Markdown de talent non classé { $rel }

journal.cli.journal.indexer.original.incomplete = l’original du souvenir est incomplet pour { $rel } : { $state }

journal.cli.journal.indexer.original.retained = impossible de vérifier l’original du souvenir pour { $rel } ; index en cache conservé : { $state }

journal.cli.journal.indexer.original.state.absent = absent

journal.cli.journal.indexer.original.state.corrupt = corrompu

journal.cli.journal.indexer.original.state.deleted = supprimé

journal.cli.journal.indexer.original.state.ready = prêt

journal.cli.journal.indexer.original.state.staged = préparé

journal.cli.journal.indexer.original.state.unavailable = indisponible ({ $detail })

journal.cli.journal.indexer.original.state.unready = pas prêt

journal.cli.journal.indexer.path.ready = recherche par chemin : prête

journal.cli.journal.indexer.path.unready = recherche par chemin : pas prête

journal.cli.journal.indexer.progress.absent = classification : absente

journal.cli.journal.indexer.progress.complete = classification : terminée

journal.cli.journal.indexer.progress.incomplete = classification : incomplète

journal.cli.journal.indexer.progress.stalled = classification : bloquée à { $path }

journal.cli.journal.indexer.progress.unknown = classification : bloquée à un chemin inconnu

journal.cli.journal.indexer.query.column.agent = Agent

journal.cli.journal.indexer.query.column.day = Jour

journal.cli.journal.indexer.query.absent = l’index du journal est absent : { $path }

journal.cli.journal.indexer.query.column.facet = Facette

journal.cli.journal.indexer.query.empty = l’index du journal est vide : { $path }

journal.cli.journal.indexer.query.error = { $command } : { $detail }

journal.cli.journal.indexer.query.input = impossible de lire l’entrée standard : { $error }

journal.cli.journal.indexer.query.locked = l’index du journal est verrouillé ({ $path }) : { $detail }

journal.cli.journal.indexer.query.more = ... +{ $remaining } de plus

journal.cli.journal.indexer.query.none = Aucun résultat

journal.cli.journal.indexer.query.output = impossible d’écrire sur la sortie standard : { $error }

journal.cli.journal.indexer.query.owner = la requête sur les connexions exige le propriétaire

journal.cli.journal.indexer.query.prompt = recherche>

journal.cli.journal.indexer.query.showing = { $total ->
    [one] Affichage de { $first } à { $last } sur { $total } résultat
    [many] Affichage de { $first } à { $last } sur { $total } de résultats
   *[other] Affichage de { $first } à { $last } sur { $total } résultats
}

journal.cli.journal.indexer.query.total = { $total ->
    [one] Total : { $total } bloc
    [many] Total : { $total } de blocs
   *[other] Total : { $total } blocs
}

journal.cli.journal.indexer.query.unreadable = l’index du journal est illisible ({ $path }) : { $detail }

journal.cli.journal.indexer.receipt.absent = dernière analyse : non consignée

journal.cli.journal.indexer.receipt.full.finished = dernière analyse : complète le { $time }, indexés : { $indexed }, retirés : { $removed }, échecs : { $failed }

journal.cli.journal.indexer.receipt.full.stopped = dernière analyse : complète le { $time }, arrêtée : { $error }

journal.cli.journal.indexer.receipt.light.finished = dernière analyse : légère le { $time }, indexés : { $indexed }, retirés : { $removed }, échecs : { $failed }

journal.cli.journal.indexer.receipt.light.stopped = dernière analyse : légère le { $time }, arrêtée : { $error }

journal.cli.journal.indexer.rel.absolute = { $rel } doit être { $rel }atif au journal

journal.cli.journal.indexer.rel.backslash = les séparateurs de { $rel } doivent suivre le format { $posix }

journal.cli.journal.indexer.rel.empty = { $rel } doit être non vide

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } ne doit contenir aucun composant vide, { $current_component } ou { $parent_component }

journal.cli.journal.indexer.rel.trash = { $rel } ne doit pas désigner la corbeille

journal.cli.journal.indexer.scan.calendar.invites = invitations de calendrier pas encore liées : { $error }

journal.cli.journal.indexer.scan.connections = Aucune nouvelle connexion n’a été ajoutée lors de cette analyse. Lance { $rebuild_command } pour actualiser celles qui sont encore en attente.

journal.cli.journal.indexer.scan.connections.failed = connexions non vérifiées à la lumière des changements d’entités : { $error }

journal.cli.journal.indexer.scan.deferred = une analyse complète de la recherche traite déjà ces modifications. cette vérification les lui a laissées. lance { $status_command } pour en savoir plus.

journal.cli.journal.indexer.scan.edge.skip = Extraction des liens ignorée pour { $rel } : { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
    [one] { $indexed } fichier indexé, { $removed } retirés, { $skipped } ignorés, { $failed } en échec
    [many] { $indexed } de fichiers indexés, { $removed } retirés, { $skipped } ignorés, { $failed } en échec
   *[other] { $indexed } fichiers indexés, { $removed } retirés, { $skipped } ignorés, { $failed } en échec
}

journal.cli.journal.indexer.scan.failure = { $failed ->
    [one] { $command } : impossible d’indexer { $failed } mise à jour. Voir les avertissements ci-dessus
    [many] { $command } : impossible d’indexer { $failed } de mises à jour. Voir les avertissements ci-dessus
   *[other] { $command } : impossible d’indexer { $failed } mises à jour. Voir les avertissements ci-dessus
}

journal.cli.journal.indexer.scan.invalid.segment = Extraction des liens ignorée pour { $rel } : clé de segment non valide { $segment }

journal.cli.journal.indexer.scan.mtime = impossible de lire la date de modification de { $rel } : { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
    [one] l’analyse légère a gardé { $count } ligne obsolète pour le jour { $day } : aucun fichier trouvé ce jour-là. Relance avec { $full_flag } pour la retirer
    [many] l’analyse légère a gardé { $count } de lignes obsolètes pour le jour { $day } : aucun fichier trouvé ce jour-là. Relance avec { $full_flag } pour les retirer
   *[other] l’analyse légère a gardé { $count } lignes obsolètes pour le jour { $day } : aucun fichier trouvé ce jour-là. Relance avec { $full_flag } pour les retirer
}

journal.cli.journal.indexer.scan.summary = { $indexed ->
    [one] { $indexed } fichier indexé, { $removed } retirés, { $skipped } ignorés
    [many] { $indexed } de fichiers indexés, { $removed } retirés, { $skipped } ignorés
   *[other] { $indexed } fichiers indexés, { $removed } retirés, { $skipped } ignorés
}

journal.cli.journal.indexer.speaker.duplicate = { $field } { $sentence } en double dans la transcription du lien de la personne qui parle pour { $composite_id }

journal.cli.journal.indexer.speaker.missing = transcription du lien de la personne qui parle manquante pour { $composite_id }

journal.cli.journal.indexer.speaker.unresolved = transcription du lien de la personne qui parle non résolue pour { $composite_id }

journal.cli.journal.indexer.status.check = dernière vérification de recherche : le { $time }, indexés : { $indexed }, retirés : { $removed }

journal.cli.journal.indexer.status.check.absent = dernière vérification de recherche : non consignée

journal.cli.journal.indexer.status.check.overdue = dernière vérification de recherche : en retard, elle a depuis démarré sans aboutir

journal.cli.journal.indexer.status.failure = échec : { $reason }

journal.cli.journal.indexer.status.health = état : { $state } ({ $description })

journal.cli.journal.indexer.status.queued = en file d’attente : { $queued }

journal.cli.journal.indexer.status.removals = retraits encore en attente : { $removals }

journal.cli.journal.indexer.status.wait.days = le plus ancien en file : { $days } j { $hours } h

journal.cli.journal.indexer.status.wait.hours = le plus ancien en file : { $hours } h { $minutes } min

journal.cli.journal.indexer.status.wait.minutes = le plus ancien en file : { $minutes } min

journal.cli.journal.indexer.status.wait.seconds = le plus ancien en file : { $seconds } s

journal.cli.journal.indexer.store.admission = impossible d’obtenir l’accès en écriture à l’index pour { $operation } : { $cause }

journal.cli.journal.indexer.store.busy = accès en écriture à l’index occupé pour { $operation } : { $cause }

journal.cli.journal.indexer.store.encoding = le chemin n’est pas en { $encoding } valide : { $path }

journal.cli.journal.indexer.store.generation = une version plus récente de { $brand } a écrit l’index de recherche (génération { $found } ; cette version lit jusqu’à { $known }). cette version laisse donc l’index intact

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command } : { $cause }

journal.cli.journal.indexer.store.missing = fichier introuvable : { $path }

journal.cli.journal.indexer.store.original = impossible de vérifier l’original du souvenir à { $path }. l’index en cache est conservé. réessaie quand la source est lisible : { $detail }

journal.cli.journal.indexer.store.outside = le fichier se trouve hors du répertoire du journal : { $path }

journal.cli.journal.indexer.stream.json = échec du repère de flux { $syntax } pour { $path } : { $error }

journal.cli.journal.indexer.stream.path = échec du chemin du repère de flux pour { $rel_segment } : { $error }

journal.cli.journal.indexer.stream.read = impossible de lire le repère de flux à { $path } : { $error }

journal.cli.journal.indexer.warning = avertissement : { $warning }

journal.cli.journal.init.already.done = ton journal est déjà configuré. exécute { $cmd } pour vérifier.

journal.cli.journal.init.cancelled = configuration annulée.

journal.cli.journal.init.error.request = échec de la requête de configuration : { $message }

journal.cli.journal.init.error.utf8 = les arguments de { $cmd } doivent être en UTF-8 valide.

journal.cli.journal.init.finalized = la configuration est terminée.

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }configurer un nouveau journal depuis le terminal sans ouvrir de navigateur.{ $line_break }{ $line_break }sous-commandes :{ $line_break }  { $sub_status }    afficher la progression actuelle et la marque{ $line_break }  { $sub_mark }      afficher ou régénérer une proposition de marque{ $line_break }  { $sub_lock }      verrouiller de façon permanente la marque proposée{ $line_break }  { $sub_thinking }  enregistrer un choix de réflexion ({ $choices }){ $line_break }  { $sub_finalize }  terminer la configuration ({ $flag_tz } facultatif){ $line_break }{ $line_break }choix de réflexion :{ $line_break }  { $tok_local }         exécuter un modèle sur cet ordinateur{ $line_break }  { $tok_byo }           utiliser ton propre modèle{ $line_break }  { $tok_conf }  utiliser le traitement confidentiel{ $line_break }  { $tok_later }         choisir plus tard{ $line_break }{ $line_break }options :{ $line_break }  { $flag_accept }      verrouiller la proposition de marque actuelle ou nouvellement générée{ $line_break }  { $flag_prop }  verrouiller un identifiant de proposition précis{ $line_break }  { $flag_think }     choisir la réflexion ({ $choices }){ $line_break }  { $flag_tz }     définir un nom de fuseau horaire IANA{ $line_break }  { $flag_json }             afficher une sortie lisible par machine

journal.cli.journal.init.mark.already.locked = la marque de ton journal est déjà verrouillée et ne peut pas être régénérée.

journal.cli.journal.init.mark.conflict = cette proposition de marque n’est plus actuelle. exécute { $cmd } pour voir l’identifiant de proposition actuel.

journal.cli.journal.init.mark.locked = Marque verrouillée : { $mark }

journal.cli.journal.init.mark.locked.mismatch = la marque de ton journal est déjà verrouillée sur un autre identifiant ({ $current }).

journal.cli.journal.init.noninteractive.mark = la marque de ton journal n’est pas encore verrouillée. passe { $flag_a } ou { $flag_b }, ou exécute d’abord { $cmd }.

journal.cli.journal.init.noninteractive.thinking = aucune option de réflexion n’est encore enregistrée. passe { $flag }.

journal.cli.journal.init.partial.mark.locked = note : la marque de ton journal est déjà verrouillée de façon permanente ({ $mark }).

journal.cli.journal.init.prompt.mark = verrouiller cette marque, en régénérer une nouvelle ou quitter ? { $keys } :

journal.cli.journal.init.prompt.mark.invalid = saisis { $lock } pour verrouiller, { $regen } pour régénérer ou { $quit } pour quitter.

journal.cli.journal.init.prompt.thinking = choisis la réflexion ({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }) :

journal.cli.journal.init.prompt.timezone = fuseau horaire (nom IANA, appuie sur Entrée pour garder l’actuel) :

journal.cli.journal.init.recovery.paused = ton journal est en pause en récupération. exécute { $cmd } pour vérifier.

journal.cli.journal.init.status.done = Configuration : terminée

journal.cli.journal.init.status.mark.locked = Marque (verrouillée) : { $mark }

journal.cli.journal.init.status.mark.proposed = Marque (proposée) : { $mark }

journal.cli.journal.init.status.mark.unavailable = Marque : indisponible pour l’instant

journal.cli.journal.init.status.mark.uncommitted = Marque : pas encore configurée

journal.cli.journal.init.status.pending = Configuration : incomplète

journal.cli.journal.init.status.proposal = Identifiant de proposition : { $id }

journal.cli.journal.init.status.recovery = Configuration : en pause en récupération ({ $state })

journal.cli.journal.init.status.thinking.saved = Réflexion : { $choice }

journal.cli.journal.init.status.thinking.unset = Réflexion : pas encore choisie

journal.cli.journal.init.thinking.download.failed = choix de réflexion { $local } enregistré, mais le téléchargement du modèle n’a pas démarré : { $detail }

journal.cli.journal.init.thinking.label.byo = ton propre modèle

journal.cli.journal.init.thinking.label.confidential = traitement confidentiel

journal.cli.journal.init.thinking.local.unavailable = la réflexion locale n’est pas disponible sur cet ordinateur. choisis une option parmi : { $tok_byo } (ton propre modèle), { $tok_conf } (traitement confidentiel) ou { $tok_later }.

journal.cli.journal.init.thinking.saved = choix de réflexion enregistré : { $choice }

journal.cli.journal.init.usage.flags.conflict = choisis { $flag_a } ou { $flag_b }, pas les deux.

journal.cli.journal.init.usage.invalid.thinking = option de réflexion inconnue "{ $choice }". options valides : { $tok_local }, { $tok_byo } (ton propre modèle), { $tok_conf } (traitement confidentiel) ou { $tok_later }.

journal.cli.journal.init.usage.missing.proposal = passe l’identifiant de proposition obtenu avec { $cmd }.

journal.cli.journal.init.usage.missing.thinking = choisis une option de réflexion : { $tok_local }, { $tok_byo } (ton propre modèle), { $tok_conf } (traitement confidentiel) ou { $tok_later }.

journal.cli.journal.init.usage.missing.value = valeur manquante pour { $flag }.

journal.cli.journal.init.usage.unknown = option ou argument inconnu pour { $cmd } : { $arg }

journal.cli.journal.local.directory = ce n’est pas un vrai répertoire : { $path }

journal.cli.journal.local.failure = { $invocation } { $token } : { $message }

journal.cli.journal.local.resolution.config = impossible de trouver le journal : impossible de décoder la configuration

journal.cli.journal.local.resolution.home = impossible de trouver le journal : répertoire personnel indisponible

journal.cli.journal.local.unknown = opération locale inconnue

journal.cli.journal.lock.argument = argument inattendu

journal.cli.journal.lock.failed = impossible d’effacer le code PIN du tableau de bord. réessaie.

journal.cli.journal.lock.help = Usage: { $syntax }{ $line_break }{ $line_break }Effacer le code PIN du tableau de bord de ce journal.

journal.cli.journal.lock.off = le code PIN du tableau de bord est désactivé.

journal.cli.journal.notify.error.facet = { $invocation } : erreur : { $option } n’est plus pris en charge. Indique la facette dans { $action_flag }, par exemple { $action_flag } { $example }.

journal.cli.journal.notify.error.integer = { $invocation } : erreur : l’argument { $auto_dismiss_flag } exige un entier valide. valeur reçue : "{ $value }"

journal.cli.journal.notify.error.message = { $invocation } : erreur : arguments obligatoires : { $positional }

journal.cli.journal.notify.error.unknown = { $invocation } : erreur : arguments inconnus : { $token }

journal.cli.journal.notify.error.value = { $invocation } : erreur : l’option { $option } attend un argument

journal.cli.journal.notify.failed = Impossible d’envoyer la notification ({ $channel } est-il en cours d’exécution ?)

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }Envoyer une notification via { $channel }{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $positional }texte de la notification{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }titre de la notification{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }nom de l’icône { $icon_set } (par défaut : { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }nom de l’évènement (par défaut : { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }chemin d’URL à ouvrir au clic{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }nom de l’app source{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }texte ou nombre du badge{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        fermer automatiquement après N millisecondes{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }empêcher la fermeture de la notification{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Activer la sortie détaillée{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Activer les logs de débogage

journal.cli.journal.notify.sent = Notification envoyée

journal.cli.journal.notify.utf8 = échec de la notification du journal natif : les arguments fournis ne sont pas en UTF-8 valide

journal.cli.journal.process.admission = échec de l’admission du processus du journal : { $detail }

journal.cli.journal.process.body = impossible de lancer le processus natif du journal : aucune implémentation native pour { $token }

journal.cli.journal.process.launch = impossible de lancer le processus natif du journal : { $error }

journal.cli.journal.recovery.error.creds.field = dans le fichier d’identifiants de stockage, le champ "{ $field }" est manquant ou invalide.

journal.cli.journal.recovery.error.creds.json = impossible de lire le fichier d’identifiants de stockage comme un objet { $json }.

journal.cli.journal.recovery.error.creds.read = impossible de lire le fichier d’identifiants de stockage ({ $reason }).

journal.cli.journal.recovery.error.key.cancelled = saisie de la clé de récupération annulée.

journal.cli.journal.recovery.error.key.empty = la clé de récupération ne peut pas être vide.

journal.cli.journal.recovery.error.key.large = l’entrée de la clé de récupération est trop volumineuse.

journal.cli.journal.recovery.error.key.read = impossible de lire la clé de récupération ({ $reason }).

journal.cli.journal.recovery.error.key.tty = aucun terminal interactif disponible pour saisir une clé de récupération masquée. passe { $flag_a } ou { $flag_b }.

journal.cli.journal.recovery.error.request = échec de la requête de récupération : { $message }

journal.cli.journal.recovery.error.utf8 = les arguments de { $cmd } doivent être en UTF-8 valide.

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }inspecter, relancer ou arrêter la récupération du journal en pause sur cet ordinateur sans appareil associé.{ $line_break }{ $line_break }sous-commandes :{ $line_break }  { $sub_status }  afficher si ton journal est en pause en récupération{ $line_break }  { $sub_retry }   relancer une restauration de récupération en attente{ $line_break }  { $sub_stop }    arrêter une restauration de récupération active{ $line_break }{ $line_break }options de nouvelle tentative :{ $line_break }  { $flag_file }     lire la clé de récupération depuis un fichier{ $line_break }  { $flag_stdin }           lire la clé de récupération depuis l’entrée standard{ $line_break }  { $flag_snap }              vérifier l’identifiant d’instantané attendu{ $line_break }  { $flag_sub }          vérifier le sous-arbre attendu{ $line_break }  { $flag_byo }  lire les identifiants de ton propre stockage depuis un fichier{ $line_break }  { $flag_broker }       confirmer l’URL du portail des services pour actualiser les identifiants de sauvegarde enregistrés{ $line_break }  { $flag_json }                         afficher une sortie lisible par machine

journal.cli.journal.recovery.not.paused = ton journal n’est pas en pause en récupération.

journal.cli.journal.recovery.retry.accepted = restauration de récupération terminée.

journal.cli.journal.recovery.retry.prompt = clé de récupération :

journal.cli.journal.recovery.status.active.no = En cours : non

journal.cli.journal.recovery.status.active.unknown = En cours : inconnu

journal.cli.journal.recovery.status.active.yes = En cours : oui

journal.cli.journal.recovery.status.snapshot = Instantané : { $snapshot }

journal.cli.journal.recovery.status.source.byo = Source : ton propre stockage ({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = Source : sauvegarde chiffrée (exploitée par { $company })

journal.cli.journal.recovery.status.state = Récupération : { $state }

journal.cli.journal.recovery.status.subtree = Sous-arbre : { $subtree }

journal.cli.journal.recovery.stop.done = récupération arrêtée.

journal.cli.journal.recovery.usage.key.argv = passe la clé de récupération avec { $flag_a }, { $flag_b } ou l’invite masquée plutôt que sur la ligne de commande.

journal.cli.journal.recovery.usage.key.conflict = choisis { $flag_a } ou { $flag_b }, pas les deux.

journal.cli.journal.recovery.usage.missing.value = valeur manquante pour { $flag }.

journal.cli.journal.recovery.usage.unknown = option ou argument inconnu pour { $cmd } : { $arg }

journal.cli.journal.resolution.config = impossible de trouver le journal natif : impossible de décoder la configuration

journal.cli.journal.resolution.home = impossible de trouver le journal natif : répertoire personnel indisponible

journal.cli.journal.root.inspect = impossible de résoudre la racine du projet du journal natif : impossible d’inspecter l’exécutable actuel : { $error }

journal.cli.journal.root.package = impossible de résoudre la racine du projet du journal natif : copie du dépôt source ou paquet { $product } installé introuvable depuis { $path }

journal.cli.sol.call.activities.day.invalid = Erreur : jour non valide "{ $value }"

journal.cli.sol.call.activities.day.missing = Erreur : jour obligatoire (passe-le en argument ou définis { $literal_1 }).

journal.cli.sol.call.activities.empty = Aucune activité trouvée.

journal.cli.sol.call.activities.exists = Erreur : cette activité existe déjà : { $detail }

journal.cli.sol.call.activities.facet.missing = Erreur : facette obligatoire (passe-la en argument ou définis { $literal_1 }).

journal.cli.sol.call.activities.facet.unknown = Erreur : activité inconnue pour la facette "{ $facet }" : { $activity_type }

journal.cli.sol.call.activities.kind.option = Erreur : option { $literal_1 } obligatoire.

journal.cli.sol.call.activities.kind.required = Erreur : activité obligatoire.

journal.cli.sol.call.activities.participation.array = Erreur : { $literal_1 } doit être un tableau

journal.cli.sol.call.activities.participation.confidence = Erreur : dans { $literal_1 }[{ $index }], "{ $literal_2 }" doit être un nombre

journal.cli.sol.call.activities.participation.context = Erreur : dans { $literal_1 }[{ $index }], "{ $literal_2 }" doit être une chaîne

journal.cli.sol.call.activities.participation.name = Erreur : { $literal_1 }[{ $index }] exige une chaîne non vide "{ $literal_2 }"

journal.cli.sol.call.activities.participation.object = Erreur : { $literal_1 }[{ $index }] doit être un objet

journal.cli.sol.call.activities.participation.role = Erreur : rôle "{ $role }" non valide dans { $literal_1 }[{ $index }] (valeurs possibles : ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = Erreur : source "{ $source }" non valide dans { $literal_1 }[{ $index }] (valeurs possibles : ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = Erreur : champs non autorisés pour la mise à jour : { $fields }

journal.cli.sol.call.activities.patch.empty = Erreur : la mise à jour doit fournir au moins un champ modifiable.

journal.cli.sol.call.activities.range.options = Erreur : { $literal_1 } est incompatible avec { $literal_2 }/{ $literal_3 }.

journal.cli.sol.call.activities.range.reversed = Erreur : { $literal_1 } ({ $end_day }) ne doit pas être antérieur à { $literal_2 } ({ $start_day })

journal.cli.sol.call.activities.segment.invalid = Erreur : valeur "{ $segment }" non valide pour { $literal_1 } (format attendu : { $literal_2 })

journal.cli.sol.call.activities.source.create = Erreur : { $literal_1 } doit valoir "{ $literal_2 }".

journal.cli.sol.call.activities.source.list = Erreur : { $literal_1 } doit valoir "{ $literal_2 }" ou "{ $literal_3 }".

journal.cli.sol.call.activities.span.absent = activité introuvable : { $span_id }

journal.cli.sol.call.activities.span.missing = Erreur : argument "{ $literal_1 }" manquant.

journal.cli.sol.call.activities.stdin.json = Erreur : { $literal_1 } non valide sur l’entrée standard : { $error }

journal.cli.sol.call.activities.stdin.object = Erreur : objet { $literal_1 } attendu sur l’entrée standard.

journal.cli.sol.call.activities.title.option = Erreur : option { $literal_1 } obligatoire.

journal.cli.sol.call.activities.title.required = Erreur : titre obligatoire.

journal.cli.sol.call.body.coverage = couverture : du { $start } au { $end }

journal.cli.sol.call.body.day = jour : { $day }

journal.cli.sol.call.body.days = jours : { $days }

journal.cli.sol.call.body.entries = entrées : { $count }

journal.cli.sol.call.body.imports = importations : { $imported }

journal.cli.sol.call.body.range = plage : de { $start } à { $end }

journal.cli.sol.call.body.sources = sources : { $sources }

journal.cli.sol.call.body.unreadable = impossible de lire la réponse de l’app Corps.

journal.cli.sol.call.facets.accepted = La facette candidate "{ $name_key }" a été acceptée sous le nom "{ $facet }".

journal.cli.sol.call.facets.action = Résultat de { $action } pour "{ $name_key }" : { $result }

journal.cli.sol.call.facets.already.accepted = La facette candidate "{ $name_key }" a déjà été acceptée.

journal.cli.sol.call.facets.already.dismissed = La facette candidate "{ $name_key }" a déjà été ignorée.

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = La facette candidate "{ $name_key }" a été ignorée.

journal.cli.sol.call.facets.empty = Aucune facette candidate trouvée.

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = l’opération continue côté serveur. { $literal_1 } indique sa progression.

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = l’opération s’est terminée sans activer le traitement confidentiel. vérifie avec { $literal_1 }.

journal.cli.sol.call.thinking.lane = voie active : { $lane }

journal.cli.sol.call.thinking.next = étape suivante : { $literal_1 }

journal.cli.sol.call.thinking.not.ready = pas prêt

journal.cli.sol.call.thinking.operation = opération : { $operation_phase }

journal.cli.sol.call.thinking.portal = continue dans le navigateur { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = prêt

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } avec action possible : { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  transcriptions:{ $n_transcripts } percepts:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = Erreur : impossible d’utiliser { $literal_1 } et { $literal_2 } ensemble.

journal.cli.sol.call.transcripts.heading.percepts = Percepts :

journal.cli.sol.call.transcripts.heading.transcripts = Transcriptions :

journal.cli.sol.call.transcripts.length.integer = Erreur : l’option { $literal_1 } exige un entier.

journal.cli.sol.call.transcripts.max.integer = Erreur : l’option { $literal_1 } exige un entier.

journal.cli.sol.call.transcripts.month.empty = Aucune donnée pour { $month }.

journal.cli.sol.call.transcripts.none = (aucun)

journal.cli.sol.call.transcripts.pending = { $count ->
    [one] { $indent }{ $start } - { $end } ({ $display_count } segment en attente à { $starts })
    [many] { $indent }{ $start } - { $end } ({ $display_count } de segments en attente à { $starts })
   *[other] { $indent }{ $start } - { $end } ({ $display_count } segments en attente à { $starts })
}

journal.cli.sol.call.transcripts.range.flags = Erreur : impossible de combiner { $literal_1 }, { $literal_2 } et { $literal_3 }/{ $literal_4 }.

journal.cli.sol.call.transcripts.segments.empty = Aucun segment.

journal.cli.sol.call.transcripts.source.flags = Erreur : impossible de combiner { $literal_1 }/{ $literal_2 } avec les options propres à chaque source.

journal.cli.sol.call.transcripts.speakers.heading = Personnes qui parlent pour { $day }/{ $stream }/{ $segment } :

journal.cli.sol.call.transcripts.start.invalid = Erreur : l’heure de début doit être au format { $literal_1 }.

journal.cli.sol.call.transcripts.tag.owner = { $marker } sans action possible : { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
    [one] Total : { $display_count } jour avec des données
    [many] Total : { $display_count } de jours avec des données
   *[other] Total : { $display_count } jours avec des données
}

journal.cli.sol.call.transcripts.truncated = [tronqué : { $total } octets au total, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = voix inconnue

journal.cli.sol.call.typer.error = Erreur

journal.cli.sol.call.typer.missing.argument = Argument "{ $name }" manquant.

journal.cli.sol.call.typer.missing.option = Option "{ $option }" manquante.

journal.cli.sol.call.typer.try = Essaie "{ $command } { $literal_1 }" pour afficher l’aide.

journal.cli.sol.dispatch.unsupported.command = commande non prise en charge.

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = résultat de l’acceptation pour { $source_slug } -> { $target_slug } : { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = Proposition de fusion acceptée : { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = Proposition de fusion déjà acceptée : { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = La fusion { $merge_id } est définitive.

journal.cli.sol.entities.aka.added.alias.to = Alias "{ $aka_value }" ajouté à "{ $resolved_name }".

journal.cli.sol.entities.aka.alias.already.exists.for = L’alias "{ $aka_value }" existe déjà pour "{ $resolved_name }".

journal.cli.sol.entities.aka.alias.is.the.first.word = L’alias "{ $aka_value }" est le premier mot de "{ $resolved_name }" (ignoré).

journal.cli.sol.entities.ambiguities.error.status.must.be.open = Erreur : { $option_status } doit valoir open ou resolved.

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }provenance : { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = Aucune ambiguïté d’entité trouvée.

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = L’entité "{ $entity }" est déjà associée.

journal.cli.sol.entities.attach.entity.attached = L’entité "{ $entity }" a été associée.

journal.cli.sol.entities.busy = impossible de mettre à jour cette entité pour l’instant, car elle est occupée. réessaie dans un instant.

journal.cli.sol.entities.delete.approval = La suppression met l’entité et ses liens vers les facettes à la corbeille. { $option_erase } l’efface définitivement. Après l’autorisation du propriétaire, relance avec { $option_yes }.

journal.cli.sol.entities.delete.entity.erased = "{ $entity_id }" a été effacée.

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = Erreur : "{ $entity_id }" n’a pas été supprimée : { $reason }.

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = Erreur : "{ $entity_id }" n’a pas été supprimée.

journal.cli.sol.entities.detect.entity.detected.for = Entité "{ $entity_name }" détectée pour le { $day }.

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = résultat du rejet pour { $source_slug } -> { $target_slug } : { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = Proposition de fusion rejetée : { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = Proposition de fusion déjà rejetée : { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = Erreur : entité "{ $query }" introuvable.

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = Erreur : entité "{ $query }" introuvable. Cherches-tu plutôt : { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = Erreur : entité introuvable.

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = Erreur : entité introuvable. Cherches-tu plutôt : { $labels }

journal.cli.sol.entities.edges.unavailable = Les connexions sont indisponibles pour l’instant.

journal.cli.sol.entities.entity.error.error.entity.is.hidden = Erreur : l’entité "{ $name }" est masquée.

journal.cli.sol.entities.entity.error.error.entity.not.found = Erreur : entité "{ $name }" introuvable.

journal.cli.sol.entities.entity.error.error.invalid.entity.type = Erreur : type d’entité "{ $entity_type }" non valide.

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = Aucun historique d’identité pour { $entity }.

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = Aucun historique d’identité pour cette entité.

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = Erreur : l’entité est masquée.

journal.cli.sol.entities.evidence.default.day.unknown.day = jour inconnu

journal.cli.sol.entities.evidence.kind.missing.unknown = inconnu

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
    [one] { $total } ligne d’éléments de preuve pour { $entity_id } <-> { $peer } :
    [many] { $total } de lignes d’éléments de preuve pour { $entity_id } <-> { $peer } :
   *[other] { $total } lignes d’éléments de preuve pour { $entity_id } <-> { $peer } :
}

journal.cli.sol.entities.history.no.recorded.connection.history.between = Aucun historique de connexion consigné entre { $entity_id } et { $peer }.

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
    [one] { $total } ligne d’éléments de preuve pour { $entity_id } <-> { $peer } (0 affichée) :
    [many] { $total } de lignes d’éléments de preuve pour { $entity_id } <-> { $peer } (0 affichée) :
   *[other] { $total } lignes d’éléments de preuve pour { $entity_id } <-> { $peer } (0 affichée) :
}

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
    [one] { $total } ligne d’éléments de preuve pour { $entity_id } <-> { $peer } (lignes { $first } à { $last }) :
    [many] { $total } de lignes d’éléments de preuve pour { $entity_id } <-> { $peer } (lignes { $first } à { $last }) :
   *[other] { $total } lignes d’éléments de preuve pour { $entity_id } <-> { $peer } (lignes { $first } à { $last }) :
}

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
    [one] { $count } entité associée :
    [many] { $count } d’entités associées :
   *[other] { $count } entités associées :
}

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
    [one] { $count } entité détectée pour le { $day } :
    [many] { $count } d’entités détectées pour le { $day } :
   *[other] { $count } entités détectées pour le { $day } :
}

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name }, entité masquée ({ $entity_type }) : { $description }

journal.cli.sol.entities.list.no.entities.found = Aucune entité trouvée.

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }) : { $description }

journal.cli.sol.entities.merge.approval = Une fusion ne peut pas être annulée. Prévisualise-la sans { $option_commit }, puis, une fois l’autorisation du propriétaire obtenue, relance avec { $option_commit } { $option_yes }.

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = Aucune proposition de fusion trouvée.

journal.cli.sol.entities.merge.failure.default.error.operation.failed = Erreur : l’opération a échoué

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }alias ajoutés : { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }adresses e-mail ajoutées : { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }liens vers les facettes : { $moved } déplacés, { $merged } fusionnés

journal.cli.sol.entities.merge.preview.merge.preview = Aperçu de la fusion :

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }observations déplacées : { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }erreurs de mise à jour des segments : { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
    [one] { $corrections_quantity ->
        [one] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } libellé, { $corrections } correction
        [many] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } libellé, { $corrections } de corrections
       *[other] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } libellé, { $corrections } corrections
    }
    [many] { $corrections_quantity ->
        [one] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } de libellés, { $corrections } correction
        [many] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } de libellés, { $corrections } de corrections
       *[other] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } de libellés, { $corrections } corrections
    }
   *[other] { $corrections_quantity ->
        [one] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } libellés, { $corrections } correction
        [many] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } libellés, { $corrections } de corrections
       *[other] { $spacing_2 }mise à jour des libellés de locuteurs : { $labels } libellés, { $corrections } corrections
    }
}

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }Cet aperçu couvre l’ajout d’alias et d’adresses e-mail. La fusion peut aussi modifier les liens vers les facettes, les notes, les libellés des personnes qui parlent et les échantillons de voix.

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }échantillons de voix déplacés : { $added } ajoutés, { $total } au total

journal.cli.sol.entities.move.entity.error.facet.from.does.not = Erreur : la facette "{ $from_facet }" ({ $option_from }) n’existe pas.

journal.cli.sol.entities.move.entity.error.facet.to.does.not = Erreur : la facette "{ $to_facet }" ({ $option_to }) n’existe pas.

journal.cli.sol.entities.move.entity.moved.entity.from.to = L’entité "{ $entity_name }" a été déplacée de "{ $from_facet }" vers "{ $to_facet }".

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
    [one] { $total } connexion consignée pour { $entity_id } :
    [many] { $total } de connexions consignées pour { $entity_id } :
   *[other] { $total } connexions consignées pour { $entity_id } :
}

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
    [one] { $total } connexion consignée pour { $entity_id } (nombre affiché : { $shown }) :
    [many] { $total } de connexions consignées pour { $entity_id } (nombre affiché : { $shown }) :
   *[other] { $total } connexions consignées pour { $entity_id } (nombre affiché : { $shown }) :
}

journal.cli.sol.entities.network.no.recorded.connections.for = Aucune connexion consignée pour { $entity_id }.

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = impossible de lire les moments enregistrés pour "{ $name }" : la ligne { $line_str } du fichier est non valide. aucun changement.

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
    [one] { $total } moment pour "{ $name }" dans "{ $facet }", du plus récent au plus ancien :
    [many] { $total } de moments pour "{ $name }" dans "{ $facet }", du plus récent au plus ancien :
   *[other] { $total } moments pour "{ $name }" dans "{ $facet }", du plus récent au plus ancien :
}

journal.cli.sol.entities.observations.nothing.with.yet = rien avec { $resolved_name } pour l’instant.

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
    [one] { $total } moment pour "{ $name }" dans "{ $facet }", du plus ancien au plus récent :
    [many] { $total } de moments pour "{ $name }" dans "{ $facet }", du plus ancien au plus récent :
   *[other] { $total } moments pour "{ $name }" dans "{ $facet }", du plus ancien au plus récent :
}

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = affichage des { $shown } plus récents parmi les { $total } moments pour "{ $name }". ajoute { $option_all } pour tous les voir.

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = affichage des { $shown } plus anciens parmi les { $total } moments pour "{ $name }". ajoute { $option_all } pour tous les voir.

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
    [one] ajout effectué. { $count } moment pour "{ $name }" dans "{ $facet }".
    [many] ajout effectué. { $count } de moments pour "{ $name }" dans "{ $facet }".
   *[other] ajout effectué. { $count } moments pour "{ $name }" dans "{ $facet }".
}

journal.cli.sol.entities.observe.your.journal.already.holds.that = ton journal contient déjà ce moment pour "{ $resolved_name }". aucun ajout.

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
    [one] { $entities_quantity ->
        [one] Vue d’ensemble du réseau : { $edges } lien sur { $entities } entité :
        [many] Vue d’ensemble du réseau : { $edges } lien sur { $entities } d’entités :
       *[other] Vue d’ensemble du réseau : { $edges } lien sur { $entities } entités :
    }
    [many] { $entities_quantity ->
        [one] Vue d’ensemble du réseau : { $edges } de liens sur { $entities } entité :
        [many] Vue d’ensemble du réseau : { $edges } de liens sur { $entities } d’entités :
       *[other] Vue d’ensemble du réseau : { $edges } de liens sur { $entities } entités :
    }
   *[other] { $entities_quantity ->
        [one] Vue d’ensemble du réseau : { $edges } liens sur { $entities } entité :
        [many] Vue d’ensemble du réseau : { $edges } liens sur { $entities } d’entités :
       *[other] Vue d’ensemble du réseau : { $edges } liens sur { $entities } entités :
    }
}

journal.cli.sol.entities.overview.kinds = Types : { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
    [one] { $entities_quantity ->
        [one] Vue d’ensemble du réseau : { $edges } lien sur { $entities } entité (affichées : { $shown }) :
        [many] Vue d’ensemble du réseau : { $edges } lien sur { $entities } d’entités (affichées : { $shown }) :
       *[other] Vue d’ensemble du réseau : { $edges } lien sur { $entities } entités (affichées : { $shown }) :
    }
    [many] { $entities_quantity ->
        [one] Vue d’ensemble du réseau : { $edges } de liens sur { $entities } entité (affichées : { $shown }) :
        [many] Vue d’ensemble du réseau : { $edges } de liens sur { $entities } d’entités (affichées : { $shown }) :
       *[other] Vue d’ensemble du réseau : { $edges } de liens sur { $entities } entités (affichées : { $shown }) :
    }
   *[other] { $entities_quantity ->
        [one] Vue d’ensemble du réseau : { $edges } liens sur { $entities } entité (affichées : { $shown }) :
        [many] Vue d’ensemble du réseau : { $edges } liens sur { $entities } d’entités (affichées : { $shown }) :
       *[other] Vue d’ensemble du réseau : { $edges } liens sur { $entities } entités (affichées : { $shown }) :
    }
}

journal.cli.sol.entities.overview.no.recorded.connections.in.the = Aucune connexion consignée dans l’index des liens.

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = proposition de fusion consignée : { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = proposition de fusion mise à jour : { $source } -> { $target } (état : { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = Erreur : option obligatoire manquante { $option_member_id }

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = Erreur : option obligatoire manquante { $option_revision }

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = Refus de résoudre ce groupe d’ambiguïtés sans { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
    [one] { $count } ambiguïté résolue vers { $entity_id }.
    [many] { $count } d’ambiguïtés résolues vers { $entity_id }.
   *[other] { $count } ambiguïtés résolues vers { $entity_id }.
}

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = Refus de résoudre cette ambiguïté sans { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = Ambiguïté { $ambiguity_id } résolue vers { $entity_id } le { $resolved_at }.

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = Erreur : jour obligatoire (passe-le en argument ou définis { $literal_sol_day }).

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = Erreur : l’entité "{ $blocked_name }" est masquée.

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = Erreur : entité "{ $entity }" introuvable. Cherches-tu plutôt : { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = Erreur : entité "{ $entity }" introuvable dans la facette "{ $facet }".

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = Erreur : facette obligatoire (passe-la en argument ou définis { $literal_sol_facet }).

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = Erreur : option obligatoire manquante { $option_ambiguity_id }

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = Erreur : option obligatoire manquante { $option_facet }

journal.cli.sol.entities.restore.review.error.missing.required.option.source = Erreur : option obligatoire manquante { $option_source_slug }

journal.cli.sol.entities.restore.review.error.missing.required.option.target = Erreur : option obligatoire manquante { $option_target_slug }

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = Erreur : { $literal_target } doit valoir ambiguity ou merge_candidate

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = Refus de restaurer cet élément à vérifier sans { $option_yes }.

journal.cli.sol.entities.restore.review.restored.review.item = Élément à vérifier { $target } restauré.

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = Refus de restaurer cette version de l’identité sans { $option_yes }.

journal.cli.sol.entities.restore.version.restored.from.new.history.version = { $entity_id } a été restaurée depuis { $version_id } ; nouvelle version dans l’historique : { $version }.

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
    [one] { $ambiguities_quantity ->
        [one] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } propositions de fusion mises de côté.
        }
        [many] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } propositions de fusion mises de côté.
        }
       *[other] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } carte d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } propositions de fusion mises de côté.
        }
    }
    [many] { $ambiguities_quantity ->
        [one] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } propositions de fusion mises de côté.
        }
        [many] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } propositions de fusion mises de côté.
        }
       *[other] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } de cartes d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } propositions de fusion mises de côté.
        }
    }
   *[other] { $ambiguities_quantity ->
        [one] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } ambiguïté mise de côté, { $candidates } propositions de fusion mises de côté.
        }
        [many] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } d’ambiguïtés mises de côté, { $candidates } propositions de fusion mises de côté.
        }
       *[other] { $candidates_quantity ->
            [one] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } proposition de fusion mise de côté.
            [many] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } de propositions de fusion mises de côté.
           *[other] Éléments à vérifier : { $cards } cartes d’ambiguïté, { $ambiguities } ambiguïtés mises de côté, { $candidates } propositions de fusion mises de côté.
        }
    }
}

journal.cli.sol.entities.search.activity.unreadable = Impossible de lire l’activité des entités détectées. Lance `{ $command }`, répare l’élément signalé, puis réessaie.

journal.cli.sol.entities.search.entities = { $quantity ->
    [one] { $count } entité :
    [many] { $count } d’entités :
   *[other] { $count } entités :
}

journal.cli.sol.entities.search.facets = { $spacing_4 }facettes : { $facets }

journal.cli.sol.entities.search.index.busy = La recherche d’entités est indisponible pendant l’indexation. Réessaie quand elle sera terminée.

journal.cli.sol.entities.search.index.stale = L’index de recherche des entités est obsolète. Lance `{ $command }` et réessaie.

journal.cli.sol.entities.search.index.unavailable = L’index de recherche des entités est indisponible. Lance `{ $command }` et réessaie.

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = Vérification des entités terminée.

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = Refus de lancer le balayage de vérification sans { $option_yes }.

journal.cli.sol.entities.update.entity.updated = Entité "{ $resolved_name }" mise à jour.

journal.cli.sol.entities.update.entity.updated.for = Entité "{ $entity }" mise à jour pour le { $day }.

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = Erreur : argument inattendu { $token }.

journal.cli.sol.health.backlog.days = { $days_quantity ->
    [one] { $space_3 }sur { $days } jour
    [many] { $space_3 }sur { $days } de jours
   *[other] { $space_3 }sur { $days } jours
}

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
    [one] { $space_3 }sur { $days } jour (état incomplet)
    [many] { $space_3 }sur { $days } de jours (état incomplet)
   *[other] { $space_3 }sur { $days } jours (état incomplet)
}

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }{ $media } segment en attente de traitement des médias sur { $days } jour
        [many] { $space_2 }{ $media } segment en attente de traitement des médias sur { $days } de jours
       *[other] { $space_2 }{ $media } segment en attente de traitement des médias sur { $days } jours
    }
    [many] { $days_quantity ->
        [one] { $space_2 }{ $media } de segments en attente de traitement des médias sur { $days } jour
        [many] { $space_2 }{ $media } de segments en attente de traitement des médias sur { $days } de jours
       *[other] { $space_2 }{ $media } de segments en attente de traitement des médias sur { $days } jours
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }{ $media } segments en attente de traitement des médias sur { $days } jour
        [many] { $space_2 }{ $media } segments en attente de traitement des médias sur { $days } de jours
       *[other] { $space_2 }{ $media } segments en attente de traitement des médias sur { $days } jours
    }
}

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }au moins { $media } segment en attente de traitement des médias sur { $days } jour (état incomplet)
        [many] { $space_2 }au moins { $media } segment en attente de traitement des médias sur { $days } de jours (état incomplet)
       *[other] { $space_2 }au moins { $media } segment en attente de traitement des médias sur { $days } jours (état incomplet)
    }
    [many] { $days_quantity ->
        [one] { $space_2 }au moins { $media } de segments en attente de traitement des médias sur { $days } jour (état incomplet)
        [many] { $space_2 }au moins { $media } de segments en attente de traitement des médias sur { $days } de jours (état incomplet)
       *[other] { $space_2 }au moins { $media } de segments en attente de traitement des médias sur { $days } jours (état incomplet)
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }au moins { $media } segments en attente de traitement des médias sur { $days } jour (état incomplet)
        [many] { $space_2 }au moins { $media } segments en attente de traitement des médias sur { $days } de jours (état incomplet)
       *[other] { $space_2 }au moins { $media } segments en attente de traitement des médias sur { $days } jours (état incomplet)
    }
}

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }{ $thinking } segment en attente de réflexion sur { $days } jour
        [many] { $space_2 }{ $thinking } segment en attente de réflexion sur { $days } de jours
       *[other] { $space_2 }{ $thinking } segment en attente de réflexion sur { $days } jours
    }
    [many] { $days_quantity ->
        [one] { $space_2 }{ $thinking } de segments en attente de réflexion sur { $days } jour
        [many] { $space_2 }{ $thinking } de segments en attente de réflexion sur { $days } de jours
       *[other] { $space_2 }{ $thinking } de segments en attente de réflexion sur { $days } jours
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }{ $thinking } segments en attente de réflexion sur { $days } jour
        [many] { $space_2 }{ $thinking } segments en attente de réflexion sur { $days } de jours
       *[other] { $space_2 }{ $thinking } segments en attente de réflexion sur { $days } jours
    }
}

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
    [one] { $days_quantity ->
        [one] { $space_2 }au moins { $thinking } segment en attente de réflexion sur { $days } jour (état incomplet)
        [many] { $space_2 }au moins { $thinking } segment en attente de réflexion sur { $days } de jours (état incomplet)
       *[other] { $space_2 }au moins { $thinking } segment en attente de réflexion sur { $days } jours (état incomplet)
    }
    [many] { $days_quantity ->
        [one] { $space_2 }au moins { $thinking } de segments en attente de réflexion sur { $days } jour (état incomplet)
        [many] { $space_2 }au moins { $thinking } de segments en attente de réflexion sur { $days } de jours (état incomplet)
       *[other] { $space_2 }au moins { $thinking } de segments en attente de réflexion sur { $days } jours (état incomplet)
    }
   *[other] { $days_quantity ->
        [one] { $space_2 }au moins { $thinking } segments en attente de réflexion sur { $days } jour (état incomplet)
        [many] { $space_2 }au moins { $thinking } segments en attente de réflexion sur { $days } de jours (état incomplet)
       *[other] { $space_2 }au moins { $thinking } segments en attente de réflexion sur { $days } jours (état incomplet)
    }
}

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
    [one] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } jours
        }
        [many] { $days_quantity ->
            [one] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } jours
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } segment en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } jours
        }
    }
    [many] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } jours
        }
        [many] { $days_quantity ->
            [one] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } jours
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } de segments en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } jours
        }
    }
   *[other] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } segment en attente de traitement des médias sur { $days } jours
        }
        [many] { $days_quantity ->
            [one] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } de segments en attente de traitement des médias sur { $days } jours
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } jour
            [many] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } de jours
           *[other] { $space_2 }{ $thinking } segments en attente de réflexion, { $media } segments en attente de traitement des médias sur { $days } jours
        }
    }
}

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
    [one] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } jours (état incomplet)
        }
        [many] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } jours (état incomplet)
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } segment en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } jours (état incomplet)
        }
    }
    [many] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } jours (état incomplet)
        }
        [many] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } jours (état incomplet)
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } de segments en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } jours (état incomplet)
        }
    }
   *[other] { $media_quantity ->
        [one] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } segment en attente de traitement des médias sur { $days } jours (état incomplet)
        }
        [many] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } de segments en attente de traitement des médias sur { $days } jours (état incomplet)
        }
       *[other] { $days_quantity ->
            [one] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } jour (état incomplet)
            [many] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } de jours (état incomplet)
           *[other] { $space_2 }au moins { $thinking } segments en attente de réflexion, au moins { $media } segments en attente de traitement des médias sur { $days } jours (état incomplet)
        }
    }
}

journal.cli.sol.health.backlog.unavailable = { $space_2 }État de l’analyse des segments indisponible

journal.cli.sol.health.consumer = Signaux des composants qui utilisent les données

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (obsolètes : { $stale }, manquants : { $missing }, orphelins : { $orphaned }, en échec : { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = Réception

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }aucune

journal.cli.sol.health.notes = Notes

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = Plage : { $start } -> { $end }

journal.cli.sol.health.silent = Détail des facettes silencieuses

journal.cli.sol.health.synthesis = Synthèse

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = Apps ({ $invocation }) :

journal.cli.sol.help.authority = Autorité : { $path }

journal.cli.sol.help.command.activities.create = Créer un élément d’activité synthétique à partir d’options { $argv } ou de { $json } sur { $stdin }.

journal.cli.sol.help.command.activities.get = Récupérer une activité par son identifiant.

journal.cli.sol.help.command.activities.list = Lister les activités d’un jour ou d’une plage de jours inclusive.

journal.cli.sol.help.command.activities.mute = Masquer une activité sans la supprimer.

journal.cli.sol.help.command.activities.unmute = Rétablir l’affichage d’une activité masquée.

journal.cli.sol.help.command.activities.update = Modifier une activité avec une option { $argv } ou un correctif { $json } sur { $stdin }.

journal.cli.sol.help.command.awareness.imports = Lire ou modifier l’état du suivi des importations.

journal.cli.sol.help.command.awareness.log = Ajouter une entrée au log quotidien de suivi.

journal.cli.sol.help.command.awareness.log.read = Lire les entrées du log quotidien de suivi.

journal.cli.sol.help.command.awareness.status = Afficher l’état actuel du suivi.

journal.cli.sol.help.command.body.day = Afficher un jour de données du corps importées.

journal.cli.sol.help.command.body.status = Afficher l’état des données du corps importées.

journal.cli.sol.help.command.body.window = Afficher le contexte des données du corps importées sur une plage horaire.

journal.cli.sol.help.command.entities.accept.merge.candidate = Prévisualiser ou accepter une proposition de fusion d’entités consignée.

journal.cli.sol.help.command.entities.aka = Ajouter un alias à une entité associée.

journal.cli.sol.help.command.entities.ambiguities = Lister les ambiguïtés de résolution d’entités à vérifier.

journal.cli.sol.help.command.entities.attach = Associer définitivement une entité à une facette.

journal.cli.sol.help.command.entities.delete = Mettre une entité et ses liens vers les facettes à la corbeille. { $erase_flag } l’efface aussitôt. Avec { $erase_flag }, { $from_backups_flag } la retire aussi de tes sauvegardes et { $not_from_backups_flag } l’y laisse. Sans l’une ni l’autre, le paramètre de la corbeille s’applique.

journal.cli.sol.help.command.entities.detect = Consigner une entité détectée pour un jour dans une facette.

journal.cli.sol.help.command.entities.dismiss.merge.candidate = Rejeter une proposition de fusion d’entités consignée.

journal.cli.sol.help.command.entities.entity.history = Afficher les versions persistantes de l’identité, hors historique des relations.

journal.cli.sol.help.command.entities.history = Afficher les éléments de preuve des connexions entre deux entités.

journal.cli.sol.help.command.entities.list = Lister les entités d’une facette.

journal.cli.sol.help.command.entities.merge = Préparer ou valider une fusion d’entités du journal.

journal.cli.sol.help.command.entities.merge.candidates = Lister les propositions de fusion d’entités consignées.

journal.cli.sol.help.command.entities.move = Déplacer une entité d’une facette à une autre.

journal.cli.sol.help.command.entities.network = Afficher les connexions directes consignées pour une entité.

journal.cli.sol.help.command.entities.observations = Lister les observations sur une entité associée.

journal.cli.sol.help.command.entities.observe = Ajouter une observation à une entité associée.

journal.cli.sol.help.command.entities.overview = Afficher une vue d’ensemble des connexions consignées.

journal.cli.sol.help.command.entities.record.merge.candidate = Consigner une proposition de fusion d’entités (variante source -> cible canonique).

journal.cli.sol.help.command.entities.resolve.ambiguity = Résoudre ou remplacer un choix d’ambiguïté consigné.

journal.cli.sol.help.command.entities.resolve.ambiguity.group = Résoudre un groupe de cartes d’ambiguïté pour une entité candidate.

journal.cli.sol.help.command.entities.restore.review = Restaurer un élément mis de côté ou annuler un choix automatique.

journal.cli.sol.help.command.entities.restore.version = Restaurer une version ordinaire de l’identité.

journal.cli.sol.help.command.entities.review = Lister les cartes d’entités à vérifier par groupe et les éléments mis de côté.

journal.cli.sol.help.command.entities.search = Rechercher des entités par texte, type, facette ou activité.

journal.cli.sol.help.command.entities.sweep.review = Lancer le balayage de la politique de vérification des entités.

journal.cli.sol.help.command.entities.update = Mettre à jour la description d’une entité.

journal.cli.sol.help.command.facets.accept = Accepter une facette candidate à vérifier.

journal.cli.sol.help.command.facets.dismiss = Ignorer une facette candidate à vérifier.

journal.cli.sol.help.command.facets.list.candidates = Lister les facettes candidates consignées.

journal.cli.sol.help.command.health.for.range = Afficher le rapport de fiabilité des données du journal sur une plage de jours inclusive.

journal.cli.sol.help.command.health.full = Afficher le rapport complet de fiabilité des données du journal pour un jour.

journal.cli.sol.help.command.health.pipeline = Simple script d’encapsulation de { $pipeline_module }. Pour vérifier la fiabilité des données du journal, utilise `{ $summary_verb }`, `{ $full_verb }` ou `{ $for_range_verb }`.

journal.cli.sol.help.command.health.summary = Résumer les indicateurs de fiabilité des données du journal pour un jour.

journal.cli.sol.help.command.import.top.level = Importer des médias via le journal

journal.cli.sol.help.command.journal.agents = Lister les résultats d’agents disponibles pour un jour.

journal.cli.sol.help.command.journal.facet.create = Créer une facette.{ $line_break }{ $line_break }{ $consent_flag } consigne l’autorisation du propriétaire dans le log d’audit de la facette.{ $line_break }Un agent passe cette option quand le propriétaire autorise une modification proposée par l’agent.{ $line_break }L’agent ne la passe pas si le propriétaire a demandé la modification. La facette créée est la même.

journal.cli.sol.help.command.journal.facet.delete = Mettre une facette et tout son contenu à la corbeille. Elle reste récupérable jusqu’à son effacement.{ $line_break }{ $line_break }{ $yes_flag } est obligatoire. Sans cette option, la commande refuse d’agir.{ $line_break }Le log d’actions du journal consigne chaque suppression comme autorisée par le propriétaire.{ $line_break }{ $consent_flag } est accepté et ne modifie rien.

journal.cli.sol.help.command.journal.facet.mute = Mettre une facette en pause (la masquer dans les listes par défaut).

journal.cli.sol.help.command.journal.facet.rename = Renommer une facette.{ $line_break }{ $line_break }{ $consent_flag } consigne l’autorisation du propriétaire dans le log d’audit de la facette.{ $line_break }Un agent passe cette option quand le propriétaire autorise une modification proposée par l’agent.{ $line_break }L’agent ne la passe pas si le propriétaire a demandé la modification. Le changement de nom est le même.

journal.cli.sol.help.command.journal.facet.show = Afficher le résumé de la facette.

journal.cli.sol.help.command.journal.facet.unmute = Réactiver une facette (la réafficher dans les listes par défaut).

journal.cli.sol.help.command.journal.facet.update = Mettre à jour les paramètres d’une facette.

journal.cli.sol.help.command.journal.facets = Lister les facettes.

journal.cli.sol.help.command.journal.import = Afficher toutes les métadonnées d’une importation.

journal.cli.sol.help.command.journal.imports = Lister les importations récentes avec leurs métadonnées.

journal.cli.sol.help.command.journal.read = Lire le contenu complet d’un résultat d’agent.

journal.cli.sol.help.command.journal.retention.config = Afficher ou modifier les paramètres de conservation.

journal.cli.sol.help.command.journal.retention.list = Lister les médias d’origine prêts à être supprimés.

journal.cli.sol.help.command.journal.search = Rechercher dans l’index du journal.{ $line_break }{ $line_break }Utilise 2 à 4 mots-clés plutôt qu’une question en langage naturel. Les mots interrogatifs{ $line_break }comme { $example_terms } ajoutent du bruit dans cet index par mots-clés/{ $bm25 }. Syntaxe : { $or_operator }{ $line_break }pour l’un des termes, guillemets pour une expression exacte et { $wildcard } pour un préfixe.{ $line_break }{ $n_flag }/{ $limit_flag } limite le nombre de résultats par jour. Les résultats sont regroupés{ $line_break }par jour, du plus récent au plus ancien, jusqu’à 20 jours par page. { $offset_flag } saute des jours. { $d_flag }/{ $day_flag }{ $line_break }désigne un jour précis et ne se combine pas avec { $day_from_flag } ni { $day_to_flag }. Si rien{ $line_break }ne correspond à tous les termes et aux autres filtres (facette, agent, flux, intervalle{ $line_break }horaire) dans l’ensemble du journal, la réponse porte la mention { $relaxed } et les résultats{ $line_break }sont moins proches. Ce jugement précède le filtre de date. Une plage ou un jour vide{ $line_break }peut donc tout de même contenir les termes. Pour élargir, retire des termes, puis essaie{ $line_break }{ $or_operator }, puis { $wildcard }. { $json_flag } ne change pas le résultat,{ $line_break }toujours au format { $json }.{ $line_break }Lis un résultat tel qu’il a été indexé avec `{ $command }`. Copie les trois champs du même résultat. N’utilise pas son identifiant d’affichage comme chemin de fichier.

journal.cli.sol.help.command.journal.storage.summary = Afficher le résumé du stockage du journal.

journal.cli.sol.help.command.link.authorized.clients = Lister les certificats clients autorisés : empreinte, libellé et dernière activité (liste simple).

journal.cli.sol.help.command.link.confirm = confirmer la marque du journal pour un lien en attente

journal.cli.sol.help.command.link.join = rejoindre un journal { $solstone } avec un code court ou un lien d’association

journal.cli.sol.help.command.link.list = Afficher chaque appareil associé et sa dernière activité.

journal.cli.sol.help.command.link.local.network.close = Fermer ton journal aux appareils de ton réseau.

journal.cli.sol.help.command.link.local.network.open = Ouvrir ton journal aux appareils de ton réseau.

journal.cli.sol.help.command.link.local.network.status = Indiquer si ton journal est ouvert aux appareils de ton réseau.

journal.cli.sol.help.command.link.observer.pause = mettre en pause les appareils liés (pas encore disponible).

journal.cli.sol.help.command.link.pair = Créer un lien d’association, afficher les identifiants nécessaires et attendre si demandé.

journal.cli.sol.help.command.link.private.link.disable = Désactiver le réseau privé.

journal.cli.sol.help.command.link.private.link.setup = Configurer le réseau privé.

journal.cli.sol.help.command.link.private.link.status = Afficher l’état du réseau privé.

journal.cli.sol.help.command.link.serve = rendre un journal associé accessible via le pont de liaison local

journal.cli.sol.help.command.link.set.label = Définir ou effacer le libellé que le propriétaire donne à un appareil associé.

journal.cli.sol.help.command.link.status = Indiquer l’inscription, l’état de { $listen_ws }, le nombre de tunnels actifs et l’adresse du relais.

journal.cli.sol.help.command.link.top.level.status = afficher l’état du lien et la version détectée du journal distant

journal.cli.sol.help.command.link.unpair = Révoquer un appareil associé. Sa prochaine connexion échouera à la négociation { $tls }.

journal.cli.sol.help.command.moved.navigate = Déplacée vers `{ $command }`.

journal.cli.sol.help.command.settings.convey.status = Afficher l’état du réseau { $convey } et de l’URL du tableau de bord.

journal.cli.sol.help.command.settings.identity.set = Mettre à jour l’identité du propriétaire du journal.

journal.cli.sol.help.command.settings.identity.show = Afficher la configuration de l’identité du journal.

journal.cli.sol.help.command.settings.keys.clear = Supprimer une clé d’API des paramètres du journal.

journal.cli.sol.help.command.settings.keys.set = Définir une clé d’API dans les paramètres du journal.

journal.cli.sol.help.command.settings.keys.show = Afficher l’état des clés d’API configurées.

journal.cli.sol.help.command.settings.keys.validate = Vérifier toutes les clés d’API configurées sans enregistrer les résultats par défaut.

journal.cli.sol.help.command.settings.processing.set = Configurer le mode de traitement différé et sa plage d’exécution.

journal.cli.sol.help.command.settings.processing.show = Afficher les paramètres de traitement différé en vigueur.

journal.cli.sol.help.command.settings.show = Afficher un résumé des paramètres du journal.

journal.cli.sol.help.command.settings.transcribe.set.backend = Définir le moteur de transcription.

journal.cli.sol.help.command.settings.transcribe.show = Afficher la configuration du moteur de transcription.

journal.cli.sol.help.command.speakers.attribute.segment = Attribuer les voix (couches 1 à 3) dans un segment.{ $line_break }{ $line_break }Classe chaque phrase en s’appuyant sur la détection de la voix du propriétaire,{ $line_break }des indices de structure et la comparaison des empreintes vocales. Peut écrire{ $line_break }{ $labels_file } et accumuler les empreintes vocales de haute confiance.

journal.cli.sol.help.command.speakers.backfill = Attribuer les voix sur tous les segments avec des plongements vectoriels.{ $line_break }{ $line_break }Traite les plus anciens d’abord pour construire peu à peu les empreintes vocales.{ $line_break }Ignore les segments qui ont déjà { $labels_file }. Tu peux relancer la commande.

journal.cli.sol.help.command.speakers.backfill.last.seen = Renseigner { $last_seen_field } dans les lignes de métadonnées d’empreintes vocales existantes.

journal.cli.sol.help.command.speakers.backfill.resume = Reprendre le traitement rétroactif de l’attribution des voix après une interruption ou un échec.

journal.cli.sol.help.command.speakers.backfill.status = Afficher l’état d’un traitement rétroactif de l’attribution des voix.

journal.cli.sol.help.command.speakers.bootstrap = Initialiser les empreintes vocales à partir des segments avec une seule voix.{ $line_break }{ $line_break }Parcourt tout le journal pour trouver les segments où { $speakers_file } désigne{ $line_break }une seule personne. Dans ces segments, tous les plongements vectoriels hors{ $line_break }voix du propriétaire appartiennent à cette personne. Les enregistre comme{ $line_break }empreintes vocales en s’appuyant sur le centroïde du propriétaire pour soustraire la voix du propriétaire.

journal.cli.sol.help.command.speakers.build.from.tags = Construire le centroïde de la voix du propriétaire à partir des annotations manuelles validées qui identifient cette voix.

journal.cli.sol.help.command.speakers.confirm.owner = Confirmer la voix proposée pour le propriétaire dans le navigateur.{ $line_break }{ $line_break }La commande native { $confirm_verb } n’enregistre pas de centroïde. Vérifie et confirme les propositions dans le navigateur à { $speakers_page }.

journal.cli.sol.help.command.speakers.correct = Corriger immédiatement une attribution de voix.

journal.cli.sol.help.command.speakers.day.segments = Lister les segments dont les voix sont à vérifier pour un jour.

journal.cli.sol.help.command.speakers.detect = Lancer la détection de la voix du propriétaire.

journal.cli.sol.help.command.speakers.discover = Repérer les voix inconnues qui reviennent dans plusieurs segments.

journal.cli.sol.help.command.speakers.dismiss.cluster = Retirer un groupe de voix détecté des listes où il apparaît.

journal.cli.sol.help.command.speakers.dismissals = Lister les rejets de groupes de voix après consolidation.

journal.cli.sol.help.command.speakers.identify = Identifier un groupe de voix inconnue détecté.

journal.cli.sol.help.command.speakers.identify.operation = Afficher une opération d’identification de voix dont les détails sensibles sont masqués.

journal.cli.sol.help.command.speakers.identify.operations = Lister les opérations d’identification de voix dont les détails sensibles sont masqués.

journal.cli.sol.help.command.speakers.identify.undo = Annuler une opération d’identification de voix déjà validée.

journal.cli.sol.help.command.speakers.keep.separate.list = Lister les consignes de séparation des voix après consolidation.

journal.cli.sol.help.command.speakers.link.import = Ajouter le nom d’un participant importé comme alias d’une entité existante.

journal.cli.sol.help.command.speakers.merge.names = Fusionner dans l’entité canonique une variante du nom d’une personne qui parle.

journal.cli.sol.help.command.speakers.owner.ready = vérifier si la détection de la voix du propriétaire est prête à être affichée.

journal.cli.sol.help.command.speakers.presence = Indiquer qui était présent autour du groupe de voix inconnue.

journal.cli.sol.help.command.speakers.propagate.correction = Prévisualiser ou appliquer une propagation ciblée de la correction.{ $line_break }{ $line_break }Pour l’inverser, utilise la même commande en permutant les deux identifiants de voix.

journal.cli.sol.help.command.speakers.rebuild.owner = Reconstruire le centroïde de la voix du propriétaire à partir des annotations manuelles actuelles qui identifient cette voix.

journal.cli.sol.help.command.speakers.reject.owner = Rejeter la version affichée de la voix proposée pour le propriétaire.

journal.cli.sol.help.command.speakers.repair = Réparer la contamination des voix par des entités hors du type { $person_type }, sans s’en servir pour l’apprentissage.{ $line_break }{ $line_break }Examine les identités et les empreintes vocales, écarte les empreintes provenant d’entités hors du type { $person_type },{ $line_break }puis met à jour les libellés de segments en réattribuant les voix selon l’état actuel.

journal.cli.sol.help.command.speakers.repair.resume = Reprendre la réparation des voix après une interruption ou un échec.

journal.cli.sol.help.command.speakers.repair.status = Afficher l’état d’une réparation des voix.

journal.cli.sol.help.command.speakers.resolve.names = Résoudre les variantes de nom à partir de la similarité des empreintes vocales.{ $line_break }{ $line_break }Compare les centroïdes des empreintes vocales de toutes les entités. Si la{ $line_break }similarité cosinus dépasse 0.90, la paire est marquée comme étant la même personne.{ $line_break }Les variantes sans ambiguïté (le nom court est le premier mot du nom complet) sont{ $line_break }fusionnées automatiquement en ajoutant le nom court comme alias de l’entité canonique.

journal.cli.sol.help.command.speakers.seed.from.imports = Initialiser des empreintes vocales à partir de segments importés dont les voix sont attribuées.{ $line_break }{ $line_break }Parcourt les flux importés pour trouver des segments contenant { $transcript_file }{ $line_break }(avec libellés des voix) et des plongements vectoriels audio. Relie chaque plongement à{ $line_break }une voix par alignement temporel, associe les voix aux entités existantes et enregistre{ $line_break }les plongements comme empreintes vocales en écartant la voix du propriétaire.

journal.cli.sol.help.command.speakers.sentences = Lister les identifiants de phrases pour une source de vérification des voix.

journal.cli.sol.help.command.speakers.status = Afficher l’état du système d’attribution des voix au format { $json }.

journal.cli.sol.help.command.speakers.suggest = Suggérer des occasions de sélection des voix.

journal.cli.sol.help.command.speakers.tag.owner = Marquer une phrase comme dite par le propriétaire.

journal.cli.sol.help.command.speakers.wipe = Mettre tous les fichiers vocaux du journal à la corbeille.{ $line_break }{ $line_break }Sans { $commit_flag }, affiche le rapport de ce qui serait déplacé. Avec{ $line_break }{ $commit_flag }, met à la corbeille les NPZ de plongements vectoriels des segments, les libellés et corrections de voix,{ $line_break }les empreintes vocales de chaque entité, les centroïdes du propriétaire, l’instantané de sa voix proposée{ $line_break }et l’ensemble des voix candidates. Ils restent récupérables jusqu’à leur effacement.{ $line_break }{ $erase_flag } les efface aussitôt.{ $line_break }{ $line_break }Avec { $erase_flag }, { $from_backups_flag } les retire aussi de tes sauvegardes et{ $line_break }{ $not_from_backups_flag } les y laisse. Sans aucune des deux, le paramètre{ $line_break }de la corbeille s’applique.

journal.cli.sol.help.command.status.top.level = Afficher l’état du réseau du journal.

journal.cli.sol.help.command.thinking.clear.local.endpoint = Effacer le point de terminaison de ton propre fournisseur local.

journal.cli.sol.help.command.thinking.confidential.disable = Désactiver le traitement confidentiel.

journal.cli.sol.help.command.thinking.confidential.enable = Activer le traitement confidentiel.

journal.cli.sol.help.command.thinking.confidential.recheck = Vérifier à nouveau le traitement confidentiel.

journal.cli.sol.help.command.thinking.confidential.status = Afficher l’état du traitement confidentiel.

journal.cli.sol.help.command.thinking.keys.clear = Supprimer une clé d’IA des paramètres du journal.

journal.cli.sol.help.command.thinking.keys.set = Définir une clé d’IA dans les paramètres du journal.

journal.cli.sol.help.command.thinking.keys.show = Afficher l’état des clés d’IA configurées.

journal.cli.sol.help.command.thinking.keys.validate = Vérifier les clés d’IA configurées.

journal.cli.sol.help.command.thinking.local.availability = Afficher la disponibilité des modèles locaux.

journal.cli.sol.help.command.thinking.local.bootstrap = Démarrer la configuration du modèle local.

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = Annuler la configuration du modèle local.

journal.cli.sol.help.command.thinking.local.bootstrap.status = Afficher l’état de la configuration locale.

journal.cli.sol.help.command.thinking.local.models = Lister les modèles locaux.

journal.cli.sol.help.command.thinking.local.readiness = Indiquer si le fournisseur local est prêt.

journal.cli.sol.help.command.thinking.local.status = Afficher l’état du fournisseur local.

journal.cli.sol.help.command.thinking.providers.set.active = Définir le fournisseur et le modèle pour toute la réflexion.

journal.cli.sol.help.command.thinking.providers.show = Afficher la configuration du fournisseur.

journal.cli.sol.help.command.thinking.set.local.endpoint = Définir le point de terminaison de ton propre fournisseur local.

journal.cli.sol.help.command.transcripts.read = Lire les transcriptions d’un jour, d’un segment ou d’une plage horaire.

journal.cli.sol.help.command.transcripts.scan = Lister les plages couvertes par les transcriptions d’un jour.

journal.cli.sol.help.command.transcripts.segments = Lister les segments d’un jour.

journal.cli.sol.help.command.transcripts.speakers = Lister les corrections de voix d’un segment transcrit.

journal.cli.sol.help.command.transcripts.stats = Afficher les mesures de couverture des transcriptions par jour pour un mois.

journal.cli.sol.help.command.usage = Utilisation : { $syntax }

journal.cli.sol.help.computer = Cet ordinateur

journal.cli.sol.help.desc.about = afficher la version et les informations de build du journal

journal.cli.sol.help.desc.call = appeler une { $api_term } d’app du journal (pour les scripts et l’administration)

journal.cli.sol.help.desc.import = importer des fichiers ou des archives dans ton journal

journal.cli.sol.help.desc.journal = démarrer, arrêter, ouvrir ou examiner le journal sur cet ordinateur

journal.cli.sol.help.desc.link = associer cet ordinateur comme appareil à un journal sur un autre ordinateur

journal.cli.sol.help.desc.mcp = connecter des agents de programmation ({ $claude_code }, { $codex }, { $gemini_cli }) à ton journal

journal.cli.sol.help.desc.skills = gérer les fichiers skill locaux des agents de programmation

journal.cli.sol.help.desc.status = afficher l’état du réseau et de l’association du journal

journal.cli.sol.help.desc.update = vérifier et installer les mises à jour de { $solstone_name }

journal.cli.sol.help.journal = Ton journal

journal.cli.sol.help.operation = Opération : { $operation }

journal.cli.sol.help.parameter = { $shape ->
   *[count] { $syntax } [compteur]
    [multiple] { $syntax } [répétable]
    [multiple_count] { $syntax } [répétable, compteur]
    [required] { $syntax } [obligatoire]
    [required_count] { $syntax } [obligatoire, compteur]
    [required_multiple] { $syntax } [obligatoire, répétable]
    [required_multiple_count] { $syntax } [obligatoire, répétable, compteur]
}

journal.cli.sol.help.parameter.default = { $shape ->
   *[plain] { $syntax } [par défaut : { $default_value }]
    [count] { $syntax } [par défaut : { $default_value }, compteur]
    [multiple] { $syntax } [par défaut : { $default_value }, répétable]
    [multiple_count] { $syntax } [par défaut : { $default_value }, répétable, compteur]
    [required] { $syntax } [obligatoire, par défaut : { $default_value }]
    [required_count] { $syntax } [obligatoire, par défaut : { $default_value }, compteur]
    [required_multiple] { $syntax } [obligatoire, par défaut : { $default_value }, répétable]
    [required_multiple_count] { $syntax } [obligatoire, par défaut : { $default_value }, répétable, compteur]
}

journal.cli.sol.help.parameter.default.flag = { $shape ->
   *[plain] { $syntax } [par défaut : { $default_value }, valeur de l’option : { $flag_value }]
    [count] { $syntax } [par défaut : { $default_value }, valeur de l’option : { $flag_value }, compteur]
    [multiple] { $syntax } [par défaut : { $default_value }, valeur de l’option : { $flag_value }, répétable]
    [multiple_count] { $syntax } [par défaut : { $default_value }, valeur de l’option : { $flag_value }, répétable, compteur]
    [required] { $syntax } [obligatoire, par défaut : { $default_value }, valeur de l’option : { $flag_value }]
    [required_count] { $syntax } [obligatoire, par défaut : { $default_value }, valeur de l’option : { $flag_value }, compteur]
    [required_multiple] { $syntax } [obligatoire, par défaut : { $default_value }, valeur de l’option : { $flag_value }, répétable]
    [required_multiple_count] { $syntax } [obligatoire, par défaut : { $default_value }, valeur de l’option : { $flag_value }, répétable, compteur]
}

journal.cli.sol.help.parameter.flag = { $shape ->
   *[plain] { $syntax } [valeur de l’option : { $flag_value }]
    [count] { $syntax } [valeur de l’option : { $flag_value }, compteur]
    [multiple] { $syntax } [valeur de l’option : { $flag_value }, répétable]
    [multiple_count] { $syntax } [valeur de l’option : { $flag_value }, répétable, compteur]
    [required] { $syntax } [obligatoire, valeur de l’option : { $flag_value }]
    [required_count] { $syntax } [obligatoire, valeur de l’option : { $flag_value }, compteur]
    [required_multiple] { $syntax } [obligatoire, valeur de l’option : { $flag_value }, répétable]
    [required_multiple_count] { $syntax } [obligatoire, valeur de l’option : { $flag_value }, répétable, compteur]
}

journal.cli.sol.help.section.arguments = Arguments :

journal.cli.sol.help.section.commands = Commandes :

journal.cli.sol.help.section.options = Options :

journal.cli.sol.help.title = { $solstone_name } - ton journal, depuis la ligne de commande

journal.cli.sol.help.tools = Outils

journal.cli.sol.import.already.started = déjà démarré{ $line_break }

journal.cli.sol.import.argument.media = argument obligatoire : media

journal.cli.sol.import.argument.unexpected = argument(s) inattendu(s) : { $arguments }

journal.cli.sol.import.argument.unknown = arguments inconnus : { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
    [one] { $solstone_import } : déjà importé le { $date } ({ $entries } entrée), importation ignorée
    [many] { $solstone_import } : déjà importé le { $date } ({ $entries } d’entrées), importation ignorée
   *[other] { $solstone_import } : déjà importé le { $date } ({ $entries } entrées), importation ignorée
}

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import } : déjà importé le { $date } ({ $entries } entrées), importation ignorée{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import } : déjà importé à une date inconnue ({ $entries } entrées), importation ignorée{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
    [one] { $solstone_import } : déjà importé à une date inconnue ({ $entries } entrée), importation ignorée
    [many] { $solstone_import } : déjà importé à une date inconnue ({ $entries } d’entrées), importation ignorée
   *[other] { $solstone_import } : déjà importé à une date inconnue ({ $entries } entrées), importation ignorée
}

journal.cli.sol.import.duplicate.imported = { $solstone_import } : déjà importé le { $date }, importation ignorée{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import } : déjà importé à une date inconnue, importation ignorée{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import } : importation en double, ignorée{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import } : déjà préparé sous l’identifiant { $import_id }, importation ignorée{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import } : déjà préparé sous un identifiant inconnu, importation ignorée{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }Importer des médias via le journal{ $line_break }

journal.cli.sol.import.host.option = `{ $option }` fonctionne uniquement avec `{ $solstone_journal_importer }` sur l’appareil qui héberge ton journal.

journal.cli.sol.import.journal.unreachable = { $solstone_import } : impossible de joindre le journal. Démarre-le avec "{ $solstone_journal_up }" et réessaie.{ $line_break }

journal.cli.sol.import.notice.failed = impossible d’afficher l’avis sur le jour d’importation : { $error }

journal.cli.sol.import.queued = traitement ajouté à la file d’attente{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import } : impossible de lire la réponse du journal{ $line_break }

journal.cli.sol.import.size.failed = impossible d’afficher la taille de l’importation : { $error }

journal.cli.sol.import.size.skipped = { $skipped } ignorés{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
    [one] { $days_quantity ->
        [one] { $recordings } enregistrement sur { $days } jour
        [many] { $recordings } enregistrement sur { $days } de jours
       *[other] { $recordings } enregistrement sur { $days } jours
    }
    [many] { $days_quantity ->
        [one] { $recordings } d’enregistrements sur { $days } jour
        [many] { $recordings } d’enregistrements sur { $days } de jours
       *[other] { $recordings } d’enregistrements sur { $days } jours
    }
   *[other] { $days_quantity ->
        [one] { $recordings } enregistrements sur { $days } jour
        [many] { $recordings } enregistrements sur { $days } de jours
       *[other] { $recordings } enregistrements sur { $days } jours
    }
}

journal.cli.sol.import.stage.failed = { $solstone_import } : impossible de préparer l’importation : { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import } : { $staged_path } a été préparé, mais le traitement n’a pas été mis en file d’attente : { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import } : { $staged_path } a été préparé, mais le traitement n’a pas été mis en file d’attente : impossible de lire la réponse du journal{ $line_break }

journal.cli.sol.import.staged.path = préparation terminée pour { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = horodatage { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import } : { $staged_path } a été préparé, mais le traitement n’a pas été mis en file d’attente : impossible de joindre le journal{ $line_break }

journal.cli.sol.import.task.queued = tâche de traitement { $task_id } ajoutée à la file d’attente{ $line_break }

journal.cli.sol.import.task.started = déjà démarré comme tâche { $task_id }{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }Importer des médias via le journal{ $line_break }{ $solstone_import } : erreur : { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = Erreur : l’option { $yes } est obligatoire pour supprimer une facette.

journal.cli.sol.launcher.cycle.mac = { $solstone_name } : boucle de liens symboliques détectée dans le lanceur natif. Réinstalle l’app journal.

journal.cli.sol.launcher.cycle.unix = { $solstone_name } : boucle de liens symboliques détectée dans le lanceur natif. Réinstalle { $solstone_name } et { $sibling }.

journal.cli.sol.launcher.dangling.mac = { $solstone_name } : le lien symbolique du lanceur natif ne mène à aucun fichier : { $path }. Réinstalle l’app journal.

journal.cli.sol.launcher.dangling.unix = { $solstone_name } : le lien symbolique du lanceur natif ne mène à aucun fichier : { $path }. Réinstalle { $solstone_name } et { $sibling }.

journal.cli.sol.launcher.executable.mac = { $solstone_name } : le fichier natif voisin { $sibling } n’est pas exécutable : { $path }. Réinstalle l’app journal.

journal.cli.sol.launcher.executable.unix = { $solstone_name } : le fichier natif voisin { $sibling } n’est pas exécutable : { $path }. Réinstalle { $solstone_name } et { $sibling }.

journal.cli.sol.launcher.missing.mac = { $solstone_name } : fichier natif voisin { $sibling } manquant : { $path }. Réinstalle l’app journal.

journal.cli.sol.launcher.missing.unix = { $solstone_name } : fichier natif voisin { $sibling } manquant : { $path }. Réinstalle { $solstone_name } et { $sibling }.

journal.cli.sol.link.argument.expected = l’option { $option } attend un argument

journal.cli.sol.link.argument.unrecognized = arguments inconnus : { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } ne contient aucun certificat

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } contient un certificat incomplet

journal.cli.sol.link.bundle.endpoint.ip = adresse IP manquante pour le point de terminaison { $lan }

journal.cli.sol.link.bundle.endpoint.port = port non valide pour le point de terminaison { $lan }

journal.cli.sol.link.bundle.endpoints.list = le champ { $local_endpoints } de { $peer_json } doit être une liste

journal.cli.sol.link.bundle.endpoints.objects = les entrées de { $local_endpoints } dans { $peer_json } doivent être des objets

journal.cli.sol.link.bundle.exists = Le chemin des identifiants existe déjà : { $path }. Si tu refais l’association, supprime-le et relance.

journal.cli.sol.link.bundle.exists.spent = Le chemin des identifiants existe déjà : { $path }. Le code d’association a été utilisé. Génère-en un nouveau et relance après avoir supprimé le chemin.

journal.cli.sol.link.bundle.files.incomplete = il manque des fichiers dans le jeu d’identifiants

journal.cli.sol.link.bundle.files.missing = fichier manquant dans le jeu d’identifiants { $pl } : { $paths }

journal.cli.sol.link.bundle.home.missing = impossible de trouver le répertoire personnel des identifiants d’association de cet appareil.

journal.cli.sol.link.bundle.invalid = jeu d’identifiants d’association non valide pour le libellé "{ $label }" à { $path } : { $error }. Lance `{ $solstone_link_join }` pour associer cet appareil.

journal.cli.sol.link.bundle.multiple = plusieurs jeux d’identifiants d’association trouvés : { $labels }. passe { $label } pour en choisir un.

journal.cli.sol.link.bundle.none = aucun jeu d’identifiants d’association trouvé sous { $path }. lance `{ $solstone_link_join }` pour associer cet appareil.

journal.cli.sol.link.bundle.path.missing = jeu d’identifiants { $pl } introuvable : { $path }

journal.cli.sol.link.bundle.peer.invalid = { $peer_json } non valide dans { $path } : { $error }

journal.cli.sol.link.confirm.done = la marque de ton journal est déjà confirmée. rien à faire.{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm } : erreur : { $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }Confirmer la marque du journal pour un lien en attente.{ $line_break }{ $line_break }options :{ $line_break }{ $h_help }{ $space_5 }afficher cette aide et quitter{ $line_break }{ $label_label }{ $space_2 }libellé du jeu d’identifiants (seul lien associé par défaut){ $line_break }{ $mark_mark }{ $space_4 }les deux mots de la marque affichée dans la vue réseau de ton journal.{ $line_break }{ $space_17 }nécessaires sans terminal pour te poser la question.{ $line_break }

journal.cli.sol.link.confirm.success = association réussie.{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm } : erreur : { $error }{ $line_break }

journal.cli.sol.link.held = en attente de ta confirmation de la marque de ton journal. rien de ce qui est en attente n’ira dans ton journal d’ici là.{ $line_break }quand tu veux, lance : { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.invalid = Le code d’association n’a pas un format reconnu. Utilise un lien d’association comme { $https_go_solstone_app_p }..., fourni par "{ $solstone_call_link_pair }".

journal.cli.sol.link.join.code.malformed = Lien d’association mal formé. Utilise la valeur { $https_go_solstone_app_p }... complète affichée lors de l’association.

journal.cli.sol.link.join.code.nonlocal = Le lien d’association pointe vers une adresse hors du réseau local auquel cet appareil va se connecter.

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }options :{ $line_break }{ $h_help }{ $space_5 }afficher cette aide et quitter{ $line_break }{ $home_home }{ $space_4 }{ $url } de base du récepteur{ $line_break }{ $code_code }{ $space_4 }{ $url } du lien d’association{ $line_break }{ $as_as_role }{ $space_3 }étiquette facultative pour l’association{ $line_break }{ $label_label }{ $space_2 }libellé des identifiants locaux (nom d’hôte de cet ordinateur par défaut){ $line_break }{ $mark_mark }{ $space_4 }les deux mots de la marque affichée dans la vue réseau de ton journal.{ $line_break }{ $space_17 }nécessaires sans terminal pour te poser la question.{ $line_break }

journal.cli.sol.link.join.invalid.role = rôle non valide. valeurs acceptées : { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join } : erreur : { $err }{ $line_break }

journal.cli.sol.link.join.paired = association réussie.{ $line_break }identifiants : { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = Le mécanisme d’association est indisponible.{ $line_break }

journal.cli.sol.link.join.required.code = arguments obligatoires : { $code }

journal.cli.sol.link.join.response.large = Le champ { $local_endpoints } de la réponse d’association est trop volumineux.{ $line_break }

journal.cli.sol.link.join.target.host = Il manque l’hôte dans la cible du lien d’association.

journal.cli.sol.link.join.target.port = Il manque un port explicite dans la cible du lien d’association.

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join } : erreur : { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } ne peut contenir que des lettres, des chiffres, "-", "_" et "."

journal.cli.sol.link.label.empty = { $label } ne doit pas être vide

journal.cli.sol.link.label.length = { $label } ne doit pas dépasser 80 caractères

journal.cli.sol.link.label.separator = { $label } ne doit contenir aucun séparateur de chemin

journal.cli.sol.link.label.start = { $label } ne doit pas commencer par "."

journal.cli.sol.link.label.traversal = { $label } ne doit pas contenir ".."

journal.cli.sol.link.mark.ask.identified = est-ce que ça correspond à ton journal ? tape { $yes } ou { $no } :

journal.cli.sol.link.mark.ask.unavailable = tape { $continue } pour associer quand même, ou { $cancel } pour arrêter :

journal.cli.sol.link.mark.confirm.cancel = association annulée. récupère un nouveau lien d’association dans ton journal et relance { $solstone_link_join } quand tu veux.{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = non associé.{ $line_break }tu as indiqué que cette marque ne correspond pas à celle affichée par ton journal. cet ordinateur n’a donc pas été associé. tu as peut-être collé le mauvais lien, ou quelque chose ne va pas. récupère un nouveau lien d’association dans ton journal et relance { $solstone_link_join }, ou écris à { $support_solstone_app } et on t’aidera.{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } ne peut pas te demander la marque de ton journal ici. lance la commande dans un terminal ou indique les deux mots de la marque avec { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = cet ordinateur n’a pas pu déterminer la marque du journal et ne peut donc pas comparer les mots que tu as donnés. il attend que tu confirmes la marque de ton journal. rien de ce qui est en attente n’ira dans ton journal d’ici là. lance { $solstone_link_confirm } dans un terminal pour décider toi-même.{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = non associé.{ $line_break }les mots que tu as indiqués ne correspondent pas à la marque du journal. cet ordinateur n’a donc pas été associé. vérifie les mots, récupère un nouveau lien d’association dans ton journal et relance { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.mark.join.cancel = association annulée. rien de ce que cet ordinateur a conservé n’a été transmis à ce journal via ce lien. récupère un nouveau lien d’association dans ton journal et relance { $solstone_link_join } quand tu veux.{ $line_break }

journal.cli.sol.link.mark.join.mismatch = non associé.{ $line_break }tu as indiqué que cette marque ne correspond pas à celle affichée par ton journal. cet ordinateur n’a donc pas été associé, et rien de ce qu’il a conservé n’a été transmis à ce journal via ce lien. tu as peut-être collé le mauvais lien, ou quelque chose ne va pas. récupère un nouveau lien d’association dans ton journal et relance { $solstone_link_join }, ou écris à { $support_solstone_app } et on t’aidera.{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = vérification impossible.{ $line_break }cet ordinateur n’a pas pu déterminer la marque du journal et ne peut donc pas comparer les mots que tu as donnés. cet ordinateur n’a pas été associé, et rien de ce qu’il a conservé n’a été transmis à ce journal via ce lien. récupère un nouveau lien d’association dans ton journal et lance { $solstone_link_join } dans un terminal pour décider toi-même.{ $line_break }

journal.cli.sol.link.mark.join.wrong = non associé.{ $line_break }les mots que tu as indiqués ne correspondent pas à la marque du journal. cet ordinateur n’a donc pas été associé, et rien de ce qu’il a conservé n’a été transmis à ce journal via ce lien. vérifie les mots, récupère un nouveau lien d’association dans ton journal et relance { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.mark.prompt.identified = encore une étape : vérifie la marque de ton journal.{ $line_break }{ $line_break }{ $space_2 }marque de ton journal : { $spoken }{ $line_break }{ $line_break }ton journal affiche cette même marque dans sa vue réseau. elle doit correspondre exactement.{ $line_break }est-ce que ça correspond à ton journal ? tape { $yes } ou { $no } :{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = encore une étape : vérifie la marque de ton journal.{ $line_break }{ $line_break }{ $space_2 }marque de ton journal : indisponible pour l’instant{ $line_break }{ $line_break }vérification impossible.{ $line_break }cet ordinateur n’a pas pu déterminer la marque de ton journal. il n’y a donc rien à comparer. tape { $continue } seulement si tu as la certitude que le lien provient de ton journal.{ $line_break }tape { $continue } pour associer quand même, ou { $cancel } pour arrêter :{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } ne peut pas te demander la marque de ton journal ici. lance la commande dans un terminal ou indique les deux mots de la marque avec { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.usage = indique les deux mots de la marque de ton journal, comme { $mark_bramble_quokka }.{ $line_break }

journal.cli.sol.link.pair.closed = Échec de l’association : la période d’association est fermée ou a expiré. Génère un nouveau code d’association et réessaie.

journal.cli.sol.link.pair.enrollment = Le relais a refusé l’inscription de l’appareil ({ $endpoint } { $http } { $status }).

journal.cli.sol.link.pair.failed = Échec de l’association ({ $code }). Génère un nouveau code d’association et réessaie.

journal.cli.sol.link.pair.listener = Impossible de joindre le service qui attend les demandes d’association.

journal.cli.sol.link.pair.rejected = Échec de l’association ({ $http } { $status }) : la période d’association est fermée ou le code a déjà été utilisé.

journal.cli.sol.link.relay.abnormal = La connexion au relais s’est interrompue de façon inattendue. Réessaie ou utilise { $direct } sur { $lan_vpn }.

journal.cli.sol.link.relay.closed = La période d’association via le relais est fermée. Relance { $solstone_link_join } avec un nouveau code.

journal.cli.sol.link.relay.offline = d’après le relais, ton journal est hors ligne. démarre le journal ou utilise { $direct } sur le réseau local ou le VPN.

journal.cli.sol.link.relay.overflow = Le relais est momentanément surchargé. Réessaie ou utilise { $direct } sur { $lan_vpn }.

journal.cli.sol.link.relay.stalled = La connexion au relais ne répond plus. Réessaie ou utilise { $direct } sur { $lan_vpn }.

journal.cli.sol.link.relay.unauthorized = le relais a refusé le jeton de cet appareil. relance { $solstone_link_join } pour cet appareil.

journal.cli.sol.link.relay.unknown = le relais ne reconnaît pas ce journal. relance { $solstone_link_join }.

journal.cli.sol.link.relay.unpaid = le relais a refusé la connexion. si tu peux joindre ton journal directement, passe à { $direct }.

journal.cli.sol.link.relay.upgrade = Le relais a refusé le passage à WebSocket. Vérifie { $relay_url } et réessaie.

journal.cli.sol.link.response.attestation = Il manque { $home_attestation } dans la réponse d’association

journal.cli.sol.link.response.cert = Il manque { $client_cert } dans la réponse d’association

journal.cli.sol.link.response.chain = Il manque { $ca_chain } dans la réponse d’association

journal.cli.sol.link.response.endpoints = Le champ { $local_endpoints } de la réponse d’association doit être un tableau.

journal.cli.sol.link.response.instance = Il manque { $instance_id } dans la réponse d’association

journal.cli.sol.link.response.key = Il manque la clé client générée dans la réponse d’association

journal.cli.sol.link.serve.bind.failed = impossible de lier { $value_127_0_0_1 }{ $port } : échec de la liaison

journal.cli.sol.link.serve.bind.in.use = impossible de lier { $value_127_0_0_1 }{ $port } : adresse déjà utilisée. Une autre instance de `{ $solstone_link_serve }` ou Convey utilise peut-être déjà ce port.

journal.cli.sol.link.serve.bridge.failed = Impossible de configurer le pont de liaison natif avant sa mise en service. Réinstalle { $solstone_core } et réessaie.

journal.cli.sol.link.serve.credentials.invalid = Les identifiants d’association ne sont pas valides. Lance { $solstone_link_join } avant { $solstone_link_serve }.

journal.cli.sol.link.serve.forward.direct = acheminement de { $value_127_0_0_1 }{ $port } -> { $mark } par connexion directe{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = acheminement de { $value_127_0_0_1 }{ $port } -> ton journal par connexion directe{ $line_break }

journal.cli.sol.link.serve.forward.either = acheminement de { $value_127_0_0_1 }{ $port } -> { $mark } en direct ou par relais{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = acheminement de { $value_127_0_0_1 }{ $port } -> ton journal en direct ou par relais{ $line_break }

journal.cli.sol.link.serve.forward.relay = acheminement de { $value_127_0_0_1 }{ $port } -> { $mark } par relais uniquement{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = acheminement de { $value_127_0_0_1 }{ $port } -> ton journal par relais uniquement{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = il manque l’identifiant du journal dans ce jeu d’identifiants, donc impossible de nommer ce jeu. relance { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.serve.policy.conflict = l’argument { $direct } est incompatible avec { $relay_only }

journal.cli.sol.link.serve.port.invalid = l’argument { $port } exige un entier valide. valeur reçue : "{ $value }"

journal.cli.sol.link.serve.port.range = { $port } doit être compris entre 1 et 65535

journal.cli.sol.link.serve.runtime.unavailable = L’environnement d’exécution natif de la liaison est indisponible. Réinstalle { $solstone_core } et réessaie.

journal.cli.sol.link.serve.unavailable = Le mécanisme de link serve est indisponible.{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve } : erreur : { $error }{ $line_break }

journal.cli.sol.link.serve.warning = avertissement : pour le développement, sur des systèmes de confiance uniquement.{ $line_break }ce pont donne aux programmes locaux tous les droits du propriétaire associé sur l’{ $api } du journal.{ $line_break }utilise-le uniquement si tu fais confiance à tous les logiciels en cours d’exécution sur ce système.

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }ce résultat est moins certain qu’avec une connexion directe.

journal.cli.sol.link.sighting.claim.unshown = ce qui a répondu :{ $space_2 }impossible d’afficher l’identité déclarée (déclarée, non vérifiée)

journal.cli.sol.link.sighting.claimed = ce qui a répondu :{ $space_2 }{ $spoken } (identité déclarée, non vérifiée)

journal.cli.sol.link.sighting.direct = journal inconnu détecté à l’adresse { $addr } :

journal.cli.sol.link.sighting.journal = ton journal :{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = ce qui a répondu :{ $space_2 }aucune identité présentée

journal.cli.sol.link.sighting.relay = journal inconnu détecté via le relais :

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }si tu as récemment réinitialisé ton journal, associe de nouveau cet appareil.

journal.cli.sol.link.status.error = { $solstone_link_status } : erreur : { $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }Afficher l’état du lien et la version détectée du journal distant.{ $line_break }{ $line_break }options :{ $line_break }{ $h_help }{ $space_5 }afficher cette aide et quitter{ $line_break }{ $label_label }{ $space_2 }libellé du jeu d’identifiants (seul lien associé par défaut){ $line_break }

journal.cli.sol.link.status.label = Libellé : { $label }{ $line_break }

journal.cli.sol.link.status.live = État : { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = Avertissement : les changements de connexion n’ont peut-être pas été enregistrés. Garde tes identifiants. L’état précédent peut encore être sur le disque.{ $line_break }

journal.cli.sol.link.status.stopped = État : arrêté{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status } : erreur : { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = Version du journal : { $version }{ $line_break }

journal.cli.sol.link.status.version.last = Version du journal : { $version } (dernière connue){ $line_break }

journal.cli.sol.link.status.version.unknown = Version du journal : inconnue{ $line_break }

journal.cli.sol.link.transport.credential = les identifiants d’association ne sont pas valides. relance { $solstone_link_join } pour cet appareil.

journal.cli.sol.link.transport.enroll.rejected = L’inscription auprès du relais a été refusée ({ $http } { $status }). Relance { $solstone_link_join } si l’attestation des identifiants est périmée.

journal.cli.sol.link.transport.enrollment = Échec des identifiants d’association ou de l’inscription auprès du relais. Relance { $solstone_link_join } si une nouvelle tentative ne suffit pas.

journal.cli.sol.link.transport.framing = Le découpage du flux { $spl } en trames a échoué pendant la liaison. Réessaie, puis refais l’association si l’erreur persiste.

journal.cli.sol.link.transport.http = Impossible d’analyser la réponse du journal reçue via le lien. Mets à jour les deux appareils ou réessaie.

journal.cli.sol.link.transport.io = Échec des entrées-sorties de la liaison. Vérifie que le journal est joignable sur { $lan_vpn } ou par relais, puis réessaie.

journal.cli.sol.link.transport.json = Impossible d’analyser le { $json } du relais ou du pont. Vérifie l’{ $url } du relais et réessaie.

journal.cli.sol.link.transport.no.endpoint = Aucun point de terminaison du journal n’est disponible. Relance { $solstone_link_join } ou passe { $relay_url }, sauf si tu veux utiliser { $direct }.

journal.cli.sol.link.transport.not.paired = Les identifiants d’association sont manquants. Lance { $solstone_link_join } avant { $solstone_link_serve }.

journal.cli.sol.link.transport.offset = Impossible de déterminer le décalage horaire local. Vérifie l’horloge système et réessaie.

journal.cli.sol.link.transport.pair.data = les données d’association enregistrées ne sont pas valides. relance { $solstone_link_join } pour cet appareil.

journal.cli.sol.link.transport.refresh.rejected = le renouvellement du jeton du relais a été refusé ({ $http } { $status }). relance { $solstone_link_join } pour cet appareil.

journal.cli.sol.link.transport.rejected = Le journal associé a refusé la demande de liaison ({ $http } { $status }).

journal.cli.sol.link.transport.tls = Échec de la négociation de la liaison sécurisée. Relance { $solstone_link_join } si le certificat du journal ou l’association a changé.

journal.cli.sol.link.unpaired.instructions = Cet appareil ne peut pas se connecter à ton journal avec l’association enregistrée. Pour l’associer de nouveau, arrête "{ $solstone_link_serve }", supprime le dossier { $path }, lance "{ $solstone_link_join_code_new_pa }", puis redémarre "{ $solstone_link_serve }".{ $line_break }

journal.cli.sol.moved = "{ $command }" est devenu "{ $journal_command } { $command }". lance cette commande.{ $line_break }(les commandes qui font fonctionner le journal sur cet ordinateur sont sous "{ $journal_command }". voir "{ $journal_help }".)

journal.cli.sol.moved.navigate = La commande a été déplacée. Lance `{ $solstone_journal_navigate }`.{ $line_break }

journal.cli.sol.profile.cadence = Fréquence :

journal.cli.sol.profile.description = description : { $value }

journal.cli.sol.profile.detached = facettes dissociées : { $detached_label }

journal.cli.sol.profile.entity.id = identifiant d’entité : { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }interactions récentes (30 jours) : { $value }

journal.cli.sol.profile.full.interval = { $space_2 }intervalle moyen en jours : { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }dernière apparition : { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }jours depuis le dernier contact : { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = interactions récentes (30 jours) : { $value }

journal.cli.sol.profile.interval = intervalle moyen en jours : { $value }

journal.cli.sol.profile.last.seen = dernière apparition : { $value }

journal.cli.sol.profile.name = nom : { $value }

journal.cli.sol.profile.not.found = profil introuvable : { $name }

journal.cli.sol.profile.quiet = jours depuis le dernier contact : { $value }

journal.cli.sol.profile.type = type : { $value }

journal.cli.sol.resident.platform = les signaux d’arrêt sont indisponibles sur cette plateforme

journal.cli.sol.resident.signal = impossible de configurer les signaux du processus natif résident { $solstone_name } : { $error }

journal.cli.sol.resident.startup = échec du vidage au démarrage du résident natif { $solstone_name } : { $error }

journal.cli.sol.root.inspect = impossible de résoudre la racine du projet natif { $solstone_name } : impossible d’inspecter l’exécutable actuel : { $error }

journal.cli.sol.root.package = impossible de résoudre la racine du projet natif { $solstone_name } : copie du dépôt source ou paquet { $solstone_name } installé introuvable depuis { $path }

journal.cli.sol.skills.agent.invalid = { $skill_command } : erreur : { $agent_flag } { $agent } n’est pas pris en charge

journal.cli.sol.skills.agent.required = { $skill_command } : erreur : { $agent_flag } exige une valeur

journal.cli.sol.skills.argument.invalid = { $skill_command } : erreur : argument inconnu { $argument }

journal.cli.sol.skills.bundle.linked = le skill fourni contient des liens ou des entrées spéciales

journal.cli.sol.skills.cleanup.failed = actualisation des skills utilisateur : { $path } installé. impossible de nettoyer l’ancien skill à { $backup } : { $error }

journal.cli.sol.skills.config.decode = erreur de décodage de la configuration du journal : { $kind }

journal.cli.sol.skills.config.not.directory = { $path } n’est pas un répertoire

journal.cli.sol.skills.copy.special = les fichiers spéciaux sont interdits dans tes arborescences de skills

journal.cli.sol.skills.copy.symlink = les liens symboliques sont interdits dans tes arborescences de skills

journal.cli.sol.skills.cwd.failed = { $solstone } : le répertoire courant est indisponible pour la commande native de skills : { $error }. Lance cette commande depuis un répertoire accessible.

journal.cli.sol.skills.exe.current = impossible de déterminer l’exécutable actuel : { $error }

journal.cli.sol.skills.exe.parent = l’exécutable actuel n’a pas de répertoire parent

journal.cli.sol.skills.file.utf = { $skill_file } n’est pas en { $encoding } valide : { $error }

journal.cli.sol.skills.home.absolute = le répertoire personnel doit être un chemin absolu

journal.cli.sol.skills.home.missing = { $solstone } : répertoire personnel indisponible pour la commande native de skills. Fais pointer { $home } vers ton répertoire personnel.

journal.cli.sol.skills.identity.census = impossible de lire l’inventaire : { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = le répertoire personnel doit être un chemin absolu

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = identité d’installation non prise en charge sur Android

journal.cli.sol.skills.identity.io.clone.namespace.directory = duplication du répertoire de l’espace de noms : { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = duplication du registre de l’espace de noms : { $error }

journal.cli.sol.skills.identity.io.open.home.directory = ouverture du répertoire personnel : { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = ouverture du répertoire de l’espace de noms : { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = ouverture du registre de l’espace de noms : { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = lecture du registre de l’espace de noms : { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = lecture des attributs du répertoire de stockage : { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = lecture des attributs du fichier de stockage : { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = l’entrée de l’espace de noms n’est pas en hexadécimal minuscule

journal.cli.sol.skills.identity.namespace.registry.entries.limit = le registre de l’espace de noms dépasse 1024 entrées

journal.cli.sol.skills.identity.namespace.registry.size.limit = le registre de l’espace de noms dépasse 16 MiB

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = le chemin sort de sa racine absolue

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = le chemin doit être absolu et ne contenir aucun octet NUL

journal.cli.sol.skills.identity.root = impossible de dériver le jeton de la racine depuis { $path } : { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = le répertoire de stockage n’a pas le mode { $mode }

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = cette installation ne peut pas être utilisée depuis ce profil d’ordinateur.

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = le fichier de stockage n’a pas le mode { $mode }

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = cette installation ne peut pas être utilisée depuis ce profil d’ordinateur.

journal.cli.sol.skills.install.done = { $agent } { $skill } installé -> { $path }

journal.cli.sol.skills.journal.absolute = le journal sélectionné doit être désigné par un chemin absolu

journal.cli.sol.skills.journal.resolved = le chemin résolu du journal n’est pas absolu

journal.cli.sol.skills.operation.error = erreur : { $operation } { $path } : { $detail }

journal.cli.sol.skills.owner.base = impossible d’utiliser { $path } comme répertoire personnel : { $detail }

journal.cli.sol.skills.path.absolute = le chemin doit être absolu

journal.cli.sol.skills.path.ancestor.absent = aucun répertoire de niveau supérieur existant trouvé pour { $path }

journal.cli.sol.skills.path.canonical = impossible de résoudre le chemin canonique du répertoire de niveau supérieur { $path } : { $error }

journal.cli.sol.skills.path.inspect = impossible d’inspecter le répertoire de niveau supérieur { $path } : { $error }

journal.cli.sol.skills.path.overlap = le chemin { $path } chevauche le journal protégé

journal.cli.sol.skills.path.resolved.overlap = le chemin résolu du répertoire de niveau supérieur { $path } chevauche le journal protégé

journal.cli.sol.skills.payload.failed = { $solstone } : la racine des fichiers de skills natifs est indisponible : { $detail }. Réinstalle { $solstone } et { $core }.

journal.cli.sol.skills.payload.project = erreur : skill du projet attendu à { $path }

journal.cli.sol.skills.payload.umbrella = erreur : skill principal fourni attendu à { $skill_file } ({ $path })

journal.cli.sol.skills.project.agent = erreur : { $agent_flag } { $agent } n’est pas pris en charge avec { $project_flag }. utilise { $all_option } ou { $claude_option }

journal.cli.sol.skills.project.agent.v2 = erreur : { $agent_flag } { $agent } n’est pas pris en charge avec { $project_flag } ; utilise { $all_option }, { $claude_option } ou { $agents_option }

journal.cli.sol.skills.project.missing = skill du projet attendu à { $path }

journal.cli.sol.skills.publish.rollback = impossible d’installer le skill : { $error } ; la restauration a échoué : { $restore } ; chemin de la sauvegarde : { $path }

journal.cli.sol.skills.registry.unknown = registre d’installation inconnu

journal.cli.sol.skills.remove.directory = refus de supprimer ce qui n’est pas un répertoire

journal.cli.sol.skills.remove.done = { $agent } { $skill } supprimé -> { $path }

journal.cli.sol.skills.remove.retired = { $agent } { $skill } supprimé (skill produit retiré) -> { $path }

journal.cli.sol.skills.remove.stale = { $agent } { $skill } supprimé (obsolète) -> { $path }

journal.cli.sol.skills.remove.symlink = refus de supprimer ce qui n’est pas un lien symbolique

journal.cli.sol.skills.replace.done = { $agent } { $skill } remplacé -> { $path }

journal.cli.sol.skills.skip.absent = { $agent } { $skill } ignoré (rien à supprimer)

journal.cli.sol.skills.skip.all = aucun répertoire de configuration d’agent de programmation IA trouvé. enregistrement des skills ignoré

journal.cli.sol.skills.skip.config = { $agent } ignoré (pas de répertoire de configuration à { $path })

journal.cli.sol.skills.status.absent = { $agent } { $skill } non installé

journal.cli.sol.skills.status.header = agent      skill                état

journal.cli.sol.skills.status.installed = { $agent } { $skill } installé

journal.cli.sol.skills.subcommand.invalid = { $skill_command } : erreur : sous-commande inconnue { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command } : erreur : sous-commande manquante

journal.cli.sol.skills.symlink.unsupported = création de liens symboliques non prise en charge

journal.cli.sol.skills.target.ineligible = la cible ne peut pas recevoir l’installation

journal.cli.sol.skills.target.parent = la cible n’a pas de répertoire parent

journal.cli.sol.skills.target.preserved = le chemin cible chevauche le journal protégé ou est conservé

journal.cli.sol.skills.tree.directory = l’arborescence du skill exige un répertoire ordinaire

journal.cli.sol.skills.tree.linked = les entrées liées sont interdites dans les arborescences de skills de l’utilisateur

journal.cli.sol.skills.tree.reference = la référence au skill fourni exige un répertoire avec un fichier ordinaire { $skill_file }

journal.cli.sol.skills.tree.special = les entrées spéciales sont interdites dans les arborescences de skills de l’utilisateur

journal.cli.sol.skills.usage = Utilisation : { $syntax }

journal.cli.sol.skills.warning.existing = avertissement { $agent } { $skill } -> { $path } (contenu existant conservé à la cible)

journal.cli.sol.skills.warning.retired = avertissement { $agent } { $skill } -> { $path } (diffère du skill retiré { $retired_skill } ; contenu existant conservé à { $path })

journal.cli.sol.skills.warning.stale = avertissement { $agent } { $skill } -> { $path } (contenu existant conservé à la cible obsolète)

journal.cli.sol.skills.warnings = Avertissements :

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }Empreintes vocales accumulées :

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }Par méthode :

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
    [one] { $spacing_2 }{ $entity_id } : { $embeddings } plongement vectoriel
    [many] { $spacing_2 }{ $entity_id } : { $embeddings } de plongements vectoriels
   *[other] { $spacing_2 }{ $entity_id } : { $embeddings } plongements vectoriels
}

journal.cli.sol.speakers.attribute.segment.resolved = Résolues :{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = Phrases : { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = Sans correspondance : { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }Écrit dans : { $path }

journal.cli.sol.speakers.backfill.completed.count = Terminés :{ $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = Temps écoulé :{ $spacing_19 }{ $elapsed } s

journal.cli.sol.speakers.backfill.error.count = Erreurs :{ $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }... et { $count } de plus

journal.cli.sol.speakers.backfill.failure.detail = Détail de l’échec :{ $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = Étape en échec :{ $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = Entités vues :{ $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }En attente par entité :

journal.cli.sol.speakers.backfill.last.seen.rows.pending = Lignes en attente :{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = Lignes écrites :{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = Fichiers de libellés de voix lus : { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = Lignes d’empreintes vocales examinées :{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = À noter : les options du traitement rétroactif { $id } ne peuvent plus être modifiées.{ $line_break }Pour reprendre avec des options compatibles, essaie :{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = ID de l’opération :{ $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = En attente :{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = Protégés (ignorés) :{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = Sélectionnés pour le traitement rétroactif :{ $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = Démarrage du traitement rétroactif de l’attribution des voix...

journal.cli.sol.speakers.backfill.status = État :{ $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = Total prévu :{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = Total des segments examinés :{ $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = Initialisation des empreintes vocales à partir de segments avec une seule voix...

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = Plongements vectoriels enregistrés : { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = Plongements vectoriels ignorés (doublons) : { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = Plongements vectoriels ignorés (propriétaire) : { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = Entités créées : { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = Segments examinés : { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = Segments avec une seule voix : { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = Voix avec le plus de plongements vectoriels :

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = Voix distinctes : { $count }

journal.cli.sol.speakers.build.from.tags.guidance = Indications : { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = Annotations manuelles : { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = Étape suivante : { $step }

journal.cli.sol.speakers.build.from.tags.observed = Observé : { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = Le centroïde de la voix du propriétaire est déjà confirmé.

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = Centroïde de la voix du propriétaire confirmé à partir des annotations manuelles (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = Les annotations manuelles de la voix du propriétaire ne sont pas prêtes.

journal.cli.sol.speakers.build.from.tags.reason = Motif : { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = Seuil : { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = erreur : les voix candidates du propriétaire doivent être confirmées dans le navigateur.{ $line_break }Vérifie et confirme à { $review_entry }

journal.cli.sol.speakers.correct.line.corrected = Correction de { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id } : { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
    [one] Affichage de { $shown } sur { $total } segment (limite : { $limit })
    [many] Affichage de { $shown } sur { $total } de segments (limite : { $limit })
   *[other] Affichage de { $shown } sur { $total } segments (limite : { $limit })
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
    [one] { $segments_quantity ->
        [one] { $spacing_2 }Groupe de voix { $cluster } : { $samples } échantillon sur { $segments } segment
        [many] { $spacing_2 }Groupe de voix { $cluster } : { $samples } échantillon sur { $segments } de segments
       *[other] { $spacing_2 }Groupe de voix { $cluster } : { $samples } échantillon sur { $segments } segments
    }
    [many] { $segments_quantity ->
        [one] { $spacing_2 }Groupe de voix { $cluster } : { $samples } d’échantillons sur { $segments } segment
        [many] { $spacing_2 }Groupe de voix { $cluster } : { $samples } d’échantillons sur { $segments } de segments
       *[other] { $spacing_2 }Groupe de voix { $cluster } : { $samples } d’échantillons sur { $segments } segments
    }
   *[other] { $segments_quantity ->
        [one] { $spacing_2 }Groupe de voix { $cluster } : { $samples } échantillons sur { $segments } segment
        [many] { $spacing_2 }Groupe de voix { $cluster } : { $samples } échantillons sur { $segments } de segments
       *[other] { $spacing_2 }Groupe de voix { $cluster } : { $samples } échantillons sur { $segments } segments
    }
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
    [one] { $clusters } groupe de voix inconnue trouvé :{ $line_break }
    [many] { $clusters } de groupes de voix inconnue trouvés :{ $line_break }
   *[other] { $clusters } groupes de voix inconnue trouvés :{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = Aucune voix inconnue récurrente trouvée.

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = réessayer

journal.cli.sol.speakers.discovery.warnings.warning = Avertissement : { $reason_code } : { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = Avertissement : { $reason_code } : { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }Erreurs ({ $count }) :

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = Rattrapage en cours : status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }Rattrapage inachevé (état : { $status_kind }).{ $line_break }Pour vérifier l’état :{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }Pour reprendre :{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = Réparation en cours, segments déjà réparés : { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = Réparation en cours : { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = Examine les opérations avec : { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = Examine cette opération avec : { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = Réessaie avec le même { $option_request_id } { $request_id }.

journal.cli.sol.speakers.identify.name.required.usage = Usage: { $command } { $syntax }{ $line_break }Essaie "{ $help_command }" pour afficher l’aide.{ $line_break }{ $box_left } Erreur { $box_top }{ $line_break }{ $box_edge } Valeur non valide : nom ou { $entity_option } requis { $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = Erreur : valeur non valide pour { $option_stream_layout }

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
    [one] { $segments_quantity ->
        [one] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } propos, { $segments } segment, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } propos, { $segments } segment, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } propos, { $segments } segment, { $conversations } conversations
        }
        [many] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } propos, { $segments } de segments, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } propos, { $segments } de segments, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } propos, { $segments } de segments, { $conversations } conversations
        }
       *[other] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } propos, { $segments } segments, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } propos, { $segments } segments, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } propos, { $segments } segments, { $conversations } conversations
        }
    }
    [many] { $segments_quantity ->
        [one] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } de propos, { $segments } segment, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } de propos, { $segments } segment, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } de propos, { $segments } segment, { $conversations } conversations
        }
        [many] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } de propos, { $segments } de segments, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } de propos, { $segments } de segments, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } de propos, { $segments } de segments, { $conversations } conversations
        }
       *[other] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } de propos, { $segments } segments, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } de propos, { $segments } segments, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } de propos, { $segments } segments, { $conversations } conversations
        }
    }
   *[other] { $segments_quantity ->
        [one] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } propos, { $segments } segment, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } propos, { $segments } segment, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } propos, { $segments } segment, { $conversations } conversations
        }
        [many] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } propos, { $segments } de segments, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } propos, { $segments } de segments, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } propos, { $segments } de segments, { $conversations } conversations
        }
       *[other] { $conversations_quantity ->
            [one] Groupe de voix { $cluster } : { $statements } propos, { $segments } segments, { $conversations } conversation
            [many] Groupe de voix { $cluster } : { $statements } propos, { $segments } segments, { $conversations } de conversations
           *[other] Groupe de voix { $cluster } : { $statements } propos, { $segments } segments, { $conversations } conversations
        }
    }
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = Groupe de voix { $cluster_id } introuvable.{ $line_break }Lance "{ $command }" pour obtenir des identifiants de groupes valides.{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }Présence commune :

journal.cli.sol.speakers.presence.evidence.complete = Éléments de preuve : complets

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
    [one] Éléments de preuve : { $gaps } intervalle manquant
    [many] Éléments de preuve : { $gaps } d’intervalles manquants
   *[other] Éléments de preuve : { $gaps } intervalles manquants
}

journal.cli.sol.speakers.presence.mentions = { $line_break }Mentions :

journal.cli.sol.speakers.presence.no.candidate.entities.found = Aucune entité candidate trouvée.

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
    [one] { $segment_count_quantity ->
        [one] Correction appliquée : { $statement_count } propos dans { $segment_count } segment
        [many] Correction appliquée : { $statement_count } propos dans { $segment_count } de segments
       *[other] Correction appliquée : { $statement_count } propos dans { $segment_count } segments
    }
    [many] { $segment_count_quantity ->
        [one] Correction appliquée : { $statement_count } de propos dans { $segment_count } segment
        [many] Correction appliquée : { $statement_count } de propos dans { $segment_count } de segments
       *[other] Correction appliquée : { $statement_count } de propos dans { $segment_count } segments
    }
   *[other] { $segment_count_quantity ->
        [one] Correction appliquée : { $statement_count } propos dans { $segment_count } segment
        [many] Correction appliquée : { $statement_count } propos dans { $segment_count } de segments
       *[other] Correction appliquée : { $statement_count } propos dans { $segment_count } segments
    }
}

journal.cli.sol.speakers.propagate.errors = { $line_break }Erreurs :

journal.cli.sol.speakers.propagate.nothing.else.would.change = Rien d’autre ne changerait.

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = Pour inverser, lance : { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
    [one] { $segment_count_quantity ->
        [one] Changerait : { $statement_count } propos dans { $segment_count } segment
        [many] Changerait : { $statement_count } propos dans { $segment_count } de segments
       *[other] Changerait : { $statement_count } propos dans { $segment_count } segments
    }
    [many] { $segment_count_quantity ->
        [one] Changerait : { $statement_count } de propos dans { $segment_count } segment
        [many] Changerait : { $statement_count } de propos dans { $segment_count } de segments
       *[other] Changerait : { $statement_count } de propos dans { $segment_count } segments
    }
   *[other] { $segment_count_quantity ->
        [one] Changerait : { $statement_count } propos dans { $segment_count } segment
        [many] Changerait : { $statement_count } propos dans { $segment_count } de segments
       *[other] Changerait : { $statement_count } propos dans { $segment_count } segments
    }
}

journal.cli.sol.speakers.rebuild.owner.guidance = Indications : { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = Étape suivante : { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = Forçage appliqué : true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = La reconstruction du centroïde de la voix du propriétaire n’a rien écrit.

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = Centroïde de la voix du propriétaire reconstruit (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = Le centroïde de la voix du propriétaire est inchangé. Les éléments de preuve concordent déjà.

journal.cli.sol.speakers.reject.owner.error.version.is.required = Erreur : option { $option_version } obligatoire.

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }Pour vérifier l’état :{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = Terminé :{ $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }Entités dont les empreintes vocales sont à retirer : { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }Lacunes détectées ({ $gaps }) :

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = Mode :{ $spacing_6 }simulation

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
    [one] { $spacing_2 }- { $id } ({ $rows } ligne)
    [many] { $spacing_2 }- { $id } ({ $rows } de lignes)
   *[other] { $spacing_2 }- { $id } ({ $rows } lignes)
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }Segments à réparer : { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }La réparation est peut-être encore en cours dans le journal. N’en lance pas d’autre.{ $line_break }Pour vérifier l’état :{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = une fois que c’est réglé, relance la réparation.

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = Démarrage de la réparation de la contamination des voix...

journal.cli.sol.speakers.repair.status.clean = Sans contamination :{ $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = Dernier échec : { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
    [one] laissé tel quel : { $count } segment où tes réponses sur qui a parlé appartiennent à une transcription antérieure
    [many] laissés tels quels : { $count } de segments où tes réponses sur qui a parlé appartiennent à une transcription antérieure
   *[other] laissés tels quels : { $count } segments où tes réponses sur qui a parlé appartiennent à une transcription antérieure
    }

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
    [one] laissé tel quel : { $count } segment avec un fichier, ou un choix antérieur de la personne qu’un nom désigne, inutilisable
    [many] laissés tels quels : { $count } de segments avec un fichier, ou un choix antérieur de la personne qu’un nom désigne, inutilisable
   *[other] laissés tels quels : { $count } segments avec un fichier, ou un choix antérieur de la personne qu’un nom désigne, inutilisable
    }

journal.cli.sol.speakers.repair.status.left.rerun = relancer la réparation n’y changera rien. les logs de ton journal citent chacun d’eux et disent pourquoi.

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
    [one] laissé tel quel : { $count } fichier d’empreinte vocale que la réparation ne peut pas modifier
    [many] laissés tels quels : { $count } de fichiers d’empreintes vocales que la réparation ne peut pas modifier
   *[other] laissés tels quels : { $count } fichiers d’empreintes vocales que la réparation ne peut pas modifier
    }

journal.cli.sol.speakers.repair.status.segments.repaired = Segments réparés : { $count }

journal.cli.sol.speakers.repair.status.status = État :{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }Pour reprendre :{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = RAPPORT SEUL : passe { $option_commit } pour enregistrer les modifications.{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }Ambiguïtés ({ $count }) :

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }Fusions automatiques ({ $count }) :

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = Entités avec des empreintes vocales : { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = Paires très similaires : { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }ignorés, car tu as choisi de les garder à part ({ $count }) :

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = La fusion de variantes de nom est définitive. Vérifie le rapport sans { $option_commit }, puis, une fois l’autorisation du propriétaire obtenue, relance avec { $option_commit } { $option_yes }.

journal.cli.sol.speakers.resolve.names.pairs.compared = Paires comparées : { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = Résolution des variantes de nom des personnes qui parlent...

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = Initialisation des empreintes vocales à partir de segments importés...

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = Segments avec des voix : { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = Voix par nombre de plongements vectoriels :

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }Voix sans correspondance ({ $count }) :

journal.cli.sol.speakers.sentences.sentences.for = Phrases pour { $day }/{ $stream }/{ $segment }/{ $source } :

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = Phrase déjà marquée comme dite par le propriétaire : { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = Phrase marquée comme dite par le propriétaire : { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = ta voix est enregistrée. ton journal réattribue les répliques des conversations passées sur tous les mois.

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = ta voix est enregistrée. les conversations passées seront mises à jour d’ici un jour.

journal.cli.sol.speakers.tag.owner.voice.unsaved = ta voix n’est pas encore enregistrée. exécute { $command } pour savoir pourquoi.

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = impossible d’effacer maintenant. l’élément attend dans la corbeille

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } exige { $option_commit }

journal.cli.sol.speakers.wipe.erased.erased = effacé

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
    [one] { $label } : { $files } fichier ({ $bytes } B)
    [many] { $label } : { $files } de fichiers ({ $bytes } B)
   *[other] { $label } : { $files } fichiers ({ $bytes } B)
}

journal.cli.sol.speakers.wipe.in.the.trash = dans la corbeille

journal.cli.sol.speakers.wipe.in.the.trash.erases = dans la corbeille ; effacement le { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
    [one] total{ $spacing_14 } : { $files } fichier ({ $bytes } B)
    [many] total{ $spacing_14 } : { $files } de fichiers ({ $bytes } B)
   *[other] total{ $spacing_14 } : { $files } fichiers ({ $bytes } B)
}

journal.cli.sol.unsupported = Commande native { $solstone_name } non prise en charge.

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } et { $unattended_flag } ne peuvent être combinés qu’avec { $json_flag }

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } exige { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } accepte { $automatic_values }, pas '{ $value }'

journal.cli.sol.update.argument.lane.missing = { $lane_flag } exige une valeur

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } doit être en { $encoding } valide

journal.cli.sol.update.argument.lane.value = voie de publication non valide '{ $lane }' ; choisis { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = choisis une seule option parmi { $check_flag }, { $hold_flag } et { $unhold_flag }

journal.cli.sol.update.argument.unknown = option non reconnue : { $flag }

journal.cli.sol.update.argument.utf8 = les arguments doivent être en { $encoding } valide

journal.cli.sol.update.argument.version.conflict = { $version_flag } ne peut pas être combiné avec { $check_flag }, { $hold_flag } ni { $unhold_flag }

journal.cli.sol.update.argument.version.format = format de version non valide '{ $version }' ; doit être { $version_format } ou { $revision_format }

journal.cli.sol.update.argument.version.missing = { $version_flag } exige une valeur

journal.cli.sol.update.argument.version.numeric = format de version non valide '{ $version }' ; les composants doivent être numériques

journal.cli.sol.update.argument.version.revision = révision de plateforme non valide dans '{ $version }' ; la révision doit être composée de chiffres

journal.cli.sol.update.argument.version.utf8 = { $version_flag } doit être en { $encoding } valide

journal.cli.sol.update.argument.yes.conflict = { $yes_flag } ne peut pas être combiné avec { $check_flag }, { $hold_flag } ni { $unhold_flag }

journal.cli.sol.update.automatic.choice = impossible d’enregistrer ton choix.

journal.cli.sol.update.automatic.home = impossible de trouver ton répertoire de données.

journal.cli.sol.update.automatic.ineligible = cette installation ne peut pas se mettre à jour. les mises à jour automatiques fonctionnent avec une installation depuis { $install_url }.

journal.cli.sol.update.automatic.ineligible.generic = cette installation ne peut pas se mettre à jour.

journal.cli.sol.update.automatic.linux = { $automatic_command } fonctionne sur linux.

journal.cli.sol.update.automatic.mixed = si tu as installé seulement une partie de { $brand } sous forme de paquet système, les mises à jour automatiques ne sont pas disponibles. lance { $update_command } pour mettre à jour.

journal.cli.sol.update.automatic.off = les mises à jour automatiques sont désactivées. lance { $update_command } pour mettre à jour.

journal.cli.sol.update.automatic.on = les mises à jour automatiques sont activées. ton journal ne redémarre jamais tout seul. la nouvelle version démarre au prochain redémarrage.

journal.cli.sol.update.automatic.package.add = installé à partir d’un paquet. pour recevoir les mises à jour par ton système, ajoute le dépôt { $brand } : { $package_url }

journal.cli.sol.update.automatic.prefix = le nom du répertoire d’installation ne peut pas figurer dans un fichier de service.

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] mise à jour automatique : à jour
    [installed] mise à jour automatique : nouvelle version installée
    [off] mise à jour automatique : les mises à jour automatiques sont désactivées
    [paused] mise à jour automatique : arrêt après deux essais infructueux
    [held] mise à jour automatique : les mises à jour sont suspendues
    [hold-unknown] mise à jour automatique : impossible de lire l’état de suspension des mises à jour
    [offline] mise à jour automatique : impossible de joindre le service de mise à jour
    [metered] mise à jour automatique : en attente d’une connexion non limitée
    [waiting-for-signed-installer] mise à jour automatique : en attente de la prochaine version
    [busy] mise à jour automatique : une autre mise à jour était en cours
    [not-eligible] mise à jour automatique : cette installation ne peut pas se mettre à jour
   *[failed] mise à jour automatique : échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.session = impossible de configurer le contrôle quotidien des mises à jour. ta session utilisateur systemd ne tourne peut-être pas.

journal.cli.sol.update.automatic.status = { $choice ->
    [on] mises à jour automatiques : activées
    [off] mises à jour automatiques : désactivées
    [unasked] mises à jour automatiques : jamais activées
   *[paused] mises à jour automatiques : arrêtées après deux essais infructueux
}

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] mises à jour automatiques : activées · dernière vérification le { $date }
    [off] mises à jour automatiques : désactivées · dernière vérification le { $date }
    [unasked] mises à jour automatiques : jamais activées · dernière vérification le { $date }
   *[paused] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date }
}

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] mises à jour automatiques : désactivées · à jour
    [installed] mises à jour automatiques : désactivées · nouvelle version installée
    [off] mises à jour automatiques : désactivées · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : désactivées · arrêt après deux essais infructueux
    [held] mises à jour automatiques : désactivées · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : désactivées · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : désactivées · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : désactivées · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : désactivées · en attente de la prochaine version
    [busy] mises à jour automatiques : désactivées · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : désactivées · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : désactivées · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] mises à jour automatiques : désactivées · dernière vérification le { $date } · à jour
    [installed] mises à jour automatiques : désactivées · dernière vérification le { $date } · nouvelle version installée
    [off] mises à jour automatiques : désactivées · dernière vérification le { $date } · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : désactivées · dernière vérification le { $date } · arrêt après deux essais infructueux
    [held] mises à jour automatiques : désactivées · dernière vérification le { $date } · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : désactivées · dernière vérification le { $date } · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : désactivées · dernière vérification le { $date } · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : désactivées · dernière vérification le { $date } · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : désactivées · dernière vérification le { $date } · en attente de la prochaine version
    [busy] mises à jour automatiques : désactivées · dernière vérification le { $date } · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : désactivées · dernière vérification le { $date } · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : désactivées · dernière vérification le { $date } · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] mises à jour automatiques : activées · à jour
    [installed] mises à jour automatiques : activées · nouvelle version installée
    [off] mises à jour automatiques : activées · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : activées · arrêt après deux essais infructueux
    [held] mises à jour automatiques : activées · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : activées · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : activées · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : activées · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : activées · en attente de la prochaine version
    [busy] mises à jour automatiques : activées · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : activées · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : activées · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] mises à jour automatiques : activées · dernière vérification le { $date } · à jour
    [installed] mises à jour automatiques : activées · dernière vérification le { $date } · nouvelle version installée
    [off] mises à jour automatiques : activées · dernière vérification le { $date } · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : activées · dernière vérification le { $date } · arrêt après deux essais infructueux
    [held] mises à jour automatiques : activées · dernière vérification le { $date } · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : activées · dernière vérification le { $date } · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : activées · dernière vérification le { $date } · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : activées · dernière vérification le { $date } · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : activées · dernière vérification le { $date } · en attente de la prochaine version
    [busy] mises à jour automatiques : activées · dernière vérification le { $date } · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : activées · dernière vérification le { $date } · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : activées · dernière vérification le { $date } · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] mises à jour automatiques : arrêtées après deux essais infructueux · à jour
    [installed] mises à jour automatiques : arrêtées après deux essais infructueux · nouvelle version installée
    [off] mises à jour automatiques : arrêtées après deux essais infructueux · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : arrêtées après deux essais infructueux · arrêt après deux essais infructueux
    [held] mises à jour automatiques : arrêtées après deux essais infructueux · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : arrêtées après deux essais infructueux · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : arrêtées après deux essais infructueux · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : arrêtées après deux essais infructueux · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : arrêtées après deux essais infructueux · en attente de la prochaine version
    [busy] mises à jour automatiques : arrêtées après deux essais infructueux · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : arrêtées après deux essais infructueux · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : arrêtées après deux essais infructueux · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · à jour
    [installed] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · nouvelle version installée
    [off] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · arrêt après deux essais infructueux
    [held] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · en attente de la prochaine version
    [busy] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : arrêtées après deux essais infructueux · dernière vérification le { $date } · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] mises à jour automatiques : jamais activées · à jour
    [installed] mises à jour automatiques : jamais activées · nouvelle version installée
    [off] mises à jour automatiques : jamais activées · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : jamais activées · arrêt après deux essais infructueux
    [held] mises à jour automatiques : jamais activées · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : jamais activées · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : jamais activées · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : jamais activées · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : jamais activées · en attente de la prochaine version
    [busy] mises à jour automatiques : jamais activées · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : jamais activées · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : jamais activées · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] mises à jour automatiques : jamais activées · dernière vérification le { $date } · à jour
    [installed] mises à jour automatiques : jamais activées · dernière vérification le { $date } · nouvelle version installée
    [off] mises à jour automatiques : jamais activées · dernière vérification le { $date } · les mises à jour automatiques sont désactivées
    [paused] mises à jour automatiques : jamais activées · dernière vérification le { $date } · arrêt après deux essais infructueux
    [held] mises à jour automatiques : jamais activées · dernière vérification le { $date } · les mises à jour sont suspendues
    [hold-unknown] mises à jour automatiques : jamais activées · dernière vérification le { $date } · impossible de lire l’état de suspension des mises à jour
    [offline] mises à jour automatiques : jamais activées · dernière vérification le { $date } · impossible de joindre le service de mise à jour
    [metered] mises à jour automatiques : jamais activées · dernière vérification le { $date } · en attente d’une connexion non limitée
    [waiting-for-signed-installer] mises à jour automatiques : jamais activées · dernière vérification le { $date } · en attente de la prochaine version
    [busy] mises à jour automatiques : jamais activées · dernière vérification le { $date } · une autre mise à jour était en cours
    [not-eligible] mises à jour automatiques : jamais activées · dernière vérification le { $date } · cette installation ne peut pas se mettre à jour
   *[failed] mises à jour automatiques : jamais activées · dernière vérification le { $date } · échec de la mise à jour ({ $code })
}

journal.cli.sol.update.catalogue.download = impossible de récupérer le catalogue des versions.

journal.cli.sol.update.catalogue.key = la clé de publication de cette version est illisible.

journal.cli.sol.update.catalogue.lane = voie de publication inconnue : { $lane }

journal.cli.sol.update.catalogue.latest = le repère de la dernière version est mal formé.

journal.cli.sol.update.catalogue.pin = le catalogue des versions indique une autre clé de publication.

journal.cli.sol.update.catalogue.release = le catalogue des versions ne correspond pas à la version demandée.

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = le catalogue des versions est non valide : révision du catalogue incorrecte.

journal.cli.sol.update.catalogue.schema.bad.desktop.version = le catalogue des versions est non valide : version de l’app de bureau incorrecte.

journal.cli.sol.update.catalogue.schema.bad.installer = le catalogue des versions est non valide : programme d’installation incorrect.

journal.cli.sol.update.catalogue.schema.bad.version = le catalogue des versions est non valide : version incorrecte.

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = le catalogue des versions est non valide : programme d’installation dans un schéma non pris en charge.

journal.cli.sol.update.catalogue.schema.key.id = le catalogue des versions est non valide : identifiant de clé incorrect.

journal.cli.sol.update.catalogue.schema.no.journal.version = le catalogue des versions est non valide : version du journal manquante.

journal.cli.sol.update.catalogue.schema.no.version = le catalogue des versions est non valide : version manquante.

journal.cli.sol.update.catalogue.schema.not.json = le catalogue des versions est non valide : format différent de JSON.

journal.cli.sol.update.catalogue.schema.unsupported.protocol = le catalogue des versions est non valide : protocole non pris en charge.

journal.cli.sol.update.catalogue.schema.unsupported.schema = le catalogue des versions est non valide : schéma non pris en charge.

journal.cli.sol.update.catalogue.signature = la vérification de la signature du catalogue des versions a échoué.

journal.cli.sol.update.catalogue.version = la version de plateforme demandée est non valide.

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }mettre à jour le journal { $brand } installé et les apps.{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }vérifier si une mise à jour est disponible sans rien changer{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }afficher le résultat en json{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }suivre la voie de publication ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }installer une version précise{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }suspendre les mises à jour à venir{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }lever la suspension des mises à jour{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }accepter les invites de mise à jour sans intervention{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values } : si ton journal se met à jour une fois par jour{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }afficher cette aide

journal.cli.sol.update.receipt.claimed.twice = le composant { $component } est revendiqué par le reçu d’arborescence et par celui du paquet

journal.cli.sol.update.receipt.duplicate.roles = les composants journal et cli sont tous deux consignés

journal.cli.sol.update.receipt.incomplete = le reçu d’installation est incomplet ou non pris en charge. utilise le programme d’installation d’origine pour le récupérer.

journal.cli.sol.update.receipt.key.duplicate = clé { $key } en double

journal.cli.sol.update.receipt.key.outside = clé hors section

journal.cli.sol.update.receipt.line.invalid = ligne mal formée : { $line }

journal.cli.sol.update.receipt.line.pair = format différent de key=value

journal.cli.sol.update.receipt.native.file = le fichier natif { $receipt_file } n’est pas un fichier ordinaire

journal.cli.sol.update.receipt.native.malformed = fichier natif { $receipt_file } mal formé : { $detail }

journal.cli.sol.update.receipt.native.route = la méthode d’installation du reçu natif doit être tree

journal.cli.sol.update.receipt.native.schema = le champ { $schema_field } du reçu natif doit valoir 1

journal.cli.sol.update.receipt.native.version = la version installée ne correspond pas à { $journal_field } dans le reçu

journal.cli.sol.update.receipt.package.file = le fichier { $config_file } du paquet n’est pas un fichier ordinaire

journal.cli.sol.update.receipt.package.malformed = fichier { $config_file } du paquet mal formé : { $detail }

journal.cli.sol.update.receipt.section.duplicate = section [{ $section }] en double

journal.cli.sol.update.receipt.section.key.duplicate = clé { $key } en double dans la section [{ $section }]

journal.cli.sol.update.receipt.section.unclosed = en-tête de section non fermé

journal.cli.sol.update.receipt.section.unknown = section inconnue dans { $config_file } : { $section }

journal.cli.sol.update.receipt.unrecorded = ce journal a été installé depuis un paquet sans le programme d’installation { $brand }. { $update_command } ne peut donc pas encore le mettre à jour. lance { $install_command } une fois. cette commande vérifie les fichiers installés par rapport à la version signée. ensuite, { $update_command } le met à jour.

journal.cli.sol.update.receipt.user.file = le fichier utilisateur { $config_file } n’est pas un fichier ordinaire

journal.cli.sol.update.receipt.user.malformed = fichier utilisateur { $config_file } mal formé : { $detail }

journal.cli.sol.update.report.available = une mise à jour est disponible.

journal.cli.sol.update.report.available.package.add = une mise à jour est disponible. cette installation vient d’un paquet. pour recevoir les mises à jour par ton système, ajoute le dépôt { $brand } : { $package_url }

journal.cli.sol.update.report.available.package.configured = une mise à jour est disponible. cette version a été installée depuis un paquet. les mises à jour passent par ton système.

journal.cli.sol.update.report.catalogue.invalid = les métadonnées de la version choisie ne sont pas valides.

journal.cli.sol.update.report.checkout = cette copie vient du dépôt source. installe le journal publié pour le mettre à jour.

journal.cli.sol.update.report.current = ton journal est à jour.

journal.cli.sol.update.report.current.package.add = ton journal est à jour. installé depuis un paquet. pour recevoir les mises à jour par ton système, ajoute le dépôt { $brand } : { $package_url }

journal.cli.sol.update.report.current.package.configured = ton journal est à jour. cette version a été installée depuis un paquet. les mises à jour passent par ton système.

journal.cli.sol.update.report.held = les mises à jour sont suspendues. lance { $unhold_command } pour les rétablir.

journal.cli.sol.update.report.hold.changed = impossible de lire l’état de suspension des mises à jour. aucun changement.

journal.cli.sol.update.report.hold.off = les mises à jour ne sont plus suspendues.

journal.cli.sol.update.report.hold.on = les mises à jour sont suspendues.

journal.cli.sol.update.report.hold.save = impossible d’enregistrer la suspension des mises à jour. vérifie les autorisations de ton répertoire de données.

journal.cli.sol.update.report.hold.unreadable = impossible de lire l’état de suspension des mises à jour.

journal.cli.sol.update.report.install.directory = impossible d’identifier le répertoire d’installation.

journal.cli.sol.update.report.installer.arguments = arguments du programme d’installation non valides.

journal.cli.sol.update.report.installer.failed = l’installation a échoué. utilise le programme d’installation d’origine pour la récupérer.

journal.cli.sol.update.report.installer.fetch = impossible de récupérer le programme d’installation.

journal.cli.sol.update.report.installer.run = impossible de lancer le programme d’installation.

journal.cli.sol.update.report.installer.tookover = ton journal a été mis à jour. il se met maintenant à jour sur place avec le programme d’installation { $brand }.

journal.cli.sol.update.report.installer.updated = ton journal a été mis à jour.

journal.cli.sol.update.report.linux = { $update_command } est disponible sur linux.

journal.cli.sol.update.report.mode = ce mode n’effectue pas de mise à jour.

journal.cli.sol.update.report.owner.unknown = impossible de déterminer comment cette copie de { $brand } a été installée. pour la mettre à jour, utilise le programme qui l’a installée.

journal.cli.sol.update.report.unknown = l’état de la mise à jour est inconnu.

journal.cli.sol.update.summary.failure = { $code } : { $message }

journal.cli.sol.update.summary.hold.held = suspension : active

journal.cli.sol.update.summary.hold.unheld = suspension : inactive

journal.cli.sol.update.summary.hold.unknown = suspension : état inconnu

journal.cli.sol.update.summary.journal = journal : { $value }

journal.cli.sol.update.summary.lane = voie de publication : { $value }

journal.cli.sol.update.summary.platform = plateforme : { $value }

journal.cli.sol.update.summary.route = mode d’installation : { $value }

journal.cli.sol.update.summary.target = disponible : { $available } (journal { $journal })

journal.cli.sol.usage = Utilisation : { $syntax }

journal.cli.sol.link.join.code.insecure = ce lien utilise une adresse de relais sans HTTPS. obtiens un nouveau lien d’association dans ton journal.

journal.cli.sol.link.join.scope = { $join } et { $confirm } utilisent uniquement l’ancienne connexion. utilise un lien d’association de ton journal pour une ancienne app.
journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }configurer un nouveau journal depuis le terminal sans ouvrir de navigateur.{ $line_break }{ $line_break }sous-commandes :{ $line_break }  { $sub_status }    afficher la progression actuelle, le nom et la marque{ $line_break }  { $sub_name }      enregistrer le nom que ton journal utilise pour toi{ $line_break }  { $sub_mark }      afficher ou régénérer une proposition de marque{ $line_break }  { $sub_lock }      verrouiller de façon permanente la marque proposée{ $line_break }  { $sub_thinking }  enregistrer un choix de réflexion ({ $choices }){ $line_break }  { $sub_finalize }  terminer la configuration ({ $flag_name }, { $flag_tz } facultatifs){ $line_break }{ $line_break }choix de réflexion :{ $line_break }  { $tok_local }         exécuter un modèle sur cet ordinateur{ $line_break }  { $tok_byo }           utiliser ton propre modèle{ $line_break }  { $tok_conf }  utiliser le traitement confidentiel{ $line_break }  { $tok_later }         choisir plus tard{ $line_break }{ $line_break }options :{ $line_break }  { $flag_name }          définir le nom que ton journal utilise pour toi{ $line_break }  { $flag_accept }      verrouiller la proposition de marque actuelle ou nouvellement générée{ $line_break }  { $flag_prop }  verrouiller un identifiant de proposition précis{ $line_break }  { $flag_think }     choisir la réflexion ({ $choices }){ $line_break }  { $flag_tz }     définir un nom de fuseau horaire IANA{ $line_break }  { $flag_json }             afficher une sortie lisible par machine
journal.cli.journal.init.name.error.invalid = saisis ton nom en texte brut.
journal.cli.journal.init.name.error.path = saisis un nom, pas un chemin de fichier.
journal.cli.journal.init.name.error.placeholder = saisis un nom que tu utilises, pas un libellé générique. ton journal s’en sert pour te distinguer des autres.
journal.cli.journal.init.name.error.required = saisis le nom que tu veux que ton journal utilise.
journal.cli.journal.init.name.saved = nom enregistré : { $name }
journal.cli.journal.init.noninteractive.name = aucun nom n’est encore confirmé. passe { $flag } ou exécute { $cmd } d’abord.
journal.cli.journal.init.prompt.name.default = ton nom [{ $default }] (appuie sur Entrée pour le conserver) :
journal.cli.journal.init.prompt.name.required = ton nom (prénom, ou le nom que tu utilises) :
journal.cli.journal.init.status.name.confirmed = Nom : { $name }
journal.cli.journal.init.status.name.suggested = Nom : pas encore confirmé (suggéré : { $name })
journal.cli.journal.init.status.name.unset = Nom : pas encore défini
journal.cli.journal.init.usage.missing.name = passe un nom après { $cmd } (par exemple : { $example }).
journal.cli.sol.help.command.link.open = ouvrir un journal servi dans ton navigateur
journal.cli.sol.link.open.error = { $solstone_link_open } : erreur : { $error }{ $line_break }
journal.cli.sol.link.open.failed = impossible d’obtenir un lien de navigateur depuis { $solstone_link_serve }. réessaie.{ $line_break }
journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }Ouvrir ton journal servi dans ton navigateur.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $path_arg }{ $space_13 }Page à ouvrir (par défaut : { $slash }){ $line_break }{ $line_break }options :{ $line_break }{ $h_help }{ $space_5 }afficher cette aide et quitter{ $line_break }{ $label_label }{ $space_2 }Libellé du jeu d’identifiants (seul lien associé par défaut){ $line_break }
journal.cli.sol.link.open.manual = ouvre ce lien dans ton navigateur dans les 30 secondes. il ne fonctionne qu’une fois :{ $line_break }{ $url }{ $line_break }
journal.cli.sol.link.open.manual.open = ouvre ce lien dans ton navigateur :{ $line_break }{ $url }{ $line_break }
journal.cli.sol.link.open.old.serve = ce lien est servi par une ancienne version. redémarre { $solstone_link_serve }, puis réessaie.{ $line_break }
journal.cli.sol.link.open.opened = ton journal a été ouvert dans ton navigateur.{ $line_break }
journal.cli.sol.link.open.path.invalid = { $path } doit commencer par { $slash }
journal.cli.sol.link.open.stopped = ce lien n’est pas servi actuellement. démarre-le avec { $solstone_link_serve }, puis réessaie.{ $line_break }
journal.cli.sol.link.open.unverified = impossible de confirmer que ton compte sert ce lien ; aucun lien de navigateur n’a donc été demandé.{ $line_break }
journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open } : erreur : { $error }{ $line_break }
journal.cli.sol.link.serve.endpoint.failed = impossible de créer le point de terminaison privé pour ce lien, { $solstone_link_serve } n’a donc pas démarré. réessaie dans un instant.
journal.cli.sol.link.serve.endpoint.in.use = une autre instance de { $solstone_link_serve } est déjà en cours d’exécution pour ce lien. arrête-la, puis réessaie.
journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }options :{ $line_break }{ $h_help }{ $space_12 }afficher cette aide et quitter{ $line_break }{ $label_label }{ $space_9 }Libellé du jeu d’identifiants{ $line_break }{ $port_port }{ $space_11 }Port de bouclage local à utiliser (par défaut : 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }Remplacer l’{ $url } du relais{ $line_break }{ $direct }{ $space_14 }Connexion directe uniquement : joindre le journal par connexion{ $line_break }{ $space_24 }directe, jamais par le relais. à utiliser quand ton journal est{ $line_break }{ $space_24 }joignable directement (même réseau ou VPN) pour éviter de{ $line_break }{ $space_24 }dépendre du relais.{ $line_break }{ $relay_only }{ $space_10 }Relais uniquement : joindre le journal par le relais,{ $line_break }{ $space_24 }jamais par connexion directe. à utiliser quand aucune connexion{ $line_break }{ $space_24 }directe ne doit être tentée, même si ton journal est joignable{ $line_break }{ $space_24 }localement.{ $line_break }{ $open }{ $space_16 }Accès ouvert : tout compte sur cet ordinateur peut utiliser{ $line_break }{ $space_24 }le port. sans cette option, { $solstone_link_serve }{ $line_break }{ $space_24 }répond uniquement à ton compte : les commandes { $solstone }{ $line_break }{ $space_24 }passent par le point de terminaison privé, et ton navigateur{ $line_break }{ $space_24 }passe par { $solstone_link_open }.{ $line_break }
journal.cli.sol.link.serve.private = ce port répond uniquement à ton compte. pour ouvrir ton journal dans un navigateur, exécute { $solstone_link_open }.
journal.cli.sol.link.status.access.open = Accès : tout compte sur cet ordinateur ; point de terminaison privé à { $endpoint }{ $line_break }
journal.cli.sol.link.status.access.private = Accès : uniquement ton compte, à { $endpoint }{ $line_break }
journal.cli.sol.link.status.unverified = État : non vérifié : quelque chose se trouve à son point de terminaison privé, mais impossible de confirmer que c’est le tien{ $line_break }

journal.cli.journal.recovery.retry.storage.needed = cette restauration copie depuis ton propre stockage, et ton journal n’a pas les identifiants de stockage. ouvre ton journal dans un navigateur et saisis-les-y. ou place les détails de stockage utilisés au départ dans un fichier JSON, avec `repository`, `backend` et `credentials`, puis relance cette commande avec `--byo-credentials-file` et le chemin du fichier.

journal.cli.journal.archive.stopped.try.again = réessaie, et si cela s’arrête encore, demande de l’aide.

journal.cli.sol.call.thinking.key.set = clé définie

journal.cli.journal.help.overview.v3 = { $invocation } - le journal sur cet ordinateur{ $line_break }{ $line_break }usage: { $syntax }{ $line_break }{ $line_break }commandes courantes :{ $line_break }{ $common }{ $line_break }{ $line_break }commandes locales et de maintenance :{ $line_break }{ $local }{ $line_break }{ $line_break }commandes de service et de pipeline :{ $line_break }{ $processes }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }afficher cette aide{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }afficher la version{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }activer le mode détaillé

journal.cli.journal.facet.retire.trashed = la facette "{ $name }" est dans la corbeille ; récupère-la dans les paramètres, ou efface-la d’abord pour retirer son nom

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }` n’est pas pris en charge. utilise plutôt `{ $timestamp }`.

journal.cli.sol.journal.retention.older = ton journal en cours d’exécution est plus ancien que cette commande ; rien n’a donc été modifié. redémarre ton journal sur l’ordinateur où il s’exécute, puis réessaie. si ce message réapparaît, la version sur cet ordinateur est aussi plus ancienne ; mets donc { $brand } à jour sur cet ordinateur et redémarre ton journal une nouvelle fois.

journal.cli.sol.skills.setup.warning.fix = mets { $paths } de côté si tu veux y placer la version de { $brand }, puis exécute { $command }

journal.cli.sol.skills.setup.warning.message = le contenu déjà présent à { $paths } a été conservé

journal.cli.sol.skills.status.conflict = { $agent } { $skill } en conflit

journal.cli.sol.skills.status.outdated = { $agent } { $skill } obsolète

journal.cli.sol.skills.warning.conflict = avertissement { $agent } { $skill } -> { $path } (lien existant conservé ; mets { $path } de côté si tu veux y placer la version de { $brand }, puis exécute { $command })

journal.cli.sol.skills.warning.uninstall.conflict = avertissement { $agent } { $skill } -> { $path } (pointe ailleurs ; conservé)

journal.cli.journal.archive.import.hidden.choices = les lieux ou noms que tu as masqués dans l’archive sont aussi masqués ici.

journal.cli.journal.archive.import.hidden.partial = certains lieux ou noms de l’archive sont maintenant masqués ici.

journal.cli.journal.archive.space.floor = cette copie risque de laisser trop peu de place pour ton journal. l’exportation va tout de même se lancer.

journal.cli.journal.archive.space.short = cette copie risque de ne pas tenir sur le disque choisi. l’exportation va tout de même se lancer.

journal.cli.sol.health.backlog.checking = vérification des segments encore à traiter…

journal.cli.sol.health.backlog.refresh = dernière vérification des segments lancée { $age }. nouvelle vérification en cours…

journal.cli.sol.health.index.checking = vérification de la recherche…

journal.cli.sol.health.index.refresh = dernière vérification de la recherche lancée { $age }. nouvelle vérification en cours…

journal.cli.sol.speakers.voice.changed = cette voix a changé. exécute de nouveau `solstone call speakers presence { $cluster_id }`.

journal.cli.sol.speakers.voice.code = code de la voix

journal.cli.sol.speakers.voice.empty = aucun échantillon disponible pour cette voix.

journal.cli.sol.speakers.voice.required = exécute `solstone call speakers presence { $cluster_id }`. puis réessaie de nommer ou d’ignorer la voix avec `--lines-digest CODE`.

journal.cli.sol.settings.region.help = utilise { $flag } avec un code pays ISO à deux lettres comme { $example } ou { $kosovo }. utilise { $reset } pour suivre de nouveau le paramètre de l’ordinateur du journal.

journal.cli.sol.settings.region.unconfirmed = impossible de confirmer le pays. vérifie avec { $command }. si le pays n’a pas changé, mets à jour ton journal et réessaie uniquement le changement de pays.
