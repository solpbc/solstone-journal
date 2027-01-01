journal.cli.backfill.committed = APPLIQUÉ

journal.cli.backfill.day.missing = Le jour { $day } est introuvable dans le journal

journal.cli.backfill.days = Impossible de lister les jours de la chronique : { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command } : erreur : l’argument { $flag } est incompatible avec { $previous }

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command } : erreur : l’argument { $day_flag } attend une valeur

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command } : erreur : arguments inconnus : { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }Ajoute rétroactivement des traces de traitement vides aux sorties natives bloquées{ $line_break }de { $handlers } qui n’ont qu’un en-tête{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }Jour au format { $date_format }. Par défaut, tous les jours{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }Réécrit les en-têtes { $jsonl_format } admissibles avec des traces de traitement vides{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }Affiche les sorties admissibles sans les modifier{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }Active la sortie détaillée{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }Active les logs de débogage

journal.cli.backfill.identity.ambiguous = le répertoire du flux nommé "{ $default_stream }" ne peut pas servir d’identifiant d’enregistrement : { $path }

journal.cli.backfill.identity.duplicate = plusieurs segments du flux { $stream } ont la même clé { $key }

journal.cli.backfill.identity.encoding = le chemin du segment ne peut pas être représenté en { $encoding } : { $path }

journal.cli.backfill.invalid.day = format de jour attendu : { $date_format }

journal.cli.backfill.marker = { $path } a été marqué, mais impossible de signaler le jour { $day } comme mis à jour : { $error }

journal.cli.backfill.preview = SIMULATION (aucune modification écrite)

journal.cli.backfill.segment.directory = Impossible de lister le contenu du répertoire de segments { $path } : { $error }

journal.cli.backfill.segments = Impossible de lister les segments du jour { $day } : { $error }

journal.cli.backfill.stamp.changed = Impossible de marquer { $path } : le fichier a changé après sa classification

journal.cli.backfill.stamp.read = Impossible de marquer { $path } : impossible de relire le fichier : { $error }

journal.cli.backfill.stamp.write = Impossible de marquer { $path } : échec de l’écriture : { $error }

journal.cli.backfill.stream.directory = Impossible de lister le contenu du répertoire de flux { $path } : ce n’est pas un répertoire

journal.cli.backfill.stream.encoding = le flux du segment ne peut pas être représenté en { $encoding } : { $path }

journal.cli.brain.arguments.invalid = { $command } : erreur : arguments invalides

journal.cli.brain.busy = Réflexion occupée : une vérification est déjà en cours

journal.cli.brain.check.config = échec de la vérification de la réflexion : impossible de lire la configuration du journal : { $detail }

journal.cli.brain.check.failure = échec de la vérification de la réflexion : { $detail }

journal.cli.brain.check.fingerprint.options = l’empreinte active attendue et l’absence attendue s’excluent mutuellement

journal.cli.brain.check.key.missing = le fournisseur a besoin d’une clé et ton journal n’a pas pu confirmer l’enregistrement du résultat.

journal.cli.brain.check.key.rejected = le fournisseur a refusé cette clé et ton journal n’a pas pu confirmer l’enregistrement du résultat.

journal.cli.brain.check.open.directory = échec de l’ouverture d’un descendant du répertoire à plat pour { $path } : { $reason }

journal.cli.brain.check.random = impossible de générer des octets aléatoires sûrs

journal.cli.brain.heading.blocked = Réflexion bloquée : { $reason }

journal.cli.brain.heading.blocked.component = Réflexion bloquée : { $reason } ({ $component })

journal.cli.brain.heading.checking = Vérification de la réflexion en cours : { $reason }

journal.cli.brain.heading.checking.component = Vérification de la réflexion en cours : { $reason } ({ $component })

journal.cli.brain.heading.other = Réflexion { $state } : { $reason }

journal.cli.brain.heading.other.component = Réflexion { $state } : { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = La réflexion ne fonctionne pas : { $reason }

journal.cli.brain.heading.unhealthy.component = La réflexion ne fonctionne pas : { $reason } ({ $component })

journal.cli.brain.heading.unknown = État de la réflexion inconnu : { $reason }

journal.cli.brain.heading.unknown.component = État de la réflexion inconnu : { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Produire du { $json_format } au lieu d’une sortie en texte brut{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }afficher cette aide et quitter

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }Commandes pour connaître l’état du moteur de réflexion actif et lancer une actualisation limitée.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }Afficher l’état du moteur de réflexion actif{ $line_break }    { $refresh }Lancer une vérification limitée du moteur actif{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }afficher cette aide et quitter

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }Produire du { $json_format } au lieu d’une sortie en texte brut

journal.cli.brain.hold.capacity = la capacité de suspension des identifiants est indisponible

journal.cli.brain.hold.invalid.provider = fournisseur non pris en charge pour la suspension des identifiants

journal.cli.brain.hold.root.changed = la racine du journal admise a changé

journal.cli.brain.hold.superseded = la validation des identifiants a été remplacée

journal.cli.brain.hold.unavailable = l’état de la suspension des identifiants est indisponible

journal.cli.brain.ready.byo = Réflexion prête : ton propre modèle

journal.cli.brain.ready.byo.checked = Réflexion prête : ton propre modèle, vérifié il y a { $age }

journal.cli.brain.ready.byo.model = Réflexion prête : ton propre modèle { $model }

journal.cli.brain.ready.byo.model.checked = Réflexion prête : ton propre modèle { $model }, vérifié il y a { $age }

journal.cli.brain.ready.local = Réflexion prête : réflexion locale

journal.cli.brain.ready.local.checked = Réflexion prête : réflexion locale, vérifiée il y a { $age }

journal.cli.brain.ready.local.model = Réflexion prête : réflexion locale { $model }

journal.cli.brain.ready.local.model.checked = Réflexion prête : réflexion locale { $model }, vérifiée il y a { $age }

journal.cli.brain.ready.other = Réflexion prête : { $lane }

journal.cli.brain.ready.other.checked = Réflexion prête : { $lane }, dernière vérification il y a { $age }

journal.cli.brain.ready.other.model = Réflexion prête : { $lane } { $model }

journal.cli.brain.ready.other.model.checked = Réflexion prête : { $lane } { $model }, dernière vérification il y a { $age }

journal.cli.brain.ready.spp = Réflexion prête : traitement confidentiel

journal.cli.brain.ready.spp.checked = Réflexion prête : traitement confidentiel, état de préparation vérifié il y a { $age }

journal.cli.brain.ready.spp.model = Réflexion prête : traitement confidentiel { $model }

journal.cli.brain.ready.spp.model.checked = Réflexion prête : traitement confidentiel { $model }, état de préparation vérifié il y a { $age }

journal.cli.brain.ready.unknown = Réflexion prête : mode inconnu

journal.cli.brain.ready.unknown.checked = Réflexion prête : mode inconnu, dernière vérification il y a { $age }

journal.cli.brain.ready.unknown.model = Réflexion prête : mode inconnu { $model }

journal.cli.brain.ready.unknown.model.checked = Réflexion prête : mode inconnu { $model }, dernière vérification il y a { $age }

journal.cli.brain.settlement.fingerprint.changed = la clé de l’empreinte protégée a changé après la validation

journal.cli.brain.settlement.publication.changed = la validation des identifiants a changé après son enregistrement

journal.cli.brain.settlement.root.changed = le chemin admis du journal a changé

journal.cli.brain.settlement.selection.changed = le choix des identifiants a changé pendant l’actualisation

journal.cli.brain.settlement.unconfirmed = l’enregistrement de la validation des identifiants n’a pas été confirmé

journal.cli.brain.settlement.validation.changed = la validation des identifiants a changé après l’actualisation

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = l’état global checking exige le marqueur checking correspondant

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = le motif de vérification ne constitue pas un élément de preuve valide pour le composant

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = l’état du composant ne correspond pas au motif global

journal.cli.brain.validation.detail = { $field } : { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = valeur d’énumération du diagnostic non autorisée

journal.cli.brain.validation.diagnostic.key.not.allowed = clé de diagnostic non autorisée

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = la valeur du diagnostic doit être une chaîne de l’énumération

journal.cli.brain.validation.does.not.match.aggregate.state = ne correspond pas à { $token_aggregate_state }

journal.cli.brain.validation.expected.sha256.hex.string = chaîne hexadécimale { $token_sha_256 } attendue

journal.cli.brain.validation.is.required.when.status.is.ok = obligatoire si l’état vaut ok

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = il manque l’élément de preuve applicable au mode, sans cause de plus haute priorité

journal.cli.brain.validation.must.be.a.non.negative.integer = doit être un entier positif ou nul

journal.cli.brain.validation.must.be.a.sha256.hex.digest = doit être une empreinte hexadécimale { $token_sha_256 }

journal.cli.brain.validation.must.be.a.string = doit être une chaîne de caractères

journal.cli.brain.validation.must.be.a.string.or.null = doit être une chaîne de caractères ou null

journal.cli.brain.validation.must.be.an.integer = doit être un entier

journal.cli.brain.validation.must.be.an.iso8601.timestamp = doit être un horodatage { $token_iso_8601 }

journal.cli.brain.validation.must.be.an.object = doit être un objet

journal.cli.brain.validation.must.be.evidence.recordable = doit pouvoir être consigné comme élément de preuve

journal.cli.brain.validation.must.be.non.empty = ne doit pas être vide

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = doit valoir null lorsque { $token_aggregate_state } vaut ready

journal.cli.brain.validation.must.be.provider.key.invalid = doit valoir { $token_provider_key_invalid }

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = doit être renseigné lorsque { $token_aggregate_state } ne vaut pas ready

journal.cli.brain.validation.non.ok.evidence.requires.reason = un élément de preuve dont l’état diffère de ok exige un motif

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } est valable uniquement pour generate

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = le motif de { $token_not_attempted } doit reprendre le motif du prérequis en cause

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } exige un prérequis dont l’état diffère de ok

journal.cli.brain.validation.ok.evidence.requires.null.reason = un élément de preuve d’état ok exige un motif null

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = le renouvellement du prérequis exige l’état ok ou un échec déclaré

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = motif non autorisé pour le composant de la preuve

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = l’état global ou le motif de l’enregistrement ne correspond pas aux preuves

journal.cli.brain.validation.unknown.field = champ inconnu

journal.cli.brain.validation.unknown.top.level.field = champ de premier niveau inconnu

journal.cli.brain.validation.unknown.value = valeur inconnue

journal.cli.brain.validation.unsupported.binding.version = version de la liaison non prise en charge

journal.cli.brain.validation.unsupported.schema.version = version du schéma non prise en charge

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = l’empreinte du moteur de réflexion actif est indisponible

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = le motif d’abandon du moteur de réflexion ne peut pas être consigné comme élément de preuve

journal.cli.brain.writer.brain.fingerprint.changed = l’empreinte du moteur de réflexion a changé

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = la clé de l’empreinte du moteur de réflexion est indisponible

journal.cli.brain.writer.brain.lane.changed = le mode du moteur de réflexion a changé

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = les éléments de preuve des prérequis du moteur de réflexion ne sont pas sûrs

journal.cli.brain.writer.brain.record.changed.during.inspection = L’enregistrement du moteur de réflexion a changé pendant l’inspection

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = le marqueur de vérification de l’actualisation du moteur de réflexion est absent

journal.cli.brain.writer.brain.refresh.permit.expired = l’autorisation d’actualiser le moteur de réflexion a expiré

journal.cli.brain.writer.brain.refresh.record.revision.changed = la révision de l’enregistrement d’actualisation du moteur de réflexion a changé

journal.cli.brain.writer.brain.refresh.revision.changed = la révision de l’actualisation du moteur de réflexion a changé

journal.cli.brain.writer.brain.refresh.run.id.changed = l’identifiant d’exécution de l’actualisation du moteur de réflexion a changé

journal.cli.brain.writer.brain.runtime.failure.marker.changed = le marqueur d’échec d’exécution du moteur de réflexion a changé

journal.cli.brain.writer.configuration.rejection.changed.after.publication = le refus de la configuration a changé après son enregistrement

journal.cli.brain.writer.credential.authority.changed.during.inspection = l’autorité des identifiants a changé pendant l’inspection

journal.cli.brain.writer.credential.authority.changed.during.observation = l’autorité des identifiants a changé pendant l’observation

journal.cli.brain.writer.credential.authority.is.not.an.object = l’autorité des identifiants n’est pas un objet

journal.cli.brain.writer.credential.authority.is.unreadable = l’autorité des identifiants est illisible

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = impossible de lire l’autorité de la liaison des identifiants : { $error }

journal.cli.brain.writer.credential.hold.authority.changed = l’autorité de la suspension des identifiants a changé

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = l’autorité de la suspension des identifiants n’est pas un objet

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = l’autorité de la suspension des identifiants est illisible : { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = l’autorité de l’observation des identifiants n’est pas un objet

journal.cli.brain.writer.credential.observation.authority.is.unreadable = l’autorité de l’observation des identifiants est illisible

journal.cli.brain.writer.credential.observation.changed.during.refresh = l’observation des identifiants a changé pendant l’actualisation

journal.cli.brain.writer.credential.observation.changed.during.work = l’observation des identifiants a changé pendant le traitement

journal.cli.brain.writer.credential.observation.identity.is.invalid = l’identité de l’observation des identifiants n’est pas valide

journal.cli.brain.writer.credential.observation.lacks.original.binding = il manque la liaison d’origine de l’observation des identifiants

journal.cli.brain.writer.credential.observations.are.not.an.object = les observations des identifiants ne forment pas un objet

journal.cli.brain.writer.credential.process.state.changed.during.inspection = l’état du processus des identifiants a changé pendant l’inspection

journal.cli.brain.writer.credential.publication.reservation.is.absent = la réservation pour l’enregistrement des identifiants est absente

journal.cli.brain.writer.credential.rejection.changed.after.publication = le refus des identifiants a changé après son enregistrement

journal.cli.brain.writer.credential.rejection.changed.during.refresh = le refus des identifiants a changé pendant l’actualisation

journal.cli.brain.writer.credential.rejection.changed.during.validation = le refus des identifiants a changé pendant la validation

journal.cli.brain.writer.field.must.be.an.object = { $field } doit être un objet

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = la clé de l’empreinte protégée a changé après le refus

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = la clé de l’empreinte protégée a changé pendant l’admission

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = la clé de l’empreinte protégée a changé pendant l’inspection

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = la clé de l’empreinte protégée a changé pendant la validation

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = la clé de l’empreinte protégée est absente alors qu’une liaison des identifiants existe

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = la clé de l’empreinte protégée est absente alors qu’une autorité des identifiants existe

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = la clé de l’empreinte protégée est indisponible

journal.cli.brain.writer.reason.is.not.recordable.evidence = le motif ne peut pas être consigné comme élément de preuve

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = le reçu de refus de l’actualisation ne correspond pas à sa sonde

journal.cli.brain.writer.rejection.receipt.root.provider.changed = la racine ou le fournisseur du reçu de refus a changé

journal.cli.brain.writer.settled.credential.observation.changed.during.work = l’observation confirmée des identifiants a changé pendant le traitement

journal.cli.brain.writer.validation.result.does.not.match.its.credential = le résultat de la validation ne correspond pas à l’identifiant concerné

journal.cli.brain.writer.validation.result.is.not.an.object = le résultat de la validation n’est pas un objet

journal.cli.depict.admission = échec de l’admission du processus du journal : { $detail }

journal.cli.depict.admission.binding.mismatch = la liaison à l’installation ne correspond pas au lancement

journal.cli.depict.admission.birth.invalid = les données de création du processus { $linux } contiennent un { $boot } mal formé

journal.cli.depict.admission.birth.position = les données de création du processus { $linux } contiennent un { $boot } mal formé à la ligne { $line }, colonne { $column }

journal.cli.depict.admission.byte.count = le tube de lancement a renvoyé un nombre d’octets non valide

journal.cli.depict.admission.cleanup.pending = le nettoyage des { $io } du lancement précédent reste incomplet

journal.cli.depict.admission.commit.mismatch = le commit d’admission du lancement ne correspond pas

journal.cli.depict.admission.deadline.elapsed = le délai de lancement est écoulé

journal.cli.depict.admission.deadline.invalid = délai de lancement { $windows } expiré ou non valide

journal.cli.depict.admission.descriptor.encoding = descripteur de lancement { $windows } hors { $unicode }

journal.cli.depict.admission.descriptor.size = descripteur de lancement { $windows } trop volumineux

journal.cli.depict.admission.endpoint = point de terminaison de lancement non valide

journal.cli.depict.admission.entry.hosted = tâche installée sur un point d’entrée hébergé

journal.cli.depict.admission.entry.mismatch = la variante de lancement ou l’action installée ne correspond pas

journal.cli.depict.admission.frame.size = taille de la trame de lancement non valide

journal.cli.depict.admission.grant.access = l’accès ou le type du handle de lancement ne correspond pas à son autorisation

journal.cli.depict.admission.grant.disk = l’autorisation de lancement n’est pas un fichier sur disque

journal.cli.depict.admission.grant.duplicate = handle ou type d’autorisation de lancement en double

journal.cli.depict.admission.grant.ordinary = l’autorisation de lancement n’est pas un fichier ordinaire sur disque

journal.cli.depict.admission.guard.duplicate = garde-fou de l’installation : contrôle d’identité { $field } en double

journal.cli.depict.admission.guard.encoding = garde-fou de l’installation hors { $unicode }

journal.cli.depict.admission.guard.invalid = garde-fou de l’installation : contrôle d’identité { $field } non valide

journal.cli.depict.admission.guard.mismatch = le tuple du garde-fou de lancement diffère du garde-fou hérité

journal.cli.depict.admission.guard.missing = garde-fou de l’installation : champs du contrôle d’identité incomplets

journal.cli.depict.admission.handle.invalid = handle transféré non valide

journal.cli.depict.admission.identity.io.local.folder = recherche du dossier connu { $local_data } : { $error }

journal.cli.depict.admission.identity.io.marker.clone = copie du repère d’adoption : { $error }

journal.cli.depict.admission.identity.io.marker.read = lecture du repère d’adoption : { $error }

journal.cli.depict.admission.identity.io.marker.stat = lecture des attributs du repère d’adoption : { $error }

journal.cli.depict.admission.identity.io.namespace.read = lecture du répertoire de l’espace de noms : { $error }

journal.cli.depict.admission.identity.io.owner.open = ouverture du répertoire du propriétaire : { $error }

journal.cli.depict.admission.identity.io.record.read = lecture de l’enregistrement d’identité : { $error }

journal.cli.depict.admission.identity.io.record.stat = lecture des attributs de l’enregistrement d’identité : { $error }

journal.cli.depict.admission.identity.io.root = résolution du chemin canonique de la racine : { $error }

journal.cli.depict.admission.identity.io.storage.attrs = lecture des attributs de stockage : { $error }

journal.cli.depict.admission.identity.io.storage.file = ouverture du fichier de stockage : { $error }

journal.cli.depict.admission.identity.io.storage.identity = lecture de l’identité du stockage : { $error }

journal.cli.depict.admission.identity.io.storage.lock = verrouillage du stockage d’identité : { $error }

journal.cli.depict.admission.identity.io.storage.open = ouverture du répertoire de stockage : { $error }

journal.cli.depict.admission.identity.local.encoding = le dossier connu { $local_data } n’est pas encodé en { $utf } valide

journal.cli.depict.admission.identity.marker.content = le contenu du repère d’adoption n’est pas valide

journal.cli.depict.admission.identity.marker.missing = l’enregistrement validé n’a pas de repère d’adoption

journal.cli.depict.admission.identity.marker.orphan = repère d’adoption orphelin

journal.cli.depict.admission.identity.marker.size = la taille du repère d’adoption n’est pas valide

journal.cli.depict.admission.identity.namespace.child = élément enfant inconnu dans l’espace de noms

journal.cli.depict.admission.identity.owner.poisoned = le coordinateur du propriétaire est dans un état incohérent

journal.cli.depict.admission.identity.path.device = les chemins littéraux et les chemins de périphérique { $windows } sont refusés

journal.cli.depict.admission.identity.path.encoding = le chemin { $windows } n’est pas encodé en { $utf } valide

journal.cli.depict.admission.identity.path.escape = le chemin { $windows } sort de sa racine absolue

journal.cli.depict.admission.identity.path.nul = le chemin { $windows } contient un { $nul } intérieur

journal.cli.depict.admission.identity.path.relative = le chemin { $windows } doit être entièrement qualifié

journal.cli.depict.admission.identity.path.server = le chemin { $unc } { $windows } ne contient pas de serveur

journal.cli.depict.admission.identity.path.share = le chemin { $unc } { $windows } ne contient pas de partage

journal.cli.depict.admission.identity.path.size = le chemin dépasse { $limit } octets

journal.cli.depict.admission.identity.prepared = l’enregistrement d’identité de l’installation est préparé

journal.cli.depict.admission.identity.record.missing = l’enregistrement de l’espace de noms est absent

journal.cli.depict.admission.identity.record.size = l’enregistrement d’identité dépasse les limites

journal.cli.depict.admission.identity.root.mismatch = l’enregistrement ne lie pas la racine demandée

journal.cli.depict.admission.identity.storage.directory = le chemin de stockage ne désigne pas un répertoire

journal.cli.depict.admission.identity.storage.file = le chemin de stockage ne désigne pas un fichier ordinaire

journal.cli.depict.admission.identity.storage.reparse = le chemin de stockage désigne un point d’analyse

journal.cli.depict.admission.identity.tombstoned = l’enregistrement d’identité de l’installation est marqué comme supprimé

journal.cli.depict.admission.nonce = nonce du point de terminaison de lancement non valide

journal.cli.depict.admission.obsolete = repère de lancement { $windows } obsolète

journal.cli.depict.admission.offer.mismatch = la provenance de l’offre de lancement ne correspond pas

journal.cli.depict.admission.parent.mismatch = le serveur de lancement n’est pas le processus parent direct attendu

journal.cli.depict.admission.parent.provenance = provenance du lancement par le parent non valide

journal.cli.depict.admission.peer.unverified = impossible de vérifier que le pair du tube de lancement est actif

journal.cli.depict.admission.process.creation = le { $filetime } de création du processus { $windows } en cours est indisponible

journal.cli.depict.admission.process.signaled = le processus { $windows } actuel est terminé

journal.cli.depict.admission.provenance = provenance du lancement non valide

journal.cli.depict.admission.record.ascii = l’enregistrement d’identité n’est pas en { $ascii }

journal.cli.depict.admission.record.checksum = somme de contrôle de l’enregistrement d’identité incohérente

journal.cli.depict.admission.record.field = { $field } non valide dans l’enregistrement d’identité

journal.cli.depict.admission.record.lines = l’enregistrement d’identité ne contient pas exactement huit lignes terminées par { $linefeed }

journal.cli.depict.admission.record.size = l’enregistrement d’identité dépasse { $size }

journal.cli.depict.admission.root.missing = l’exécutable lancé n’a pas de racine d’installation

journal.cli.depict.admission.server.mismatch = l’identité du serveur du tube de lancement ne correspond pas

journal.cli.depict.admission.snapshot.absent = le processus en cours est absent de l’instantané du parent

journal.cli.depict.admission.task.provenance = provenance de la tâche installée non valide

journal.cli.depict.admission.wait.complete = échec de l’attente des { $io } de lancement : { $error } ; annulation des { $io } terminée

journal.cli.depict.admission.wait.deadline.complete = le délai de lancement est écoulé ; annulation des { $io } terminée

journal.cli.depict.admission.wait.deadline.incomplete = le délai de lancement est écoulé ; le nettoyage incomplet des { $io } est conservé

journal.cli.depict.admission.wait.incomplete = échec de l’attente des { $io } de lancement : { $error } ; le nettoyage incomplet des { $io } est conservé

journal.cli.depict.detection.unavailable = La détection d’objets est indisponible. Exécute `{ $command }` pour vérifier ou réparer les ressources { $engine }.

journal.cli.depict.detection.unavailable.windows = la détection d’objets est indisponible. répare ou réinstalle ton journal.

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.metadata.invalid = depict natif : { $format } de { $variable } non valide

journal.cli.describe.cancelled = describe annulé

journal.cli.describe.decode.failed = échec du décodage de la vidéo : { $path }

journal.cli.describe.deferred = describe différé

journal.cli.describe.deferred.reason = describe différé : { $reason }

journal.cli.describe.faces.skipped = enrichissement des données de visage ignoré : { $kind }

journal.cli.describe.file.encoding = le chemin de la vidéo doit avoir un nom de fichier en { $encoding }

journal.cli.describe.output.encode = échec de l’encodage de la sortie : { $error }

journal.cli.describe.output.write = échec de l’écriture de la sortie : { $error }

journal.cli.describe.path.config = impossible de lire le chemin du journal : { $reason }

journal.cli.describe.path.home = impossible de trouver le répertoire personnel : { $reason }

journal.cli.describe.pipeline.flat.bound = le nom lié existe et désigne autre chose qu’un répertoire

journal.cli.describe.pipeline.flat.create.flat.directory.child = échec de la création de l’entrée { $path } dans le répertoire à plat : { $detail }

journal.cli.describe.pipeline.flat.normal = le nom doit contenir un seul composant ordinaire

journal.cli.describe.pipeline.flat.read.flat.directory.identity = échec de la lecture de l’identité du répertoire à plat pour { $path } : { $detail }

journal.cli.describe.pipeline.flat.relative = le chemin doit être une suite non vide de composants ordinaires et portables

journal.cli.describe.pipeline.flat.revalidate.flat.directory = échec de la revalidation du répertoire à plat pour { $path } : { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = échec de la lecture des attributs d’un descendant du répertoire à plat pour { $path } : { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = échec de la lecture des attributs du descendant ouvert du répertoire à plat pour { $path } : { $detail }

journal.cli.describe.pipeline.flat.utf8 = le nom n’est pas du texte { $encoding } valide

journal.cli.describe.pipeline.frames.failed = toutes les demandes d’images de describe ont échoué

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path } : observation de la destination installée après déplacement : { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path } : rapprochement de l’installation après l’échec du déplacement : { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path } : revalidation des chemins d’installation après déplacement : { $detail }

journal.cli.describe.pipeline.jobs = { $flag } doit être strictement positif

journal.cli.describe.pipeline.merge.frame = image de fusion manquante

journal.cli.describe.pipeline.metadata.object = { $segment_meta } doit être un objet

journal.cli.describe.pipeline.ocr.coverage = la couverture { $ocr } de l’écran est incomplète ; les diagnostics privés des images consignent ce qui manque

journal.cli.describe.pipeline.ocr.publication = échec de l’enregistrement du résultat { $ocr } de l’écran : { $kind }

journal.cli.describe.pipeline.ocr.retire = impossible de retirer l’agrégat { $ocr } obsolète de l’écran : { $kind }

journal.cli.describe.pipeline.parent = la vidéo n’a pas de répertoire parent

journal.cli.describe.pipeline.progress = la fenêtre d’images de describe n’a pas avancé

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = l’ancrage n’est pas un chemin de volume { $guid } du { $manager }

journal.cli.describe.pipeline.publish.changed = la publication préparée a changé

journal.cli.describe.pipeline.publish.component = le dernier élément de publication n’est pas un composant ordinaire

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = le répertoire courant n’est pas en { $encoding } valide

journal.cli.describe.pipeline.publish.destination = la destination de publication n’est pas un fichier ordinaire

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = la destination désigne déjà le fichier source

journal.cli.describe.pipeline.publish.destination.changed.during.publication = la destination a changé pendant la publication

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = la destination n’a pas de nom ordinaire

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = la destination est un point d’analyse

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = la destination n’est pas un fichier ordinaire

journal.cli.describe.pipeline.publish.identity = l’identité de la publication préparée a changé

journal.cli.describe.pipeline.publish.identity.value.out.of.range = valeur d’identité hors limites

journal.cli.describe.pipeline.publish.install.publication.exhausted = tentatives de publication de l’installation épuisées

journal.cli.describe.pipeline.publish.leaf = dernier élément de publication manquant

journal.cli.describe.pipeline.publish.mode.exceeds.o = le mode dépasse { $octal }

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = le chemin utilisé pour le déplacement contient un { $nul } intérieur

journal.cli.describe.pipeline.publish.parent = parent de publication manquant

journal.cli.describe.pipeline.publish.path = { $path } : { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = le chemin de publication n’est pas en { $encoding } valide

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = l’identité de la destination publiée ne correspond pas à celle de la source actuelle

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = la destination publiée n’est pas un fichier ordinaire

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = le nom de la destination publiée est absent

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = la source et la destination sont sur des volumes différents

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = la source et la destination désignent le même fichier

journal.cli.describe.pipeline.publish.source.has.no.normal.name = la source n’a pas de nom ordinaire

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = l’identité de la source a changé avant la publication

journal.cli.describe.pipeline.publish.source.identity.is.negative = l’identité de la source est négative

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = le nom de la source a changé avant la publication

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = le nom de la source est absent avant la publication

journal.cli.describe.pipeline.publish.sync = échec de la synchronisation du parent de publication de describe : { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path } : { $operation } : { $detail }

journal.cli.describe.pipeline.reappear = l’image { $frame } de describe n’est pas réapparue avec le même horodatage

journal.cli.describe.pipeline.record.parent.changed = le parent du texte de l’écran a changé

journal.cli.describe.pipeline.record.parent.plain = le parent du texte de l’écran n’est pas un répertoire ordinaire

journal.cli.describe.pipeline.reopen = describe n’a pas pu rouvrir la vidéo pour produire les données d’image

journal.cli.describe.pipeline.resize = échec du redimensionnement de l’image à classer

journal.cli.describe.pipeline.response.id = l’identifiant manque dans la réponse de la session

journal.cli.describe.pipeline.response.unmatched = réponse sans correspondance

journal.cli.describe.pipeline.retry.binding = la liaison de l’image pour la nouvelle tentative { $ocr } a changé

journal.cli.describe.pipeline.retry.evidence.missing = éléments de preuve de la nouvelle tentative manquants

journal.cli.describe.pipeline.retry.handler = le gestionnaire d’échec natif a changé

journal.cli.describe.pipeline.retry.id = l’identité de la nouvelle tentative native n’est pas en { $encoding }

journal.cli.describe.pipeline.retry.incomplete = la nouvelle tentative { $ocr } n’a pas atteint la dernière image admissible

journal.cli.describe.pipeline.retry.input.changed = l’entrée de la nouvelle tentative a changé pendant la lecture

journal.cli.describe.pipeline.retry.input.regular = l’entrée de la nouvelle tentative n’est pas un fichier ordinaire

journal.cli.describe.pipeline.retry.io.allocate = impossible de créer la zone de préparation

journal.cli.describe.pipeline.retry.io.dest.namespace = l’espace de noms de destination a changé avant la publication

journal.cli.describe.pipeline.retry.io.file.kind = l’entrée n’est pas un fichier ordinaire

journal.cli.describe.pipeline.retry.io.file.reparse = l’entrée est un point d’analyse

journal.cli.describe.pipeline.retry.io.fsync = fsync du répertoire parent dégradé pour { $path } : { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = l’identité du parent lié a changé avant la publication

journal.cli.describe.pipeline.retry.io.parent.kind = le parent n’est pas un répertoire réel

journal.cli.describe.pipeline.retry.io.parent.rename = le chemin du parent a changé avant la publication

journal.cli.describe.pipeline.retry.io.parent.reparse = le parent est un point d’analyse

journal.cli.describe.pipeline.retry.io.prepare = l’identité de la zone de préparation a changé pendant la préparation

journal.cli.describe.pipeline.retry.io.stage.identity = l’identité de la zone de préparation a changé avant la publication

journal.cli.describe.pipeline.retry.io.stage.namespace = l’espace de noms de la zone de préparation a changé avant la publication

journal.cli.describe.pipeline.retry.io.tmp = impossible de créer un fichier temporaire unique

journal.cli.describe.pipeline.retry.journal = le journal de la nouvelle tentative native ne correspond pas

journal.cli.describe.pipeline.retry.open = impossible de rouvrir la vidéo pour la nouvelle tentative { $ocr }

journal.cli.describe.pipeline.retry.permission.changed = l’autorisation de la nouvelle tentative native a changé

journal.cli.describe.pipeline.retry.permission.missing = l’autorisation de la nouvelle tentative native est absente

journal.cli.describe.pipeline.root.canonicalize.journal.root = résolution du chemin canonique de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = impossible de vérifier l’état de la racine de synchronisation { $cloud_files }

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = le système de fichiers n’est ni { $ntfs } ni { $refs }

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = impossible de vérifier le type de système de fichiers

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = la racine du journal contient un point d’analyse

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = la racine du journal contient un { $nul } intérieur

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = la racine du journal a un nom portable non valide

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = la racine du journal est une racine de synchronisation { $cloud_files }

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = la racine du journal est un point d’analyse

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = la racine du journal se trouve sur un volume distant

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = la racine du journal se trouve sur un disque { $ram }

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = la racine du journal se trouve sur un support amovible ou optique

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = le chemin de la racine du journal doit être lexicalement canonique

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = la racine du journal doit utiliser un chemin complet avec lecteur

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = le type de volume de la racine du journal est inconnu

journal.cli.describe.pipeline.root.open.filesystem.root = ouverture de la racine du système de fichiers : { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = ouverture du répertoire du journal : { $detail }

journal.cli.describe.pipeline.root.open.journal.root = ouverture de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = ouverture d’un répertoire de niveau supérieur à la racine du journal : { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = ouverture de la surveillance de l’espace de noms à la racine du journal : { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = ouverture de la racine vérifiée du lecteur : { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = ouverture de la racine vérifiée du journal : { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = lecture des attributs d’un répertoire de niveau supérieur à la racine du journal : { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = lecture des attributs de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = lecture du type de lecteur de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = lecture de l’identité de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = lecture des attributs de surveillance de l’espace de noms de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = lecture de l’identité de surveillance de l’espace de noms de la racine du journal : { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = lecture des attributs de la racine du journal conservée : { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = lecture de l’identité de la racine du journal conservée : { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = lecture des attributs de la racine vérifiée du lecteur : { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = lecture de l’identité de la racine vérifiée du lecteur : { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = lecture des attributs de la racine vérifiée du journal : { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = lecture de l’identité de la racine vérifiée du journal : { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = lecture de l’identité du fichier source : { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = relecture des attributs de la racine acquise du journal : { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = lecture des attributs de la racine acquise du journal : { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = lecture des attributs du composant de racine canonique : { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = lecture des attributs du composant ouvert de racine canonique : { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = lecture des attributs de la racine ouverte du système de fichiers : { $detail }

journal.cli.describe.pipeline.row.frame = { $frame_key } manque dans la ligne de describe

journal.cli.describe.pipeline.source.bytes = les octets de la source { $ocr } ont changé

journal.cli.describe.pipeline.source.changed = la source { $ocr } a changé avant la publication

journal.cli.describe.pipeline.source.identity = l’identité de la source { $ocr } a changé

journal.cli.describe.pipeline.source.open = la source { $ocr } a changé pendant l’ouverture

journal.cli.describe.pipeline.source.plain = la source { $ocr } n’est pas un fichier ordinaire

journal.cli.describe.pipeline.temp = impossible de créer un fichier temporaire pour describe

journal.cli.describe.pipeline.timestamp = l’horodatage manque dans l’image { $frame } de describe

journal.cli.describe.pipeline.windows.cleanup = { $detail } ; impossible de supprimer la zone de préparation { $stage } : { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = le nom contient un deux-points

journal.cli.describe.pipeline.windows.name.control = le nom contient un caractère de contrôle

journal.cli.describe.pipeline.windows.name.dot.component = "." et ".." ne sont pas des noms valides

journal.cli.describe.pipeline.windows.name.empty = le nom est vide

journal.cli.describe.pipeline.windows.name.forbidden.character = le nom contient un caractère interdit par { $windows }

journal.cli.describe.pipeline.windows.name.reserved.device = le nom est réservé par { $windows }

journal.cli.describe.pipeline.windows.name.root.or.prefix = le nom doit contenir un seul composant relatif

journal.cli.describe.pipeline.windows.name.separator = le nom contient un séparateur de chemin

journal.cli.describe.pipeline.windows.name.too.long = le nom dépasse { $length_limit } octets en { $encoding }

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = le nom se termine par un point ou une espace

journal.cli.describe.pipeline.windows.path.already.exists = le répertoire de niveau supérieur "{ $component }" du chemin de publication est apparu pendant la création seule

journal.cli.describe.pipeline.windows.path.classify.install.source = classement de la source d’installation : { $detail }

journal.cli.describe.pipeline.windows.path.component = un composant du chemin de publication n’est pas portable : { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = création d’un répertoire de niveau supérieur du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = le chemin de publication contient "." ou ".."

journal.cli.describe.pipeline.windows.path.drive.relative = le chemin de publication est relatif au lecteur

journal.cli.describe.pipeline.windows.path.empty = le chemin de publication est vide

journal.cli.describe.pipeline.windows.path.identity.changed = l’identité du chemin de publication a changé au niveau conservé { $level }

journal.cli.describe.pipeline.windows.path.identity.mismatch = l’identité du répertoire de niveau supérieur "{ $component }" du chemin de publication a changé entre sa création et sa réouverture

journal.cli.describe.pipeline.windows.path.interior.nul = le chemin de publication contient un { $nul } intérieur

journal.cli.describe.pipeline.windows.path.missing = le composant "{ $component }" du chemin de publication n’existe pas

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = le chemin de déplacement pour la publication ne désigne plus le dernier parent

journal.cli.describe.pipeline.windows.path.not.directory = le répertoire de niveau supérieur "{ $component }" du chemin de publication n’est pas un répertoire

journal.cli.describe.pipeline.windows.path.not.regular.file = le dernier élément "{ $component }" du chemin de publication n’est pas un fichier ordinaire

journal.cli.describe.pipeline.windows.path.open.install.source = ouverture de la source d’installation : { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = ouverture d’un répertoire de niveau supérieur du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = ouverture de l’ancrage du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = ouverture du chemin de déplacement pour la publication : { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = le chemin de publication dépasse la limite des chemins longs

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = lecture des attributs du chemin d’installation : { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = lecture de l’identité de la source d’installation : { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = lecture des attributs du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = lecture de l’identité du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = réouverture d’un répertoire de niveau supérieur du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = le répertoire de niveau supérieur "{ $component }" du chemin de publication est un point d’analyse

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = résolution du répertoire courant du chemin de publication : { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = revalidation de la source d’installation après son classement : { $detail }

journal.cli.describe.pipeline.windows.path.root.only = le chemin de publication est une racine de lecteur sans destination

journal.cli.describe.pipeline.windows.path.rooted.without.drive = le chemin de publication part d’une racine sans indiquer de lecteur

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = le chemin de publication comporte un préfixe { $unc } ou de périphérique

journal.cli.describe.pipeline.windows.path.unstable = le chemin de publication ne possède aucun { $guid } de volume du { $manager } : { $detail }

journal.cli.describe.pipeline.withdraw = impossible de préparer le retrait { $ocr } de l’écran : { $detail }

journal.cli.describe.settings.finite = { $setting } doit être un nombre fini

journal.cli.describe.settings.importance = { $setting } doit valoir { $ignore }, { $low }, { $normal } ou { $high }

journal.cli.describe.settings.object = { $setting } doit être un objet

journal.cli.describe.settings.string = { $setting } doit être une chaîne de caractères

journal.cli.describe.settings.strings = { $setting } doit être un tableau de chaînes de caractères

journal.cli.describe.settings.uint = { $setting } doit être un entier non signé de 32 bits

journal.cli.describe.stored.error.empty = Réponse Markdown vide pour { $category }

journal.cli.describe.stored.error.incomplete = L’extraction n’a jamais abouti

journal.cli.describe.stored.error.invalid = Réponse { $format } non valide

journal.cli.describe.stored.error.invalid.category = Réponse { $format } non valide pour { $category } : { $error }

journal.cli.describe.stored.error.resize = échec du redimensionnement de l’image pour l’extraction

journal.cli.describe.stored.error.schema = Échec de la validation du schéma pour { $category }

journal.cli.describe.stored.error.schema.detail = Échec de la validation du schéma pour { $category } : { $errors }

journal.cli.describe.stored.error.truncated = Réponse Markdown tronquée pour { $category }

journal.cli.describe.stored.note.bounded = [{ $mark } : sortie de l’extraction limitée avant l’écriture dans le journal, longueur anormale corrigée ou tronquée]

journal.cli.describe.stored.note.ocr = texte reconnu sur tes écrans. il peut contenir des erreurs de reconnaissance. il dit ce qui était visible, pas ce que tu as lu, saisi ou fait. le masquage des mots de passe et autres secrets se fait au mieux ; ce que tu exclus des descriptions d’écran n’est pas retiré de ce texte.

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command } : erreur : argument inconnu : { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command } : erreur : le traitement rétroactif des données de visage exige { $arguments }

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command } : erreur : le budget de traitement rétroactif des données de visage est hors limites

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command } : erreur : le traitement rétroactif des données de visage est réservé aux journaux sur ordinateur

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command } : erreur : { $describe_flag } a été fourni plusieurs fois

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command } : erreur : un seul chemin de vidéo est autorisé

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments requis : { $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command } : erreur : { $frames_only_flag } a été fourni plusieurs fois

journal.cli.describe.usage.help = utilisation : { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command } : erreur : { $help_flag } n’accepte aucun autre argument

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command } : erreur : { $jobs_flag } exige un entier strictement positif

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command } : erreur : { $jobs_flag } a été fourni plusieurs fois

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command } : erreur : { $journal_flag } exige un chemin

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command } : erreur : { $journal_flag } a été fourni plusieurs fois

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command } : erreur : indique soit { $frames_only_flag }, soit { $describe_flag }

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command } : erreur : { $redo_flag } exige { $describe_flag }

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command } : erreur : { $redo_flag } a été fourni plusieurs fois

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command } : erreur : { $category_registry_flag } n’accepte aucun autre argument

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command } : erreur : { $version_flag } n’accepte aucun autre argument

journal.cli.grab.alternatives.days = Jours disponibles (les 5 plus proches) :

journal.cli.grab.alternatives.screens = Écrans disponibles dans { $day }/{ $stream }/{ $segment } :

journal.cli.grab.alternatives.segments = Segments disponibles dans { $day }/{ $stream } :

journal.cli.grab.alternatives.streams = Flux de données disponibles dans { $day } :

journal.cli.grab.error.captured.not.analyzed = l’écran { $screen } dans { $segment } a de la vidéo, mais aucune analyse

journal.cli.grab.error.day.not.found = jour { $day } introuvable

journal.cli.grab.error.decode.failed.ids = échec du décodage des identifiants d’image : { $ids }

journal.cli.grab.error.decode.invalid.rgb = échec du décodage de la vidéo : image RGB non valide

journal.cli.grab.error.decode.no.video = échec du décodage de la vidéo : aucun flux vidéo

journal.cli.grab.error.decode.video = échec du décodage de la vidéo : { $error }

journal.cli.grab.error.decoder.init = échec de l’initialisation du décodeur vidéo : { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } exige { $out_flag }

journal.cli.grab.error.frame.id.positive = les identifiants d’image doivent être des entiers strictement positifs. valeur reçue : "{ $token }"

journal.cli.grab.error.frame.id.unique = les identifiants d’image doivent être uniques : { $frame_id }

journal.cli.grab.error.frame.not.found = identifiant d’image { $frame_id } introuvable dans { $screen } pour { $segment }

journal.cli.grab.error.invalid.frame.id = identifiant d’image non valide

journal.cli.grab.error.invalid.level4 = données du niveau 4 non valides

journal.cli.grab.error.invalid.level5a = données du niveau 5a non valides

journal.cli.grab.error.invalid.render.payload = données de rendu non valides

journal.cli.grab.error.invalid.segment.key = le segment { $segment } n’est pas une clé { $format } valide

journal.cli.grab.error.io = impossible d’accéder à { $path } : { $error }

journal.cli.grab.error.legacy.schema = le fichier d’écran utilise un schéma antérieur à frame_id ; la sélection d’image est indisponible

journal.cli.grab.error.multiple.ids.require.out = plusieurs identifiants d’image exigent { $out_flag }

journal.cli.grab.error.out.exists = le chemin de sortie existe déjà (utilise { $force_flag }) : { $paths }

journal.cli.grab.error.out.extension = { $out_flag } doit se terminer par { $extensions }

journal.cli.grab.error.out.filename = le chemin de sortie n’a pas de nom de fichier valide

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } exige day stream segment screen et frame-id

journal.cli.grab.error.save.image = échec de l’enregistrement de l’image : { $error }

journal.cli.grab.error.screen.not.found = écran { $screen } introuvable dans { $day }/{ $stream }/{ $segment }

journal.cli.grab.error.segment.not.found = segment { $segment } introuvable dans { $day }/{ $stream }
journal.cli.grab.error.segment.two.folders = le segment { $segment } a deux dossiers dans { $day }, et les deux contiennent des écrans. grab ne peut pas savoir lequel tu veux, alors ouvres-en un directement :

journal.cli.grab.error.stream.not.found = flux de données { $stream } introuvable dans { $day }

journal.cli.grab.error.timestamp.finite = l’horodatage doit être un nombre fini

journal.cli.grab.error.timestamp.invalid = horodatage non valide

journal.cli.grab.error.timestamp.range = horodatage hors limites

journal.cli.grab.error.too.many.tokens = grab accepte au plus 5 arguments positionnels : day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = niveau de sortie non pris en charge

journal.cli.grab.error.unsupported.level.named = niveau de sortie non pris en charge : { $level }

journal.cli.grab.error.video.missing = vidéo brute introuvable pour l’écran { $screen } dans { $segment }

journal.cli.grab.error.video.missing.with.reason = { $reason } ; les métadonnées restent accessibles avec : { $command }

journal.cli.grab.frame.note.error = erreur : { $text }

journal.cli.grab.header.abs.time = heure absolue

journal.cli.grab.header.connector = connecteur

journal.cli.grab.header.day = jour

journal.cli.grab.header.end = fin

journal.cli.grab.header.frame.id = identifiant d’image

journal.cli.grab.header.frames.analyzed = images analysées

journal.cli.grab.header.notes = notes

journal.cli.grab.header.position = position

journal.cli.grab.header.primary = principal

journal.cli.grab.header.screen = écran

journal.cli.grab.header.screens = écrans

journal.cli.grab.header.segment = segment

journal.cli.grab.header.segments = segments

journal.cli.grab.header.start = début

journal.cli.grab.header.status = état

journal.cli.grab.header.stream = flux de données

journal.cli.grab.header.streams = flux de données

journal.cli.grab.header.timestamp = horodatage

journal.cli.grab.level4.empty = Aucune image admissible dans l’analyse de cet écran.

journal.cli.grab.level4.footer = examiner :            { $inspect_command }{ $line_break }enregistrer une :     { $save_one_command }{ $line_break }enregistrer par lot : { $save_many_command }{ $line_break }{ $line_break }fonctionnement de l’extraction :{ $line_break }  pour enregistrer des images, grab décode la vidéo depuis le début jusqu’à la{ $line_break }  frame_id la plus élevée demandée. enregistrer 7,12,23 d’un coup décode autant{ $line_break }  d’images que 23 seul. demande ensemble les images d’un même écran.{ $line_break }  utilise un nom de fichier image pour PATH, même pour plusieurs images.

journal.cli.grab.level4.legacy = 0 image analysée : le fichier utilise un schéma antérieur à frame_id

journal.cli.grab.level4.missing.video = Enregistrement indisponible : { $reason }.{ $line_break }Les métadonnées ci-dessus restent lisibles.{ $line_break }{ $line_break }Examiner : { $command }

journal.cli.grab.level5a.footer = Enregistrer : { $save_command }{ $line_break }Par lot : { $batch_command }

journal.cli.grab.level5a.frame = Image : { $value }

journal.cli.grab.level5a.jsonl = JSONL : { $value }

journal.cli.grab.level5a.notes = Notes : { $value }

journal.cli.grab.level5a.screen = Écran : { $value }

journal.cli.grab.level5a.time = Heure : { $value }

journal.cli.grab.level5a.video = Vidéo : { $value }

journal.cli.grab.missing.reason.offload = tu as supprimé la vidéo d’origine après sa copie dans ta sauvegarde

journal.cli.grab.missing.reason.owner = tu as supprimé la vidéo d’origine

journal.cli.grab.missing.reason.policy = tu as supprimé la vidéo d’origine après son marquage par tes paramètres de conservation

journal.cli.grab.missing.reason.trash = la vidéo d’origine est dans la corbeille. tu peux la récupérer dans les paramètres

journal.cli.grab.missing.reason.unknown = la vidéo d’origine n’est plus dans ton journal

journal.cli.grab.next = Suite : { $command }

journal.cli.grab.saved = { $path } enregistré

journal.cli.grab.status.analyzed = analysé

journal.cli.grab.status.captured = vidéo enregistrée, aucune analyse disponible

journal.cli.grab.status.missing.offload = analysé ; tu as supprimé la vidéo d’origine après sa copie dans ta sauvegarde

journal.cli.grab.status.missing.owner = analysé ; tu as supprimé la vidéo d’origine

journal.cli.grab.status.missing.policy = analysé ; tu as supprimé la vidéo d’origine après son marquage par tes paramètres de conservation

journal.cli.grab.status.missing.trash = analysé ; la vidéo d’origine est dans la corbeille

journal.cli.grab.status.missing.unknown = analysé ; la vidéo d’origine n’est plus dans ton journal

journal.cli.maintenance.backup.erase = effacement dans la sauvegarde : { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = effacement dans la sauvegarde : erreur { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = effacement dans la sauvegarde : { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = sauvegarde : erreur { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = sauvegarde : erreur { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = sauvegarde : ok { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = sauvegarde : aucune exécution, car la sauvegarde est en pause. exécute `{ $resume }` pour la relancer.

journal.cli.maintenance.backup.prune.error = élagage de la sauvegarde : erreur { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = élagage de la sauvegarde : erreur { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = élagage de la sauvegarde : ok

journal.cli.maintenance.backup.prune.paused = élagage de la sauvegarde : aucune exécution, car la sauvegarde est en pause. exécute `{ $resume }` pour la relancer.

journal.cli.maintenance.backup.prune.skipped = élagage de la sauvegarde : ignoré

journal.cli.maintenance.backup.skipped = sauvegarde : ignorée


journal.cli.maintenance.backup.unavailable = les services de maintenance de la sauvegarde sont indisponibles.

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id } : erreur : arguments inconnus : { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id } : erreur : arguments inconnus : { $args }

journal.cli.maintenance.backup.verify.error = vérification de la sauvegarde : erreur { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = vérification de la sauvegarde : erreur { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = vérification de la sauvegarde : ok { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = vérification de la sauvegarde : aucune exécution, car la sauvegarde est en pause. exécute `{ $resume }` pour la relancer.

journal.cli.maintenance.backup.verify.skipped = vérification de la sauvegarde : ignorée

journal.cli.maintenance.description.backup.erase = supprimer aussi de tes sauvegardes ce que tu as effacé, si tu l’as choisi.

journal.cli.maintenance.description.backup.offload = libérer, après la sauvegarde, l’espace occupé par les médias bruts vérifiés.

journal.cli.maintenance.description.backup.prune = appliquer la politique de conservation de la sauvegarde chiffrée.

journal.cli.maintenance.description.backup.run = exécuter la sauvegarde chiffrée.

journal.cli.maintenance.description.backup.verify = vérifier la sauvegarde chiffrée en la relisant.

journal.cli.maintenance.description.faces.backfill = actualiser les suggestions de photos de profil à partir des réunions, passées comprises.

journal.cli.maintenance.description.health.mark.raw = lister les médias d’origine prêts à être supprimés.

journal.cli.maintenance.description.health.prune.logs = élaguer les anciens logs d’exploitation.

journal.cli.maintenance.description.retention.owner.voice.originals = terminer la suppression de l’audio d’origine des enregistrements récents traités avec l’option "exclure les autres voix" activée.

journal.cli.maintenance.description.speakers.backfill.labels = nommer les personnes qui parlent, sans le modèle, dans l’audio dont les voix ne sont pas encore identifiées.

journal.cli.maintenance.description.speakers.backfill.pool = mettre à jour la liste des voix à partir de l’audio déjà transcrit, puis rechercher ta voix.

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = trouver, pour la vue suggestions, les paires de voix qui pourraient être celles d’une même personne.

journal.cli.maintenance.description.speakers.consolidate.pool = fusionner les voix sans nom qui semblent être celles d’une même personne.

journal.cli.maintenance.description.speakers.discover.voices = Actualiser le cache de découverte des voix récurrentes.

journal.cli.maintenance.description.speakers.name.variants = Trouver des variantes de noms de personnes qui parlent pour les suggestions.

journal.cli.maintenance.description.trash.erase = terminer les étapes interrompues de la corbeille et effacer ce qui a atteint la fin du délai.

journal.cli.maintenance.face.generation = génération du traitement rétroactif des données de visage non admise

journal.cli.maintenance.face.log.cache = le cache d’analyse du traitement rétroactif des données de visage n’a pas été enregistré : { $detail }

journal.cli.maintenance.face.log.deferred = récupération de la participation des visages différée : { $detail }

journal.cli.maintenance.face.log.failed = échec du traitement rétroactif des données de visage : { $detail }

journal.cli.maintenance.face.priority = priorité de l’historique des visages indisponible : { $error }

journal.cli.maintenance.face.reconciliation = rapprochement des visages : { $error }

journal.cli.maintenance.health.config.days = { $field } doit être un entier strictement positif

journal.cli.maintenance.health.config.enabled = { $field } doit être un booléen

journal.cli.maintenance.health.keep = { $routine } : tes paramètres de conservation gardent tous les médias d’origine.

journal.cli.maintenance.health.mark.entry = { $indent }{ $id } : { $reason }

journal.cli.maintenance.health.mark.refused = { $routine } : impossible de lister certains éléments :

journal.cli.maintenance.health.mark.summary = { $routine } : nouveaux éléments : { $new }.{ $line_break }  total actuel : { $total }.

journal.cli.maintenance.health.mark.unavailable = { $routine } : impossible de constituer la liste : { $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command } : erreur : argument { $flag } : valeur entière non valide : "{ $value }"

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command } : erreur : l’argument { $flag } attend une valeur

journal.cli.maintenance.health.prune.args.positive = { $routine } : { $flag } doit être un entier strictement positif

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command } : erreur : arguments inconnus : { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $indent }{ $class } : { $files } fichier, { $dirs } répertoire de cache, { $bytes }
        [many] { $indent }{ $class } : { $files } fichier, { $dirs } de répertoires de cache, { $bytes }
       *[other] { $indent }{ $class } : { $files } fichier, { $dirs } répertoires de cache, { $bytes }
    }
    [many] { $dirs_quantity ->
        [one] { $indent }{ $class } : { $files } de fichiers, { $dirs } répertoire de cache, { $bytes }
        [many] { $indent }{ $class } : { $files } de fichiers, { $dirs } de répertoires de cache, { $bytes }
       *[other] { $indent }{ $class } : { $files } de fichiers, { $dirs } répertoires de cache, { $bytes }
    }
   *[other] { $dirs_quantity ->
        [one] { $indent }{ $class } : { $files } fichiers, { $dirs } répertoire de cache, { $bytes }
        [many] { $indent }{ $class } : { $files } fichiers, { $dirs } de répertoires de cache, { $bytes }
       *[other] { $indent }{ $class } : { $files } fichiers, { $dirs } répertoires de cache, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine } : désactivé

journal.cli.maintenance.health.prune.halted = { $routine } : { $message }

journal.cli.maintenance.health.prune.missing = le répertoire du journal est indisponible

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine } : élaguerait { $files } fichier de logs d’exploitation, { $dirs } répertoire de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine } : élaguerait { $files } fichier de logs d’exploitation, { $dirs } de répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine } : élaguerait { $files } fichier de logs d’exploitation, { $dirs } répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
    [many] { $dirs_quantity ->
        [one] { $routine } : élaguerait { $files } de fichiers de logs d’exploitation, { $dirs } répertoire de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine } : élaguerait { $files } de fichiers de logs d’exploitation, { $dirs } de répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine } : élaguerait { $files } de fichiers de logs d’exploitation, { $dirs } répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine } : élaguerait { $files } fichiers de logs d’exploitation, { $dirs } répertoire de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine } : élaguerait { $files } fichiers de logs d’exploitation, { $dirs } de répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine } : élaguerait { $files } fichiers de logs d’exploitation, { $dirs } répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = un log a été supprimé, mais sa mise à jour de recherche n’a pas pu être mise en file d’attente : { $error }

journal.cli.maintenance.health.prune.refused = { $routine } : impossible d’élaguer certains logs : { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine } : impossible d’élaguer certains logs : l’outil de conservation a refusé sans nommer d’élément.

journal.cli.maintenance.health.prune.result = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine } : élagage de { $files } fichier de logs d’exploitation, { $dirs } répertoire de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine } : élagage de { $files } fichier de logs d’exploitation, { $dirs } de répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine } : élagage de { $files } fichier de logs d’exploitation, { $dirs } répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
    [many] { $dirs_quantity ->
        [one] { $routine } : élagage de { $files } de fichiers de logs d’exploitation, { $dirs } répertoire de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine } : élagage de { $files } de fichiers de logs d’exploitation, { $dirs } de répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine } : élagage de { $files } de fichiers de logs d’exploitation, { $dirs } répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine } : élagage de { $files } fichiers de logs d’exploitation, { $dirs } répertoire de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine } : élagage de { $files } fichiers de logs d’exploitation, { $dirs } de répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine } : élagage de { $files } fichiers de logs d’exploitation, { $dirs } répertoires de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine } : impossible d’élaguer les logs : { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }erreur : impossible de déterminer la date de conservation de l’élément

journal.cli.maintenance.health.prune.unreadable = { $indent }erreur : { $detail }

journal.cli.maintenance.health.unavailable = les services de maintenance du journal sont indisponibles.

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id } : erreur : arguments inconnus : { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = Aucune tâche de maintenance trouvée.

journal.cli.maintenance.list.heading.description = DESCRIPTION

journal.cli.maintenance.list.heading.every = TOUS LES

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = DURÉE MAXIMALE

journal.cli.maintenance.list.heading.status = ÉTAT

journal.cli.maintenance.list.status.divergent = divergent

journal.cli.maintenance.list.status.missing = manquant

journal.cli.maintenance.list.status.nothere = sans objet

journal.cli.maintenance.list.status.synced = synchronisé

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments requis : { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments requis : { $argument }

journal.cli.maintenance.retention.import.owed = nettoyage de l’audio importé incomplet : { $error }

journal.cli.maintenance.retention.owed = nettoyage incomplet de l’audio d’origine lié à la voix du propriétaire : { $error }

journal.cli.maintenance.retention.summary = { $routine } : supprimés { $deleted }, supprimés sans trace { $deleted_unrecorded }, déjà absents { $gone }, restant à supprimer { $owed }, conservés définitivement { $refused }, sans preuve { $not_provable }, rien à supprimer { $not_owed }, ignorés car occupé { $skipped }, évènements illisibles { $unknown }

journal.cli.maintenance.retention.usage = usage: { $id } n’accepte aucun argument.

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
    [one] la tâche de maintenance { $id } n’est pas encore implémentée ({ $count } argument transmis).
    [many] la tâche de maintenance { $id } n’est pas encore implémentée ({ $count } d’arguments transmis).
   *[other] la tâche de maintenance { $id } n’est pas encore implémentée ({ $count } arguments transmis).
}

journal.cli.maintenance.routine.unknown = Tâche de maintenance inconnue : { $id }. Exécute `{ $command }` pour voir les tâches disponibles.

journal.cli.maintenance.schedule.error = erreur de lecture ou de mise à jour de { $path } : { $error }

journal.cli.maintenance.schedule.io = échec des entrées-sorties de planification : { $detail }

journal.cli.maintenance.schedule.malformed = configuration des tâches planifiées mal formée dans { $path }

journal.cli.maintenance.schedule.metadata = clés de métadonnées de planification inconnues : { $keys }

journal.cli.maintenance.schedule.shape = { $path } : la configuration des tâches planifiées doit être un objet JSON

journal.cli.maintenance.schedule.state.shape = l’état de la planification dans { $path } doit être un objet JSON

journal.cli.maintenance.speakers.discovery.helper = le programme auxiliaire de découverte des voix a échoué à l’étape { $stage } : { $reason }

journal.cli.maintenance.speakers.discovery.input = échec de la découverte des voix : { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = échec de la recherche de la voix du propriétaire : { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = échec de la consolidation des voix candidates : { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = échec de l’actualisation des paires de voix candidates : { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = échec de l’identification rétroactive des voix : { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = échec de l’actualisation des variantes de noms des personnes qui parlent : { $error }

journal.cli.maintenance.speakers.not.admitted = la génération de découverte des voix n’a pas été admise au début de la maintenance

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = ajoutés : { $count } : { $ids }

journal.cli.maintenance.sync.added.empty = ajoutés : 0

journal.cli.maintenance.sync.disabled = désactivés : { $count } : { $ids }

journal.cli.maintenance.sync.disabled.empty = désactivés : 0

journal.cli.maintenance.sync.divergent = divergents : { $count } : { $ids }

journal.cli.maintenance.sync.divergent.empty = divergents : 0

journal.cli.maintenance.sync.removed = retirés : { $count } : { $ids }

journal.cli.maintenance.sync.removed.empty = retirés : 0

journal.cli.maintenance.sync.synced = synchronisés : { $count } : { $ids }

journal.cli.maintenance.sync.synced.empty = synchronisés : 0

journal.cli.maintenance.sync.warning.disabled = AVERTISSEMENT : la tâche planifiée { $id } est désactivée ; elle reste désactivée

journal.cli.maintenance.sync.warning.divergent = AVERTISSEMENT : la tâche planifiée { $id } diffère ; elle reste inchangée

journal.cli.maintenance.trash.erased = corbeille : effacés { $erased }, terminés { $finished }, en attente { $waiting }, en échec { $failed }

journal.cli.maintenance.trash.error = corbeille : { $failure }

journal.cli.maintenance.trash.usage = usage: { $id } n’accepte aucun argument.

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments inconnus : arguments inattendus pour le rapprochement des visages

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments inconnus : { $arguments }

journal.cli.offload.guidance.changed.retry = la libération d’espace s’est arrêtée parce que ton journal a changé en cours d’opération. rien n’a été supprimé de cet ordinateur. relance l’opération.

journal.cli.offload.guidance.changed.review = la libération d’espace s’est arrêtée parce que ton journal a changé en cours d’opération. rien n’a été retiré de cet ordinateur. demande de l’aide pour ce problème.

journal.cli.offload.guidance.clock = impossible de confirmer l’horloge de l’opération.

journal.cli.offload.guidance.journal = impossible de confirmer le dossier de ton journal ; la libération d’espace s’est donc arrêtée. relance-la, et si elle s’arrête encore, demande de l’aide.

journal.cli.offload.guidance.platform = la libération d’espace est indisponible sur cette plateforme.

journal.cli.offload.guidance.start = la libération d’espace n’a pas démarré.

journal.cli.offload.guidance.tool = utilise la commande { $solstone } installée avec l’outil de sauvegarde fourni.

journal.cli.offload.guidance.unfinished = la libération d’espace s’est arrêtée avant la fin. elle ne retire aucun original tant que sa copie dans ta sauvegarde n’a pas été vérifiée. relance-la, et si elle s’arrête encore, demande de l’aide.

journal.cli.offload.stopped.archive.activity.busy = libération d’espace interrompue : une sauvegarde ou une restauration est déjà en cours.

journal.cli.offload.stopped.archive.activity.unavailable = libération d’espace interrompue : impossible de préparer la sauvegarde ou la restauration.

journal.cli.offload.stopped.archive.cancelled = libération d’espace interrompue : l’archivage a été annulé.

journal.cli.offload.stopped.archive.clock.changed = libération d’espace interrompue : l’horloge de l’archive a reculé.

journal.cli.offload.stopped.archive.configuration.changed = libération d’espace interrompue : la configuration de l’archive a changé.

journal.cli.offload.stopped.archive.configuration.unavailable = libération d’espace interrompue : impossible de lire la configuration de l’archive.

journal.cli.offload.stopped.archive.credentials.expired = libération d’espace interrompue : les identifiants de l’archive ont expiré.

journal.cli.offload.stopped.archive.deadline.exceeded = libération d’espace interrompue : le délai d’archivage est écoulé.

journal.cli.offload.stopped.archive.invalid.credential.expiry = libération d’espace interrompue : l’expiration des identifiants d’archive n’est pas valide.

journal.cli.offload.stopped.archive.invalid.selection = libération d’espace interrompue : les sources d’archive doivent être une sélection non vide de chemins absolus.

journal.cli.offload.stopped.archive.journal.identity.changed = libération d’espace interrompue : impossible de confirmer ton journal.

journal.cli.offload.stopped.archive.not.configured = libération d’espace interrompue : la sauvegarde d’archive n’est pas configurée.

journal.cli.offload.stopped.archive.repository.identity.changed = libération d’espace interrompue : la sauvegarde ne correspond plus.

journal.cli.offload.stopped.archive.repository.identity.invalid = libération d’espace interrompue : impossible d’identifier la sauvegarde.

journal.cli.offload.stopped.archive.snapshot.identity.invalid = libération d’espace interrompue : l’archive n’a pas renvoyé d’identité d’instantané complète.

journal.cli.offload.stopped.archive.source.unavailable = libération d’espace interrompue : impossible de confirmer les fichiers d’archive préparés.

journal.cli.offload.stopped.archive.tool.unavailable = libération d’espace interrompue : un outil d’archivage est indisponible.

journal.cli.offload.stopped.archive.unresolved.activity = libération d’espace interrompue : ton journal a encore une sauvegarde ou une restauration inachevée.

journal.cli.offload.stopped.creation = libération d’espace interrompue : la création des propositions n’a pas abouti.

journal.cli.offload.stopped.inputs.io = libération d’espace interrompue : impossible d’ouvrir ou de lire un fichier de ton journal.

journal.cli.offload.stopped.inputs.space = libération d’espace interrompue : espace libre insuffisant sur cet ordinateur ({ $available } disponibles, { $required } nécessaires).

journal.cli.offload.stopped.native.start = libération d’espace interrompue : lancement de l’archivage refusé (état { $status }).

journal.cli.offload.stopped.plan.incomplete = libération d’espace interrompue : la préparation des propositions n’a pas abouti.

journal.cli.offload.stopped.planning = libération d’espace interrompue : impossible de préparer les propositions.

journal.cli.offload.stopped.readback = libération d’espace interrompue : impossible de relire la copie depuis ta sauvegarde.

journal.cli.offload.stopped.readback.credentials.unavailable = libération d’espace interrompue : les identifiants de lecture de l’archive sont indisponibles.

journal.cli.offload.stopped.readback.incomplete.discovery = libération d’espace interrompue : le parcours de l’archive n’a pas couvert tous les nœuds.

journal.cli.offload.stopped.readback.invalid.selection = libération d’espace interrompue : le fichier d’archive sélectionné n’est pas valide.

journal.cli.offload.stopped.readback.native.failure = libération d’espace interrompue : impossible de préparer le fichier archivé.

journal.cli.offload.stopped.readback.not.configured = libération d’espace interrompue : la lecture des fichiers archivés n’est pas configurée.

journal.cli.offload.stopped.readback.snapshot.node.unavailable = libération d’espace interrompue : impossible de confirmer le fichier archivé.

journal.cli.offload.stopped.readback.target.root.changed = libération d’espace interrompue : impossible de préparer le fichier dans ton journal.

journal.cli.offload.stopped.readback.tool.changed = libération d’espace interrompue : l’outil d’archivage installé a changé. réessaie.

journal.cli.offload.stopped.readback.tool.failed = libération d’espace interrompue : la commande de lecture de l’archive a échoué.

journal.cli.offload.stopped.readback.tool.unavailable = libération d’espace interrompue : l’outil d’archivage installé est indisponible.

journal.cli.offload.stopped.readback.unsupported = libération d’espace interrompue : la lecture des fichiers archivés est indisponible sur cette plateforme.

journal.cli.offload.stopped.readback.unsupported.backend = libération d’espace interrompue : cette destination de sauvegarde ne prend pas en charge la lecture des archives.

journal.cli.offload.stopped.readback.unsupported.tool.version = libération d’espace interrompue : l’outil d’archivage installé a une version non prise en charge.

journal.cli.offload.stopped.record = libération d’espace interrompue : échec de l’enregistrement de la trace de l’opération.

journal.cli.offload.stopped.selection = libération d’espace interrompue : impossible de confirmer les enregistrements sélectionnés.

journal.cli.offload.stopped.temporary.copy = libération d’espace interrompue : échec de la création d’une copie temporaire.

journal.cli.offload.stopped.unfinished.work = libération d’espace interrompue : ton journal a encore des tâches inachevées.

journal.cli.reprocess.empty.range = aucune donnée pour les jours du { $day } au { $through }

journal.cli.reprocess.facet.classification = { $path } : classement de facette non valide

journal.cli.reprocess.facet.utf8 = facette hors { $encoding }

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }Demande de retraiter un jour passé du journal{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $day_column }Jour passé au format { $date_format }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }Fin de plage incluse au format { $date_format }{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }Demande de réessayer une étape de traitement quotidien en échec{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }Facette de cette unité, obligatoire si elle en a une{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }Force un nouveau traitement complet du jour en gardant les repères{ $line_break }                     (sans signaler le jour comme mis à jour){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }Signale les nouvelles données brutes du jour pour le remettre en file{ $line_break }                     de traitement quotidien, puis demande de vider la file{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }Liste les sorties quotidiennes attendues et leurs motifs sur le jour{ $line_break }                     ou la plage, sans soumettre de traitement{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }Avec { $owed_flag }, détaille chaque jour : ses repères, sa couverture,{ $line_break }                     le nombre de sorties quotidiennes produites et le nombre{ $line_break }                     encore attendu, par cause{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }Active la sortie détaillée{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }Active les logs de débogage

journal.cli.reprocess.input.day = jour non valide : { $day }

journal.cli.reprocess.intent.busy = un autre processus d’exécution détient le jour demandé

journal.cli.reprocess.intent.invalid.day = jour de traitement non valide

journal.cli.reprocess.intent.uncertain = la publication de l’intention de traitement est incertaine : { $outcome }

journal.cli.reprocess.intent.unrecognized = intention de traitement inconnue

journal.cli.reprocess.native.arguments = échec de { $binary } natif { $verb } : les arguments ne sont pas en { $encoding } valide

journal.cli.reprocess.no.data = aucune donnée pour le jour { $day }

journal.cli.reprocess.no.engine = aucun modèle n’a encore été choisi. choisis-en un dans réflexion, puis réessaie

journal.cli.reprocess.owed.internal = { $flag } produit seulement un rapport ; utilise { $function }

journal.cli.reprocess.owed.only = { $owed_flag } produit seulement un rapport ; aucune demande n’a été soumise

journal.cli.reprocess.owed.summary = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } sortie due sur { $days } jour passé ; { $unreadable } jour illisible
            [many] { $owed } sortie due sur { $days } jour passé ; { $unreadable } de jours illisibles
           *[other] { $owed } sortie due sur { $days } jour passé ; { $unreadable } jours illisibles
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } sortie due sur { $days } de jours passés ; { $unreadable } jour illisible
            [many] { $owed } sortie due sur { $days } de jours passés ; { $unreadable } de jours illisibles
           *[other] { $owed } sortie due sur { $days } de jours passés ; { $unreadable } jours illisibles
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } sortie due sur { $days } jours passés ; { $unreadable } jour illisible
            [many] { $owed } sortie due sur { $days } jours passés ; { $unreadable } de jours illisibles
           *[other] { $owed } sortie due sur { $days } jours passés ; { $unreadable } jours illisibles
        }
    }
    [many] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } de sorties dues sur { $days } jour passé ; { $unreadable } jour illisible
            [many] { $owed } de sorties dues sur { $days } jour passé ; { $unreadable } de jours illisibles
           *[other] { $owed } de sorties dues sur { $days } jour passé ; { $unreadable } jours illisibles
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } de sorties dues sur { $days } de jours passés ; { $unreadable } jour illisible
            [many] { $owed } de sorties dues sur { $days } de jours passés ; { $unreadable } de jours illisibles
           *[other] { $owed } de sorties dues sur { $days } de jours passés ; { $unreadable } jours illisibles
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } de sorties dues sur { $days } jours passés ; { $unreadable } jour illisible
            [many] { $owed } de sorties dues sur { $days } jours passés ; { $unreadable } de jours illisibles
           *[other] { $owed } de sorties dues sur { $days } jours passés ; { $unreadable } jours illisibles
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } sorties dues sur { $days } jour passé ; { $unreadable } jour illisible
            [many] { $owed } sorties dues sur { $days } jour passé ; { $unreadable } de jours illisibles
           *[other] { $owed } sorties dues sur { $days } jour passé ; { $unreadable } jours illisibles
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } sorties dues sur { $days } de jours passés ; { $unreadable } jour illisible
            [many] { $owed } sorties dues sur { $days } de jours passés ; { $unreadable } de jours illisibles
           *[other] { $owed } sorties dues sur { $days } de jours passés ; { $unreadable } jours illisibles
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } sorties dues sur { $days } jours passés ; { $unreadable } jour illisible
            [many] { $owed } sorties dues sur { $days } jours passés ; { $unreadable } de jours illisibles
           *[other] { $owed } sorties dues sur { $days } jours passés ; { $unreadable } jours illisibles
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } sortie due sur { $days } jour passé : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } sortie due sur { $days } jour passé : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } sortie due sur { $days } jour passé : { $summary } ; { $unreadable } jours illisibles
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } sortie due sur { $days } de jours passés : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } sortie due sur { $days } de jours passés : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } sortie due sur { $days } de jours passés : { $summary } ; { $unreadable } jours illisibles
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } sortie due sur { $days } jours passés : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } sortie due sur { $days } jours passés : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } sortie due sur { $days } jours passés : { $summary } ; { $unreadable } jours illisibles
        }
    }
    [many] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } de sorties dues sur { $days } jour passé : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } de sorties dues sur { $days } jour passé : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } de sorties dues sur { $days } jour passé : { $summary } ; { $unreadable } jours illisibles
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } de sorties dues sur { $days } de jours passés : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } de sorties dues sur { $days } de jours passés : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } de sorties dues sur { $days } de jours passés : { $summary } ; { $unreadable } jours illisibles
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } de sorties dues sur { $days } jours passés : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } de sorties dues sur { $days } jours passés : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } de sorties dues sur { $days } jours passés : { $summary } ; { $unreadable } jours illisibles
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } sorties dues sur { $days } jour passé : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } sorties dues sur { $days } jour passé : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } sorties dues sur { $days } jour passé : { $summary } ; { $unreadable } jours illisibles
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } sorties dues sur { $days } de jours passés : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } sorties dues sur { $days } de jours passés : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } sorties dues sur { $days } de jours passés : { $summary } ; { $unreadable } jours illisibles
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } sorties dues sur { $days } jours passés : { $summary } ; { $unreadable } jour illisible
            [many] { $owed } sorties dues sur { $days } jours passés : { $summary } ; { $unreadable } de jours illisibles
           *[other] { $owed } sorties dues sur { $days } jours passés : { $summary } ; { $unreadable } jours illisibles
        }
    }
}

journal.cli.reprocess.past.only = reprocess traite seulement les jours passés (impossible de retraiter aujourd’hui ou un jour futur)

journal.cli.reprocess.path.utf8 = chemin source hors { $encoding }

journal.cli.reprocess.range.plan = { $days_quantity ->
    [one] { $segments_quantity ->
        [one] plan de retraitement complet :{ $break }Mise en file de { $days } jour avec des données ({ $segments } segment). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ce jour peut prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
        [many] plan de retraitement complet :{ $break }Mise en file de { $days } jour avec des données ({ $segments } de segments). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ce jour peut prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
       *[other] plan de retraitement complet :{ $break }Mise en file de { $days } jour avec des données ({ $segments } segments). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ce jour peut prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
    }
    [many] { $segments_quantity ->
        [one] plan de retraitement complet :{ $break }Mise en file de { $days } de jours avec des données ({ $segments } segment). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ces jours peuvent prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
        [many] plan de retraitement complet :{ $break }Mise en file de { $days } de jours avec des données ({ $segments } de segments). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ces jours peuvent prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
       *[other] plan de retraitement complet :{ $break }Mise en file de { $days } de jours avec des données ({ $segments } segments). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ces jours peuvent prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
    }
   *[other] { $segments_quantity ->
        [one] plan de retraitement complet :{ $break }Mise en file de { $days } jours avec des données ({ $segments } segment). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ces jours peuvent prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
        [many] plan de retraitement complet :{ $break }Mise en file de { $days } jours avec des données ({ $segments } de segments). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ces jours peuvent prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
       *[other] plan de retraitement complet :{ $break }Mise en file de { $days } jours avec des données ({ $segments } segments). La progression sera visible dans { $top } ou { $health }. Les demandes survivent au redémarrage du superviseur. Si le retraitement complet d’un jour ne peut pas aboutir, il se termine en retraitement ordinaire.{ $break }Ces jours peuvent prendre des heures. Le travail d’aujourd’hui passe en priorité, entre les tâches.{ $break }relance avec { $yes } pour poursuivre
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
    [one] { $segments_quantity ->
        [one] demandes de retraitement complet enregistrées pour { $days } jour ({ $segments } segment){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
        [many] demandes de retraitement complet enregistrées pour { $days } jour ({ $segments } de segments){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
       *[other] demandes de retraitement complet enregistrées pour { $days } jour ({ $segments } segments){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
    }
    [many] { $segments_quantity ->
        [one] demandes de retraitement complet enregistrées pour { $days } de jours ({ $segments } segment){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
        [many] demandes de retraitement complet enregistrées pour { $days } de jours ({ $segments } de segments){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
       *[other] demandes de retraitement complet enregistrées pour { $days } de jours ({ $segments } segments){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
    }
   *[other] { $segments_quantity ->
        [one] demandes de retraitement complet enregistrées pour { $days } jours ({ $segments } segment){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
        [many] demandes de retraitement complet enregistrées pour { $days } jours ({ $segments } de segments){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
       *[other] demandes de retraitement complet enregistrées pour { $days } jours ({ $segments } segments){ $break }la progression est visible dans l’état. les tâches du jour passent en priorité
    }
}

journal.cli.reprocess.record.invalid = Enregistrement d’unité quotidienne mal formé : identité de l’unité non valide

journal.cli.reprocess.record.io = Erreur d’entrées-sorties : { $cause }

journal.cli.reprocess.record.mismatch = Enregistrement d’unité quotidienne mal formé : l’identité dans { $path } ne correspond pas. Valeur attendue : { $expected }, valeur trouvée : { $found }

journal.cli.reprocess.retry.accepted = cette sortie quotidienne est déjà acceptée

journal.cli.reprocess.retry.disabled = le talent quotidien n’est plus activé

journal.cli.reprocess.retry.invalid.day = jour de nouvelle tentative non valide

journal.cli.reprocess.retry.invalid.unit = unité à relancer non valide

journal.cli.reprocess.retry.missing = unité quotidienne manquante

journal.cli.reprocess.retry.missing.evidence = éléments de preuve retenus manquants

journal.cli.reprocess.retry.no.longer.held = l’unité n’est plus suspendue

journal.cli.reprocess.retry.not.daily = ce traitement n’est pas quotidien

journal.cli.reprocess.retry.state = impossible de relancer cette unité quotidienne avant de résoudre son état actuel

journal.cli.reprocess.schedule.lookback = la fenêtre de rétrospection de la tâche quotidienne est hors de { $range }

journal.cli.reprocess.schema.missing = le chemin du prompt de schéma est absent

journal.cli.reprocess.schema.name = le schéma doit être un nom de fichier

journal.cli.reprocess.shape.invalid = structure non valide pour { $path }

journal.cli.reprocess.shape.object = le fichier annexe de structure n’est pas un objet

journal.cli.reprocess.shape.written = structure de la source écrite non valide : { $path }

journal.cli.reprocess.source.json.object = { $path } n’est pas un objet { $encoding }

journal.cli.reprocess.source.line.error = { $path } ligne { $line } : { $error }

journal.cli.reprocess.source.line.object = { $path } ligne { $line } n’est pas un objet

journal.cli.reprocess.source.symlink = la source quotidienne est un lien symbolique : { $path }

journal.cli.reprocess.source.utf8 = chemin de la source quotidienne hors { $encoding }

journal.cli.reprocess.submitted.from.scratch = retraitement (from-scratch) soumis pour { $day }

journal.cli.reprocess.submitted.mark.updated = retraitement (mark-updated) soumis pour { $day }

journal.cli.reprocess.submitted.process.now = retraitement (process-now) soumis pour { $day }

journal.cli.reprocess.talent.overrides = échec de la lecture des remplacements de talent depuis { $path }

journal.cli.reprocess.template.utf8 = nom de gabarit hors { $encoding }

journal.cli.reprocess.through.order = { $through_flag } doit indiquer le jour de début ou un jour ultérieur

journal.cli.reprocess.through.required = { $through_flag } exige { $from_scratch_flag }

journal.cli.reprocess.unit.failed = échec du retraitement de l’unité : { $error }

journal.cli.reprocess.unit.saved = demande de nouvelle tentative enregistrée pour { $unit } le { $day }

journal.cli.reprocess.unreadable = { $day }  (illisible : { $error })

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command } : erreur : l’argument { $option } est incompatible avec { $previous }

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command } : erreur : arguments requis : { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command } : erreur : l’argument { $option } attend une valeur

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command } : erreur : l’argument { $option } exige { $required }

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command } : erreur : arguments inconnus : { $arguments }

journal.cli.reprocess.waiting = demande enregistrée ; démarre le service en arrière-plan avec { $start_command } pour la traiter

journal.cli.retention.proposal.eligible = admissibilité selon la politique : Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = admissibilité selon la politique : KeptForever

journal.cli.retention.proposal.no.anchor = admissibilité selon la politique : AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = la suppression a échoué avant l’enregistrement d’une proposition

journal.cli.retention.proposal.young = admissibilité selon la politique : TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = impossible de vérifier ton journal. la suppression s’est arrêtée

journal.cli.retention.recovery.activity.busy = ton journal exécute une autre tâche

journal.cli.retention.recovery.activity.hold = une autre opération du journal demande ton attention avant que cette suppression puisse continuer

journal.cli.retention.recovery.activity.reserved = cet emplacement est réservé à une opération du journal et ne peut pas être supprimé

journal.cli.retention.recovery.path.directory = un dossier se trouve à la place de l’enregistrement attendu

journal.cli.retention.recovery.path.invalid = l’emplacement ne désigne aucun fichier dans ton journal

journal.cli.retention.recovery.path.outside = ce chemin est en dehors de ton journal et n’a pas été modifié

journal.cli.retention.recovery.path.permission = impossible de lire ou de supprimer le fichier. c’est généralement un problème d’autorisation

journal.cli.retention.recovery.path.unavailable = impossible de supprimer le fichier ; le journal n’a pas été modifié

journal.cli.retention.recovery.record.prepare = impossible de préparer la trace de cette suppression

journal.cli.retention.recovery.record.write = impossible d’écrire la trace de cette suppression

journal.cli.retention.recovery.segment.busy = un autre processus travaille sur ce segment

journal.cli.retention.recovery.segment.gone = ce segment a déjà été supprimé

journal.cli.retention.recovery.segment.live.occupied = de nouvelles données ont été écrites à l’ancien emplacement de ce segment. le segment a été laissé de côté sans être écrasé

journal.cli.retention.recovery.segment.missing = ton journal ne contient pas ce segment

journal.cli.retention.recovery.segment.staged = la suppression de ce segment est en cours. il reste à part et n’apparaît pas avec les autres segments avant la fin de la suppression

journal.cli.retention.recovery.segment.unconfirmed = impossible de confirmer la disparition, donc ce n’est pas signalé comme supprimé

journal.cli.retention.recovery.segment.unfinished = une suppression précédente de ce segment n’a pas abouti. examine-la avant de réessayer

journal.cli.retention.removal.uncertain = impossible de terminer ou de confirmer la suppression. une récupération est nécessaire.

journal.cli.schedule.cell.disabled = désactivé

journal.cli.schedule.cell.invalid = non valide

journal.cli.schedule.cell.midnight = minuit

journal.cli.schedule.cell.never = jamais

journal.cli.schedule.cell.now = maintenant

journal.cli.schedule.config = Configuration : { $path }

journal.cli.schedule.empty = Aucune tâche planifiée configurée.{ $line_break }{ $line_break }Ajoute des tâches planifiées dans : { $path }

journal.cli.schedule.error.cmd.invalid = la tâche planifiée "{ $name }" contient un champ cmd non valide

journal.cli.schedule.error.config.malformed = la configuration des tâches planifiées dans { $path } est mal formée

journal.cli.schedule.error.config.not.object = la configuration des tâches planifiées dans { $path } doit être un objet JSON

journal.cli.schedule.error.config.unreadable = la configuration des tâches planifiées dans { $path } est illisible

journal.cli.schedule.error.entry.invalid = la tâche planifiée "{ $name }" n’est pas une entrée valide

journal.cli.schedule.error.state.malformed = l’état du planificateur dans { $path } est mal formé

journal.cli.schedule.error.state.not.object = l’état du planificateur dans { $path } doit être un objet JSON

journal.cli.schedule.error.state.unreadable = l’état du planificateur dans { $path } est illisible

journal.cli.schedule.header.cmd = COMMANDE

journal.cli.schedule.header.every = FRÉQUENCE

journal.cli.schedule.header.last.run = DERNIÈRE EXÉCUTION

journal.cli.schedule.header.name = NOM

journal.cli.schedule.header.next.due = PROCHAINE EXÉCUTION

journal.cli.schedule.tag.disabled = [désactivé]

journal.cli.schedule.weekly.friday = vendredi { $time }

journal.cli.schedule.weekly.monday = lundi { $time }

journal.cli.schedule.weekly.saturday = samedi { $time }

journal.cli.schedule.weekly.sunday = dimanche { $time }

journal.cli.schedule.weekly.thursday = jeudi { $time }

journal.cli.schedule.weekly.tuesday = mardi { $time }

journal.cli.schedule.weekly.wednesday = mercredi { $time }

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments requis : { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments inconnus : { $arguments }

journal.cli.segment.check.backward = chaîne vers l’arrière

journal.cli.segment.check.chain.no.day = { $prev_segment_key } renseigné sans { $prev_day_key }

journal.cli.segment.check.chain.no.successor = segment suivant introuvable, et ce n’est pas la fin du flux

journal.cli.segment.check.chain.previous = segment précédent trouvé

journal.cli.segment.check.chain.start = aucun segment précédent

journal.cli.segment.check.chain.tail = fin du flux

journal.cli.segment.check.content.empty = aucun fichier { $audio_file }, { $screen_file } ou { $browser_files }

journal.cli.segment.check.content.present = fichiers de contenu présents

journal.cli.segment.check.directory.absent = répertoire du segment absent

journal.cli.segment.check.directory.exists = le répertoire existe

journal.cli.segment.check.directory.missing = répertoire absent

journal.cli.segment.check.forward = chaîne vers l’avant

journal.cli.segment.check.index = présence dans l’index

journal.cli.segment.check.index.absent = index du journal indisponible

journal.cli.segment.check.index.error = erreur de l’index du journal : { $error } (exécute : { $index_command })

journal.cli.segment.check.index.missing = segment non indexé

journal.cli.segment.check.index.present = segment indexé

journal.cli.segment.check.marker.exists = { $stream_file } existe

journal.cli.segment.check.marker.invalid = { $stream_file } n’est pas du { $json_format } valide

journal.cli.segment.check.marker.missing = { $stream_file } absent

journal.cli.segment.check.marker.no.stream = il manque le champ stream dans { $stream_file }

journal.cli.segment.check.marker.valid = { $stream_file } valide

journal.cli.segment.check.next = segment suivant { $path }

journal.cli.segment.check.previous.missing = segment précédent { $path } absent

journal.cli.segment.day.empty = Aucun segment trouvé pour { $day }

journal.cli.segment.guard.activity = une autre opération du journal demande ton attention avant que cette modification puisse continuer

journal.cli.segment.guard.binding = impossible de vérifier le journal. cette modification est en attente

journal.cli.segment.guard.reserved = cet emplacement est réservé à une opération du journal et ne peut pas être modifié

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }arguments positionnels :{ $break }{ $option_3 }Chemin du segment : { $example_path } (par exemple{ $break }{ $syntax_line_4 }{ $break }{ $break }options :{ $break }{ $option_7 }afficher cette aide et quitter{ $break }{ $option_8 }Produire du { $json_format }

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }arguments positionnels :{ $break }{ $option_5 }Jour au format { $day_format }{ $break }{ $break }options :{ $break }{ $option_8 }afficher cette aide et quitter{ $break }{ $option_9 }Limiter à un flux de données{ $break }{ $option_10 }Produire du { $json_format }

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }arguments positionnels :{ $break }{ $option_6 }Chemin du segment : { $example_path } (par exemple{ $break }{ $syntax_line_7 }{ $break }{ $break }options :{ $break }{ $option_10 }afficher cette aide et quitter{ $break }{ $option_11 }Jour de destination ({ $day_format }){ $break }{ $option_12 }Nouvelle heure ({ $time_format }), en conservant la durée d’origine{ $break }{ $option_13 }Afficher le plan sans apporter de modifications{ $break }{ $option_14 }Afficher la progression détaillée

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }Examiner et gérer les segments du journal{ $break }{ $break }arguments positionnels :{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }Lister les segments d’un jour{ $break }{ $option_7 }Afficher les métadonnées du segment{ $break }{ $option_8 }Vérifier l’intégrité du segment{ $break }{ $option_9 }Déplacer le segment vers un autre jour ou une autre heure{ $break }{ $break }options :{ $break }{ $option_12 }afficher cette aide et quitter{ $break }{ $option_13 }Activer la sortie détaillée{ $break }{ $option_14 }Activer les logs de débogage

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }arguments positionnels :{ $break }{ $option_4 }Chemin du segment : { $example_path }{ $break }{ $break }options :{ $break }{ $option_7 }afficher cette aide et quitter{ $break }{ $option_8 }Vérifier tous les segments d’un jour{ $break }{ $option_9 }Produire du { $json_format }

journal.cli.segment.identity.default = liste des segments refusée : le répertoire du flux nommé "{ $default_stream }" ne peut pas servir d’identifiant d’enregistrement : { $path }

journal.cli.segment.identity.duplicate = liste des segments refusée : plusieurs segments du flux { $stream } ont la même clé { $key }

journal.cli.segment.identity.encoding = liste des segments refusée : le chemin du segment ne peut pas être représenté en { $encoding } : { $path }

journal.cli.segment.identity.refused = liste des segments refusée : { $detail }

journal.cli.segment.inspect.chain = Chaîne :

journal.cli.segment.inspect.events = { $quantity ->
    [one] Évènements : { $entries } entrée
    [many] Évènements : { $entries } d’entrées
   *[other] Évènements : { $entries } entrées
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
    [one] Évènements : { $entries } entrée ({ $tracts })
    [many] Évènements : { $entries } d’entrées ({ $tracts })
   *[other] Évènements : { $entries } entrées ({ $tracts })
}

journal.cli.segment.inspect.files = Fichiers ({ $count }) :

journal.cli.segment.inspect.index.error = Index : erreur ({ $error }) - exécute : { $index_command }

journal.cli.segment.inspect.index.missing = Index : non indexé

journal.cli.segment.inspect.index.unavailable = Index : indisponible

journal.cli.segment.inspect.indexed = { $quantity ->
    [one] Index : indexé ({ $chunks } bloc)
    [many] Index : indexé ({ $chunks } de blocs)
   *[other] Index : indexé ({ $chunks } blocs)
}

journal.cli.segment.inspect.next = suivant : { $next }

journal.cli.segment.inspect.next.none = suivant : (aucun)

journal.cli.segment.inspect.next.tail = suivant : (fin du flux)

journal.cli.segment.inspect.path = Segment : { $path }

journal.cli.segment.inspect.prev = précédent : { $previous }

journal.cli.segment.inspect.prev.missing = précédent : { $path } [MANQUANT]

journal.cli.segment.inspect.prev.none = précédent : (aucun)

journal.cli.segment.inspect.size = Taille : { $size }

journal.cli.segment.inspect.stream = Flux de données :  { $stream }

journal.cli.segment.inspect.stream.seq = Flux de données :  { $stream } (séq. { $sequence })

journal.cli.segment.inspect.talents = Talents ({ $count }) :

journal.cli.segment.inspect.time = Heure :    { $range } ({ $seconds } s)

journal.cli.segment.list.heading.dur = DURÉE

journal.cli.segment.list.heading.files = FICHIERS

journal.cli.segment.list.heading.segment = SEGMENT

journal.cli.segment.list.heading.size = TAILLE

journal.cli.segment.list.heading.stream = FLUX DE DONNÉES

journal.cli.segment.list.heading.talents = TALENTS

journal.cli.segment.list.heading.time = HEURE

journal.cli.segment.missing = Segment introuvable : { $path }

journal.cli.segment.move.day.format = Format { $to_day_flag } non valide : { $to_day } ({ $date_format } attendu)

journal.cli.segment.move.directory.created = répertoire créé : { $path }

journal.cli.segment.move.directory.exists = La destination { $destination } existe déjà ; aucune modification apportée

journal.cli.segment.move.directory.failed = étape 1, échec du déplacement du répertoire : { $error } ; la source et l’index font toujours autorité

journal.cli.segment.move.directory.moved = répertoire déplacé : { $source } -> { $destination }

journal.cli.segment.move.dry = [simulation] Aucune modification apportée

journal.cli.segment.move.events.none = aucun { $event_file } à réécrire

journal.cli.segment.move.events.rewritten = { $quantity ->
    [one] { $count } ligne réécrite dans { $event_file } (jour : { $source_day }->{ $destination_day }, segment : { $source }->{ $destination })
    [many] { $count } de lignes réécrites dans { $event_file } (jour : { $source_day }->{ $destination_day }, segment : { $source }->{ $destination })
   *[other] { $count } lignes réécrites dans { $event_file } (jour : { $source_day }->{ $destination_day }, segment : { $source }->{ $destination })
}

journal.cli.segment.move.exists = Le segment { $segment } existe déjà dans { $day }/{ $stream }. Utilise { $to_time_flag } pour préciser une autre heure.

journal.cli.segment.move.fail.ambiguous = { $quantity ->
    [one] étape 3, correction du successeur incohérente après le déplacement : chaîne ambiguë, { $count } successeur laissé sans correction
    [many] étape 3, correction du successeur incohérente après le déplacement : chaîne ambiguë, { $count } de successeurs laissés sans correction
   *[other] étape 3, correction du successeur incohérente après le déplacement : chaîne ambiguë, { $count } successeurs laissés sans correction
}

journal.cli.segment.move.fail.events = étape 2, réécriture des évènements incohérente après le déplacement : { $detail }

journal.cli.segment.move.fail.health.marker = étape 6, mise à jour du repère d’état incohérente après le déplacement : { $detail }

journal.cli.segment.move.fail.search = étape 5, mise à jour de la recherche incohérente après le déplacement : impossible de mettre la mise à jour en file d’attente : { $error }

journal.cli.segment.move.fail.successor = étape 3, correction du successeur incohérente après le déplacement : { $detail }

journal.cli.segment.move.fail.tail.locked = étape 4, réparation de la fin du flux incohérente après le déplacement : impossible de verrouiller l’enregistrement du flux

journal.cli.segment.move.fail.tail.malformed = étape 4, réparation de la fin du flux incohérente après le déplacement : enregistrement du flux mal formé

journal.cli.segment.move.fail.tail.no.record = étape 4, réparation de la fin du flux incohérente après le déplacement : aucun enregistrement du flux ; l’identité n’a pas été réécrite

journal.cli.segment.move.fail.tail.write = étape 4, réparation de la fin du flux incohérente après le déplacement : échec de la publication atomique

journal.cli.segment.move.markers.touched = repères d’état mis à jour : { $days }

journal.cli.segment.move.no.duration = La clé du segment source n’indique aucune durée

journal.cli.segment.move.no.marker = Aucun { $stream_file } dans le segment source

journal.cli.segment.move.no.slot = Aucun créneau de segment disponible près de { $destination_segment } le { $to_day }

journal.cli.segment.move.plan = Déplacement : { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
    [one] successeur à corriger : (ambigu, { $count } successeur)
    [many] successeur à corriger : (ambigu, { $count } de successeurs)
   *[other] successeur à corriger : (ambigu, { $count } successeurs)
}

journal.cli.segment.move.plan.events = lignes dans { $event_file } : { $count }

journal.cli.segment.move.plan.index = blocs de l’index : { $chunks }

journal.cli.segment.move.plan.index.error = erreur de lecture de l’index : { $error } (tentative de suppression puis de réindexation ; exécute : { $index_command })

journal.cli.segment.move.plan.markers = repères d’état : { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = successeur à corriger : { $path }

journal.cli.segment.move.plan.tail = successeur à corriger : (aucun - fin du flux)

journal.cli.segment.move.running = Déplacement en cours...

journal.cli.segment.move.same = La source et la destination sont identiques

journal.cli.segment.move.search.queued = mises à jour de la recherche mises en file d’attente

journal.cli.segment.move.stream.mismatch = Le flux ne correspond pas : le chemin indique "{ $path_stream }", mais { $stream_file } indique "{ $marker_stream }"

journal.cli.segment.move.stream.rebuilt = état du flux reconstruit : { $stream }

journal.cli.segment.move.successor.none = aucun successeur à corriger (fin du flux)

journal.cli.segment.move.successor.patched = successeur { $path } corrigé

journal.cli.segment.move.talents = { $command } relancera les talents quotidiens sur les jours concernés

journal.cli.segment.move.time.format = Format { $to_time_flag } non valide : { $time } ({ $time_format } attendu)

journal.cli.segment.path.syntax = Le chemin du segment doit être de la forme { $path_form } (par exemple { $example })

journal.cli.segment.relocation.deleted = le segment a été supprimé par son propriétaire

journal.cli.segment.relocation.location = l’emplacement du segment ne correspond pas au déplacement prévu

journal.cli.segment.relocation.marker = impossible de lire le repère

journal.cli.segment.status.pass = RÉUSSI

journal.cli.segment.verify.day.result = { $quantity ->
    [one] Résumé : { $passed }/{ $total } (vérifications réussies)
    [many] Résumé : { $passed }/{ $total } (vérifications réussies)
   *[other] Résumé : { $passed }/{ $total } (vérifications réussies)
}

journal.cli.segment.verify.input = { $verb } exige le chemin d’un segment ou { $day_flag }

journal.cli.segment.verify.result = { $quantity ->
    [one] { $passed }/{ $total } (vérifications réussies)
    [many] { $passed }/{ $total } (vérifications réussies)
   *[other] { $passed }/{ $total } (vérifications réussies)
}

journal.cli.share.activities = impossible de lire les activités de la facette { $facet } pour { $day } : { $detail }

journal.cli.share.activity.missing = aucune activité "{ $activity }" dans { $facet } le { $day }

journal.cli.share.activity.unmatched = l’activité "{ $activity }" ne correspond pas à { $person }

journal.cli.share.facets = impossible de lister les facettes : { $detail }

journal.cli.share.failure = { $command } : { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }identifiant d’entité, ou nom unique ou alias unique d’une personne{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }jour à lire{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }cette facette uniquement (par défaut, toutes les facettes)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }identifiant d’entité, ou nom unique ou alias unique d’une personne{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }jour de l’activité{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }facette de l’activité{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }identifiant de l’activité

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }Trouver les activités partagées avec une personne liée et prévisualiser ce qui serait partagé.{ $line_break }Les deux sous-commandes lisent uniquement le journal.{ $line_break }{ $line_break }commandes :{ $line_break }{ $match_command }Lister les activités du jour qui correspondent à une personne, une ligne { $json } par activité{ $line_break }{ $package_command }Afficher le résumé limité à une activité correspondante

journal.cli.share.parse.argument = { $command } : erreur : argument inconnu "{ $argument }"

journal.cli.share.parse.duplicate = { $command } : erreur : { $flag } a été fourni plusieurs fois

journal.cli.share.parse.encoding = { $command } : erreur : les arguments doivent être en { $encoding } valide

journal.cli.share.parse.missing = { $command } : erreur : une sous-commande est requise

journal.cli.share.parse.required = { $command } : erreur : { $option } est requis

journal.cli.share.parse.unknown = { $command } : erreur : sous-commande inconnue "{ $argument }"

journal.cli.share.parse.value = { $command } : erreur : { $flag } exige une valeur

journal.cli.share.provider.activity.unavailable = résumé de l’activité indisponible : { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (nettoyage : { $cleanup })

journal.cli.share.provider.child.exit = code de sortie { $code }

journal.cli.share.provider.child.exit.signal = code de sortie { $code }, signal { $signal }

journal.cli.share.provider.child.invalid = réponse non valide du processus enfant ({ $status }) : { $detail } ; { $stdin_closed_early_field }{ $early } ; { $stdout_field }{ $out } ; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = échec des entrées-sorties du processus : { $primary } ; { $status_field }{ $status } ; { $stdin_closed_early_field }{ $early } ; { $stdout_field }{ $out } ; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = échec des entrées-sorties du processus : { $primary } ; { $status_field }{ $status } ; { $stdin_closed_early_field }{ $early } ; { $stdout_field }{ $out } ; { $stderr_field }{ $err } ; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = protocole { $reason } ({ $status }) : { $detail } ; { $stdin_closed_early_field }{ $early } ; { $stdout_field }{ $out } ; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = signal { $signal }

journal.cli.share.provider.child.status.unknown = état inconnu

journal.cli.share.provider.child.truncated = { $bytes } [tronqué]

journal.cli.share.provider.child.unavailable = indisponible

journal.cli.share.provider.child.unexpected = processus enfant inattendu ({ $status }) ; { $stdin_closed_early_field }{ $early } ; { $stdout_field }{ $out } ; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = impossible de lire les entités : { $detail }

journal.cli.share.provider.entity.invalid = échec du chargement de l’entité { $entity } du journal : { $detail }

journal.cli.share.provider.matching = recherche de correspondance pour { $facet }/{ $day }/{ $activity } avec { $entity }

journal.cli.share.provider.model.unconfigured = Aucun modèle n’a encore été choisi. Choisis-en un dans Réflexion.

journal.cli.share.provider.person.absent = aucune personne de ce journal ne s’appelle "{ $query }"

journal.cli.share.provider.person.ambiguous = "{ $query }" désigne plusieurs personnes ({ $people }) ; utilise un identifiant d’entité

journal.cli.share.provider.presence.unavailable = vérification de la présence indisponible : { $detail }

journal.cli.share.provider.segment.unavailable = résumé du segment indisponible : { $detail }

journal.cli.share.provider.talent.invalid = le talent "{ $talent }" a renvoyé du { $json } non valide : { $error }

journal.cli.share.provider.talent.prepare = talent "{ $talent }" : { $detail }

journal.cli.share.provider.talent.timeout.numeric = la configuration "{ $talent }" déclare un { $timeout_s_field } non numérique

journal.cli.share.provider.talent.timeout.range = la configuration "{ $talent }" déclare un { $timeout_s_field } hors de la plage prise en charge

journal.cli.share.provider.talent.tokens = le talent "{ $talent }" ne déclare pas { $max_output_tokens_field }

journal.cli.share.provider.talent.type = type de talent non pris en charge : { $kind }

journal.cli.share.provider.talent.unfinished = le talent "{ $talent }" n’a pas abouti : { $outcome }

journal.cli.share.startup.failed = échec de { $command } : { $detail }

journal.cli.share.startup.runtime.current = impossible de résoudre l’exécutable du processus de travail : { $error }

journal.cli.share.startup.runtime.parent = l’exécutable du processus de travail n’a pas de répertoire parent : { $path }

journal.cli.share.startup.runtime.root = impossible de résoudre la racine d’installation à partir du répertoire de l’exécutable : { $path }

journal.cli.share.startup.sibling.missing = échec de { $command } : exécutable voisin { $path } manquant

journal.cli.share.startup.sibling.parent = échec de { $command } : l’exécutable actuel n’a pas de répertoire parent

journal.cli.share.transport.child.inspect = examen du processus enfant avant son arrêt : { $detail }

journal.cli.share.transport.child.reap = récolte du processus enfant : { $detail }

journal.cli.share.transport.child.retry = nouvelle tentative de récolte du processus enfant : { $detail }

journal.cli.share.transport.child.terminate = arrêt du processus enfant : { $detail }

journal.cli.share.transport.collector = collecteur { $pipe } : { $detail }

journal.cli.share.transport.collector.panic = collecteur { $pipe } : panique du thread

journal.cli.share.transport.field.array = { $field } doit être un tableau ou null

journal.cli.share.transport.field.boolean = { $field } doit être un booléen

journal.cli.share.transport.field.optional = { $field } doit être une chaîne de caractères ou null

journal.cli.share.transport.field.string = { $field } doit être une chaîne de caractères

journal.cli.share.transport.field.strings = { $field } doit contenir uniquement des chaînes de caractères

journal.cli.share.transport.object = l’enregistrement doit être un objet { $json }

journal.cli.share.transport.outcome = résultat de la réponse non pris en charge

journal.cli.share.transport.pipe.missing = canal { $pipe } indisponible

journal.cli.share.transport.request.empty = { $contents } ne doit pas être vide

journal.cli.share.transport.request.overflow = { $overflow } exige que la première partie du contenu soit du texte

journal.cli.share.transport.schema = schéma d’enregistrement non pris en charge

journal.cli.share.transport.stdout.limit = { $stdout } tronqué à { $limit } octets

journal.cli.share.transport.usage = { $usage } est requis

journal.cli.share.transport.worker.channel = canal de fin du fil d’exécution du tube : { $detail }

journal.cli.share.transport.worker.join = attente du fil d’exécution { $pipe } : panique du fil d’exécution

journal.cli.share.transport.worker.start = démarrage du fil d’exécution { $pipe } : { $detail }

journal.cli.share.transport.writer = fil d’exécution { $stdin } : { $detail }

journal.cli.share.transport.writer.panic = fil d’exécution { $stdin } : panique du fil

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.social.failed = impossible de terminer : { $detail }

journal.cli.social.follow.done = tu suis maintenant l’espace que { $sharer } a partagé avec toi.

journal.cli.social.receive.added = { $activity_quantity ->
    [one] { $sharer } a partagé { $activities } nouvelle activité avec toi.
    [many] { $sharer } a partagé { $activities } de nouvelles activités avec toi.
   *[other] { $sharer } a partagé { $activities } nouvelles activités avec toi.
}

journal.cli.social.receive.failed = impossible de lire l’espace que { $sharer } a partagé avec toi : { $detail }

journal.cli.social.receive.none = rien de nouveau de la part de { $sharer }.

journal.cli.social.receive.nothing = tu ne suis encore aucun espace.

journal.cli.social.receive.removed = { $activity_quantity ->
    [one] { $sharer } a cessé de partager { $activities } activité, qui ne figure donc plus dans ton journal.
    [many] { $sharer } a cessé de partager { $activities } d’activités, qui ne figurent donc plus dans ton journal.
   *[other] { $sharer } a cessé de partager { $activities } activités, qui ne figurent donc plus dans ton journal.
}

journal.cli.social.receive.updated = { $activity_quantity ->
    [one] { $sharer } a mis à jour { $activities } activité partagée avec toi.
    [many] { $sharer } a mis à jour { $activities } d’activités partagées avec toi.
   *[other] { $sharer } a mis à jour { $activities } activités partagées avec toi.
}

journal.cli.social.resolve.done = { $account } est { $did }, et le compte est hébergé sur { $host }.

journal.cli.social.share.done = tu as partagé "{ $title }". envoie l’adresse de cet espace aux personnes avec qui tu l’as partagé pour que leurs journaux puissent le suivre :{ $line_break }{ $space }

journal.cli.social.signed.out = aucune connexion n’est ouverte. commence par { $sign_in }

journal.cli.social.signin.declined = la connexion a été refusée. rien n’a changé.

journal.cli.social.signin.done = connexion établie avec le compte { $account }.

journal.cli.social.signin.expired = la connexion n’a pas abouti à temps. relance-la pour recommencer.

journal.cli.social.signin.open = pour te connecter, ouvre cette adresse dans ton navigateur :{ $line_break }{ $address }

journal.cli.social.status.account = connexion établie pour le compte { $account } sur { $host }.

journal.cli.social.status.memories = { $memory_quantity ->
    [one] ton journal conserve { $memories } activité partagée avec toi.
    [many] ton journal conserve { $memories } d’activités partagées avec toi.
   *[other] ton journal conserve { $memories } activités partagées avec toi.
}

journal.cli.social.status.shares = { $share_quantity ->
    [one] tu partages { $shares } activité.
    [many] tu partages { $shares } d’activités.
   *[other] tu partages { $shares } activités.
}

journal.cli.social.status.spaces = { $space_quantity ->
    [one] tu suis { $spaces } espace.
    [many] tu suis { $spaces } d’espaces.
   *[other] tu suis { $spaces } espaces.
}

journal.cli.social.sync.current = toutes les activités partagées sont à jour.

journal.cli.social.sync.removed = { $activity_quantity ->
    [one] retrait de { $activities } activité partagée qui ne figure plus dans ton journal.
    [many] retrait de { $activities } d’activités partagées qui ne figurent plus dans ton journal.
   *[other] retrait de { $activities } activités partagées qui ne figurent plus dans ton journal.
}

journal.cli.social.sync.updated = { $activity_quantity ->
    [one] { $activities } activité partagée mise à jour.
    [many] { $activities } d’activités partagées mises à jour.
   *[other] { $activities } activités partagées mises à jour.
}

journal.cli.social.unshare.done = tu as arrêté de partager cette activité, qui ne figure plus dans aucun des espaces où tu l’avais partagée.

journal.cli.social.unshare.unknown = cette activité n’est pas partagée.

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }partage une activité de ton journal avec les personnes de ton choix via un espace sur ton propre compte Atmosphere, et suis les espaces que d’autres partagent avec toi. ton journal garde ce qu’ils partagent à part de tes souvenirs.

journal.cli.speakers.backfill.error.flags.mismatch = les options immuables du traitement rétroactif ne correspondent pas pour l’opération { $operation_id } : valeurs attendues commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, reçues commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = options de traitement rétroactif non valides : { $detail }

journal.cli.speakers.backfill.error.journal.root = échec de l’admission de la racine du journal : { $error }

journal.cli.speakers.backfill.error.ledger = échec de l’opération sur le registre : { $error }

journal.cli.speakers.backfill.error.lock = échec du verrou d’exécution du traitement rétroactif : { $error }

journal.cli.speakers.backfill.error.not.found = opération de traitement rétroactif introuvable : { $id }

journal.cli.speakers.backfill.error.scan = échec du balayage du traitement rétroactif : { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = l’identité configurée pour le propriétaire du journal n’est pas admise

journal.cli.speakers.owner.voice.error.no.candidate = Aucune voix candidate disponible

journal.cli.speakers.owner.voice.error.no.saved.voice = Aucune voix du propriétaire du journal n’est enregistrée

journal.cli.speakers.owner.voice.error.stale.candidate = La version de la voix candidate diffère ou la génération est périmée

journal.cli.speakers.pool.error.centroid.width = la largeur du centroïde de l’ensemble de voix candidates ne correspond pas

journal.cli.speakers.pool.error.lock = échec du verrouillage de l’ensemble de voix candidates : { $error }

journal.cli.speakers.pool.error.read = échec de la lecture de l’ensemble de voix candidates : { $error }

journal.cli.speakers.pool.error.write = échec de l’écriture de l’ensemble de voix candidates : { $error }

journal.cli.speakers.pool.refusal.days.unreadable = mise à jour de la liste des voix refusée : impossible de lister les jours du journal

journal.cli.speakers.pool.refusal.format.unsupported = mise à jour de la liste des voix refusée : cette version ne peut rien ajouter dans ce format

journal.cli.speakers.pool.refusal.lock.timeout = mise à jour de la liste des voix refusée : délai de verrouillage de la liste dépassé

journal.cli.speakers.pool.refusal.lock.timeout.kept = mise à jour de la liste des voix refusée : délai de verrouillage de la liste dépassé ; les ajouts sont conservés

journal.cli.speakers.pool.refusal.pool.unreadable = mise à jour de la liste des voix refusée : impossible de lire la liste

journal.cli.speakers.pool.refusal.pool.write.failed = mise à jour de la liste des voix refusée : impossible d’écrire la liste

journal.cli.speakers.pool.refusal.pool.write.failed.kept = mise à jour de la liste des voix refusée : impossible d’écrire la liste ; les ajouts sont conservés

journal.cli.speakers.pool.refusal.progress.invalid = mise à jour de la liste des voix refusée : le fichier de progression n’est pas valide ; supprimer awareness/speaker_candidates_backfill.json de ton journal relance la mise à jour sans risque

journal.cli.speakers.pool.refusal.progress.unreadable = mise à jour de la liste des voix refusée : impossible de lire le fichier de progression ; vérifie que le dossier awareness de ton journal est lisible

journal.cli.speakers.pool.refusal.progress.write.failed = mise à jour de la liste des voix refusée : impossible d’écrire le fichier de progression

journal.cli.speakers.pool.refusal.progress.write.failed.kept = mise à jour de la liste des voix refusée : impossible d’écrire le fichier de progression ; les ajouts sont conservés

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command } : erreur : arguments inconnus : { $argument }

journal.cli.stats.cause.facet = erreur de l’espace de stockage des facettes : { $detail }

journal.cli.stats.cause.invalid.day = jour { $day } non valide ; date calendaire au format { $date_format } attendue

journal.cli.stats.cause.io = impossible d’accéder à { $path } : { $detail }

journal.cli.stats.cause.path = erreur de chemin du journal : { $detail }

journal.cli.stats.cause.read = erreur de lecture du journal : { $detail }

journal.cli.stats.cause.schema = échec de la validation des statistiques : { $schema } vaut { $actual }, valeur attendue { $expected }

journal.cli.stats.cause.timestamp = échec de la validation des statistiques : { $timestamp } ne doit pas être vide

journal.cli.stats.cause.validation = échec de la validation des statistiques : { $detail }

journal.cli.stats.cause.write = erreur d’écriture atomique dans le journal : { $detail }

journal.cli.stats.configuration = Erreur de chargement de la configuration quotidienne du journal : { $error }

journal.cli.stats.day.cache = Échec de l’enregistrement du cache pour le jour { $day } : { $error }

journal.cli.stats.enumerate = Erreur de lecture de la liste des jours du journal : { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }Analyser un journal { $brand } et générer des statistiques{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }Désactiver le cache par jour (forcer une nouvelle analyse de tous les jours){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }Activer la sortie détaillée{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }Activer les logs de débogage

journal.cli.stats.overrides = échec de la validation des statistiques : échec de la lecture des remplacements de talent depuis { $path }

journal.cli.stats.publication.durable = publié ; durabilité incertaine : { $source }

journal.cli.stats.publication.observed = publié ; observation incertaine : { $source }

journal.cli.stats.roots = échec de journal-stats : { $error }

journal.cli.stats.saved = Statistiques enregistrées dans { $path }

journal.cli.stats.tokens.directory = Échec de la lecture du répertoire des jetons : { $path }

journal.cli.stats.tokens.json = Ligne de jetons au format { $json_format } non valide dans { $path } : { $error }

journal.cli.stats.tokens.load = Échec du chargement du cache de jetons pour { $path } : { $error }

journal.cli.stats.tokens.read = Échec de la lecture du jeton pour { $path } : { $error }

journal.cli.stats.tokens.save = Échec de l’enregistrement du cache de jetons pour { $path } : { $error }

journal.cli.stats.validate = Erreur de validation de { $filename } : { $error }

journal.cli.stats.write = Erreur d’écriture dans { $filename } : { $error }

journal.cli.stats.written = { $days ->
    [one] Statistiques de { $days } jour écrites dans { $path }
    [many] Statistiques de { $days } de jours écrites dans { $path }
   *[other] Statistiques de { $days } jours écrites dans { $path }
}

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command } : erreur : arguments inconnus : { $arguments }

journal.cli.streams.empty = Aucun flux de données trouvé

journal.cli.streams.header.day = Dernier jour

journal.cli.streams.header.name = Nom

journal.cli.streams.header.segment = Dernier segment

journal.cli.streams.header.sequence = Séq.

journal.cli.streams.header.type = Type

journal.cli.streams.help = usage: { $syntax }{ $paragraph }Examiner et gérer l’identité des flux{ $paragraph }arguments positionnels :{ $break }{ $indent }{ $name_input }{ $name_space }Nom du flux à examiner (omets-le pour lister tous les flux){ $paragraph }options :{ $break }{ $indent }{ $help_input }{ $help_space }afficher cette aide et quitter{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }Reconstruire l’état des flux à partir des repères de chaque segment{ $break }{ $indent }{ $verbose_input }{ $verbose_space }Activer la sortie détaillée{ $break }{ $indent }{ $debug_input }{ $debug_space }Activer les logs de débogage

journal.cli.streams.inspect.malformed = Impossible de lire le flux { $path } : enregistrement mal formé

journal.cli.streams.inspect.not.found = Flux de données introuvable : { $name }

journal.cli.streams.list.error = Impossible de lister les flux de données : { $error }

journal.cli.streams.marker.sequence = repère { $path } illisible : séquence non valide

journal.cli.streams.marker.unreadable = repère { $path } illisible : impossible de lire le repère

journal.cli.streams.rebuild.empty = { $segment_quantity ->
    [one] Aucun flux de données trouvé ({ $segments } segment examiné)
    [many] Aucun flux de données trouvé ({ $segments } de segments examinés)
   *[other] Aucun flux de données trouvé ({ $segments } segments examinés)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
    [one] Reconstruction de { $streams } flux de données à partir de { $segment_quantity ->
        [one] { $segments } segment :
        [many] { $segments } de segments :
       *[other] { $segments } segments :
    }
    [many] Reconstruction de { $streams } de flux de données à partir de { $segment_quantity ->
        [one] { $segments } segment :
        [many] { $segments } de segments :
       *[other] { $segments } segments :
    }
   *[other] Reconstruction de { $streams } flux de données à partir de { $segment_quantity ->
        [one] { $segments } segment :
        [many] { $segments } de segments :
       *[other] { $segments } segments :
    }
}

journal.cli.streams.record.malformed = Impossible de lire l’enregistrement du flux { $path } : enregistrement mal formé

journal.cli.streams.repair.ahead = { $stream } : la séquence de l’état du flux est en avance sur les repères ; aucune modification

journal.cli.streams.repair.locked = { $stream } : impossible de verrouiller { $path } ; aucune modification

journal.cli.streams.repair.malformed = { $stream } : enregistrement du flux mal formé dans { $path } ; aucune modification

journal.cli.streams.repair.missing = { $stream } : aucun enregistrement du flux dans { $path } ; aucune modification

journal.cli.streams.repair.write.failed = { $stream } : échec de l’écriture dans { $path } : échec de la publication atomique

journal.cli.streams.segments.error = Impossible de lister les segments : { $error }

journal.cli.streams.supervisor = le journal n’est pas en cours d’exécution. démarre-le avec "{ $command }", puis réessaie.

journal.cli.talent.compose.facet.missing = facette "{ $facet }" introuvable

journal.cli.talent.compose.prompt.path.has.no.parent = talent { $talent } : le chemin du prompt n’a pas de répertoire parent

journal.cli.talent.compose.prompt.path.is.missing = talent { $talent } : chemin du prompt absent

journal.cli.talent.compose.schema.directory.is.unavailable = talent { $talent } : répertoire de schémas indisponible : { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = talent { $talent } : impossible de lire le fichier de schéma : { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = talent { $talent } : le fichier de schéma n’est pas un { $schema_format } valide : { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = talent { $talent } : le fichier de schéma n’est pas du { $json } valide : { $path }

journal.cli.talent.compose.schema.file.not.found.cause = talent { $talent } : fichier de schéma introuvable : { $error }

journal.cli.talent.compose.schema.file.not.found.path = talent { $talent } : fichier de schéma introuvable : { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = talent { $talent } : le schéma doit être une chaîne de caractères. type reçu : { $type_name }, valeur : { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = talent { $talent } : le chemin du schéma sort du répertoire du talent : { $path }

journal.cli.talent.compose.schema.path.must.be.relative = talent { $talent } : le chemin du schéma doit être relatif : { $path }

journal.cli.talent.compose.schema.path.must.not.contain = talent { $talent } : le chemin du schéma ne doit pas contenir ".." : { $path }

journal.cli.talent.compose.settings = échec de la lecture de la configuration du journal : { $detail }

journal.cli.talent.config.access.retired = Le prompt "{ $talent }" définit le champ retiré { $access_tier }

journal.cli.talent.config.activities = Le prompt "{ $talent }", planifié selon l’activité, doit avoir une liste { $activities } non vide (types d’activité à faire correspondre, ou { $all_types } pour tous les types).

journal.cli.talent.config.budget.invalid = Le prompt "{ $talent }" contient un { $max_output_tokens } non valide ({ $value }). Il faut un entier strictement positif mesuré avec le modèle fourni.

journal.cli.talent.config.budget.required = Le prompt "{ $talent }" ne contient pas le champ obligatoire { $max_output_tokens }. Mesure sa plus grande sortie avec le modèle fourni et déclare 1,5 fois cette valeur, arrondie au multiple de 256 supérieur.

journal.cli.talent.config.budget.retired = Le prompt "{ $talent }" déclare le champ retiré { $thinking_budget }. La réflexion se règle uniquement dans Réflexion, pour le propre modèle du propriétaire.

journal.cli.talent.config.cwd.retired = Le prompt "{ $talent }" définit le champ retiré { $cwd }

journal.cli.talent.config.frontmatter = impossible d’analyser l’en-tête de métadonnées de { $path }

journal.cli.talent.config.output.required = Le prompt "{ $talent }" a le type={ $generate }, mais le champ obligatoire { $output } manque.

journal.cli.talent.config.priority = Le prompt planifié "{ $talent }" ne contient pas le champ obligatoire { $priority }. Tout prompt avec { $schedule } doit déclarer une priorité explicite.

journal.cli.talent.config.read = échec de la lecture de { $path } : { $error }

journal.cli.talent.config.stat = échec de la lecture des attributs de { $path } : { $error }

journal.cli.talent.config.stem = le fichier de talent n’a pas de nom de base en { $encoding } : { $path }

journal.cli.talent.config.type.invalid = Le prompt "{ $talent }" a un type non valide, { $value }. Valeur attendue : { $generate }.

journal.cli.talent.config.type.required = Le prompt "{ $talent }" a un champ output, mais le champ obligatoire { $type } manque.

journal.cli.talent.daily.accepted.response = réponse acceptée manquante

journal.cli.talent.daily.accepted.result = résultat quotidien accepté manquant

journal.cli.talent.daily.artifact.before = conflit : l’artefact requis a changé après la préparation du prompt

journal.cli.talent.daily.artifact.changed = conflit : la sortie requise a changé après la préparation

journal.cli.talent.daily.artifact.snapshot = il manque l’instantané figé de l’artefact requis

journal.cli.talent.daily.artifact.snapshot.invalid = instantané figé de l’artefact non valide : { $error }

journal.cli.talent.daily.attempt.day = jour de la tentative quotidienne manquant

journal.cli.talent.daily.attempt.day.invalid = jour de la tentative quotidienne non valide

journal.cli.talent.daily.attempt.mismatch = { $key } quotidien ne correspond pas

journal.cli.talent.daily.attempt.token = jeton de tentative quotidienne manquant

journal.cli.talent.daily.commit.observer = état des faits de l’entité attendu

journal.cli.talent.daily.commit.suggest = état des suggestions d’entité attendu

journal.cli.talent.daily.commit.text = sortie texte attendue

journal.cli.talent.daily.facet.changed = conflit : la facette de rattachement a changé après la préparation du prompt

journal.cli.talent.daily.facet.identity = il manque l’identité figée de la facette

journal.cli.talent.daily.facet.path = chemin de sortie de facette non valide

journal.cli.talent.daily.maintenance.changed = conflit : l’heure quotidienne a changé après la préparation du prompt

journal.cli.talent.daily.maintenance.output = sortie de maintenance non valide : { $error }

journal.cli.talent.daily.maintenance.primary = il manque primary dans la sortie de maintenance

journal.cli.talent.daily.maintenance.snapshot = instantané figé de l’heure quotidienne manquant

journal.cli.talent.daily.observer.changed = conflit : l’observation a changé après la préparation du prompt

journal.cli.talent.daily.observer.conflict = conflit : { $error }

journal.cli.talent.daily.observer.entity.gone = conflit : l’entité de l’observation a disparu

journal.cli.talent.daily.observer.validation = validation : { $error }

journal.cli.talent.daily.output.outside = la sortie quotidienne se situe en dehors du journal

journal.cli.talent.daily.output.path = chemin de sortie quotidienne non valide

journal.cli.talent.daily.owner.alias.claimed = conflit : l’alias proposé pour validation a été pris après la préparation

journal.cli.talent.daily.owner.alias.target.detached = conflit : la cible de l’alias n’est plus associée

journal.cli.talent.daily.owner.identity.blocked.facet = conflit : le nom proposé pour validation est masqué dans cette facette

journal.cli.talent.daily.owner.identity.blocked.hidden = conflit : l’entité est masquée, ses noms n’ont donc pas été modifiés

journal.cli.talent.daily.owner.identity.blocked.identity = conflit : l’identité proposée pour validation est masquée

journal.cli.talent.daily.owner.identity.changed = conflit : l’identité validée a changé après la préparation

journal.cli.talent.daily.owner.identity.deleted = conflit : l’identité validée a été supprimée après la préparation

journal.cli.talent.daily.owner.identity.disappeared = conflit : l’identité proposée pour validation a disparu

journal.cli.talent.daily.owner.identity.map.group.lost = conflit : la proposition de validation { $name } correspond à { $directory }, qui a perdu son groupe dans la carte des identités

journal.cli.talent.daily.owner.identity.merged = conflit : l’identité validée a disparu dans une fusion après la préparation

journal.cli.talent.daily.owner.identity.moved = conflit : l’identité validée a été déplacée après la préparation

journal.cli.talent.daily.owner.identity.unreadable = conflit : la proposition de validation { $name } donne l’identifiant d’entité { $slug }, dont l’identité { $directory } est illisible

journal.cli.talent.daily.owner.merge.proposals.changed = conflit : les propositions de fusion ont changé après la préparation

journal.cli.talent.daily.owner.name.matches.multiple = conflit : le nom de la proposition de validation { $name } correspond à { $count } identités

journal.cli.talent.daily.owner.no.usable.entity.id = conflit : la proposition de validation { $name } n’a aucun identifiant d’entité utilisable

journal.cli.talent.daily.owner.owning.facet.changed.absent = conflit : la facette porteuse n’existe plus

journal.cli.talent.daily.owner.owning.facet.changed.invalid = conflit : la facette porteuse n’a pas d’identité stable valide

journal.cli.talent.daily.owner.owning.facet.changed.replaced = conflit : la facette porteuse a été remplacée après la préparation

journal.cli.talent.daily.owner.principal.grant.refused.exists = conflit : le journal a déjà un propriétaire, cette personne n’a donc pas reçu ce rôle

journal.cli.talent.daily.owner.principal.grant.refused.name = conflit : le nom de propriétaire configuré ne correspond plus à cette personne

journal.cli.talent.daily.owner.principal.settings = impossible de lire les paramètres du journal, donc cette personne n’a pas reçu le rôle de propriétaire

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = conflit : l’entité validée est masquée

journal.cli.talent.daily.owner.promoted.entity.blocked.name = conflit : l’entité validée { $name } est masquée

journal.cli.talent.daily.owner.relationship.changed = conflit : le lien proposé pour validation a changé après la préparation

journal.cli.talent.daily.owner.relationship.occupied = conflit : la proposition de validation { $name } a besoin du répertoire de lien { $relationship_dir }, qui est déjà occupé

journal.cli.talent.daily.packet.absent = la tentative quotidienne n’a pas de paquet figé

journal.cli.talent.daily.packet.digest = l’empreinte du paquet quotidien ne correspond pas

journal.cli.talent.daily.packet.scope = le périmètre du paquet quotidien ne correspond pas

journal.cli.talent.daily.packet.talent = le talent du paquet quotidien ne correspond pas

journal.cli.talent.daily.parse.entities = entities doit être un tableau

journal.cli.talent.daily.parse.output = impossible d’analyser la sortie comme du JSON : { $error }

journal.cli.talent.daily.publication.plan = la publication exige le résultat généré conservé et le plan exact qui a été préparé

journal.cli.talent.daily.publication.record = enregistrement de publication manquant

journal.cli.talent.daily.response.malformed = la réponse quotidienne conservée est mal formée

journal.cli.talent.daily.retry.scope = le périmètre de la nouvelle tentative quotidienne a changé

journal.cli.talent.daily.review.aliases = il manque le champ aliases à la promotion issue de la vérification

journal.cli.talent.daily.review.eligibility = il manque l’admissibilité figée de la vérification

journal.cli.talent.daily.review.hints = indications figées de la vérification manquantes

journal.cli.talent.daily.review.inputs = entrées figées pour l’admission à la vérification manquantes

journal.cli.talent.daily.review.merges = il manque merges dans la sortie de la vérification

journal.cli.talent.daily.review.name = il manque name dans la proposition figée

journal.cli.talent.daily.review.owner = état figé du propriétaire pour la vérification manquant

journal.cli.talent.daily.review.promotion = état figé du propriétaire pour la validation manquant

journal.cli.talent.daily.review.promotion.changed = conflit : l’état du propriétaire pour la validation a changé après la préparation du prompt

journal.cli.talent.daily.review.promotions = il manque promotions dans la sortie de la vérification

journal.cli.talent.daily.review.proposals = état figé de la proposition manquant

journal.cli.talent.daily.review.proposals.changed = conflit : la proposition de fusion a changé après la préparation du prompt

journal.cli.talent.daily.review.type = il manque type dans la proposition figée

journal.cli.talent.daily.type = type de talent non pris en charge : { $kind }

journal.cli.talent.daily.validation.aliases = validation : la proposition validée doit inclure un tableau aliases

journal.cli.talent.daily.validation.json = validation : JSON { $shape } non valide : { $error }

journal.cli.talent.daily.validation.maintenance.missing = validation : il manque primary dans la maintenance

journal.cli.talent.daily.validation.maintenance.time = validation : primary de la maintenance doit être au format HH:MM

journal.cli.talent.daily.validation.merges = validation : merges de la vérification doit être un tableau

journal.cli.talent.daily.validation.observer = validation : entities:entity_observer exige un tableau entities

journal.cli.talent.daily.validation.promotions = validation : promotions de la vérification doit être un tableau

journal.cli.talent.daily.validation.suggest = validation : entities des suggestions doit être un tableau

journal.cli.talent.daily.write.contract = contrat d’écriture quotidienne non pris en charge pour { $talent }

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program } : erreur : argument { $flag } : choix non valide "{ $value }" (choisis parmi { $choices })

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments inconnus : { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program } : erreur : l’argument { $flag } attend une valeur

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments requis : { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program } : erreur : argument { $count_options } : valeur entière non valide : "{ $value }"

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program } : erreur : l’argument { $flag } attend une valeur

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments requis : { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments inconnus : { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program } : erreur : l’argument { $flag } attend une valeur

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program } : erreur : argument { $subcommand } : choix non valide "{ $value }" (choisis parmi { $choices })

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program } : erreur : les arguments ne sont pas en { $encoding } valide

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments inconnus : { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments requis : { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program } : erreur : arguments inconnus : { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program } : erreur : l’argument { $flag } attend une valeur

journal.cli.talent.facet.malformed = données mal formées dans { $path }

journal.cli.talent.facet.malformed.line = données mal formées dans { $path } à la ligne { $line }

journal.cli.talent.facet.object = la déclaration de facette n’est pas un objet : { $path }

journal.cli.talent.floor.invalid.budget = { $budget } manquant ou non valide

journal.cli.talent.floor.mismatch = { $entries ->
    [one] nombres d’entrées différents : { $entries } entrée analysée, mais { $sources ->
        [one] { $sources } source d’entrée
        [many] { $sources } de sources d’entrée
       *[other] { $sources } sources d’entrée
    }
    [many] nombres d’entrées différents : { $entries } d’entrées analysées, mais { $sources ->
        [one] { $sources } source d’entrée
        [many] { $sources } de sources d’entrée
       *[other] { $sources } sources d’entrée
    }
   *[other] nombres d’entrées différents : { $entries } entrées analysées, mais { $sources ->
        [one] { $sources } source d’entrée
        [many] { $sources } de sources d’entrée
       *[other] { $sources } sources d’entrée
    }
}

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        Filtrer par mode de planification{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        Filtrer par origine{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }Inclure les prompts désactivés{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Produire du { $jsonl }

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }arguments positionnels :{ $line_break }  { $id }Identifiant de l’agent{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }Produire du { $jsonl } brut{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }Développer les détails des évènements

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }arguments positionnels :{ $line_break }  { $agent }Limiter à un agent{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        Nombre d’exécutions à afficher (par défaut : 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Afficher uniquement les exécutions de ce jour{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }Afficher uniquement les exécutions planifiées chaque jour{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }Afficher uniquement les exécutions en erreur{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }Afficher un résumé par groupe

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }Copier mot pour mot des passages de la source lue par un talent d’activité.{ $line_break }Une unité courte reste entière sans appel au modèle. Pour une unité{ $line_break }plus longue, une génération choisit les passages. Le journal ne reçoit{ $line_break }aucun passage. L’usage de la génération est consigné comme d’habitude.{ $line_break }{ $line_break }arguments positionnels :{ $line_break }  { $name }Nom du talent d’activité, par exemple work ou conversation{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Produire le document de passages en { $json }{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Jour de l’activité{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }Facette de l’activité{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }Identifiant de l’activité

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }Examiner la configuration des prompts des talents{ $line_break }{ $line_break }arguments positionnels :{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }Lister les prompts par mode de planification{ $line_break }    { $show }Afficher les détails d’un prompt{ $line_break }    { $passages }Copier des passages de la source d’une activité{ $line_break }    { $logs }Afficher le log des exécutions récentes de talents{ $line_break }    { $log }Afficher les évènements d’une exécution d’agent{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Activer la sortie détaillée{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Activer les logs de débogage

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }arguments positionnels :{ $line_break }  { $name }Nom du prompt{ $line_break }{ $line_break }options :{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }afficher cette aide et quitter{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Produire du { $jsonl }{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }Afficher le contexte complet du prompt (simulation){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Jour du contexte du prompt{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }Segment pour les prompts planifiés par segment{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }Facette pour les prompts multifacettes{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }Identifiant d’activité pour les prompts planifiés par activité{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }Exemple de requête pour les agents à outils{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }Afficher le contenu complet sans le tronquer

journal.cli.talent.hook.briefing.date.overflow = date du résumé du matin hors limites

journal.cli.talent.hook.briefing.failed = échec du pré-hook du résumé du matin : { $error }

journal.cli.talent.hook.budget = la demande préparée dépasse le budget plancher d’entrée

journal.cli.talent.hook.daily.lookback = la rétrospection de la planification quotidienne est hors de { $range }

journal.cli.talent.hook.day.invalid = jour non valide ou impossible à analyser : "{ $day }"

journal.cli.talent.hook.day.missing = jour manquant

journal.cli.talent.hook.document.stream = ce n’est pas un segment d’importation de documents

journal.cli.talent.hook.entity.minimum = le paquet d’entité pour { $entity } compte au moins { $count } caractères ; le maximum est { $maximum }

journal.cli.talent.hook.entity.name = nom d’entité manquant

journal.cli.talent.hook.entity.size = le paquet d’entité pour { $entity } compte { $count } caractères ; le maximum est { $maximum }

journal.cli.talent.hook.facet.missing = facette manquante

journal.cli.talent.hook.facet.read = impossible de lire la facette { $facet } : { $error }

journal.cli.talent.hook.facets.list = impossible de lister les facettes : { $error }

journal.cli.talent.hook.facts.size = le contexte des faits de l’entité compte { $count } caractères ; le maximum est { $maximum }

journal.cli.talent.hook.failure = hook { $phase } "{ $stage }" du talent "{ $talent }" : { $detail }

journal.cli.talent.hook.identities.read = impossible de lire les identités des entités : { $error }

journal.cli.talent.hook.identity.object = l’identité de l’entité n’est pas un objet : { $path }

journal.cli.talent.hook.lookup.control = composant de chemin "{ $candidate }" non valide : le nom contient un caractère de contrôle

journal.cli.talent.hook.lookup.dotcomponent = composant de chemin "{ $candidate }" non valide : { $dot } et { $parent } ne sont pas des noms valides

journal.cli.talent.hook.lookup.empty = composant de chemin "{ $candidate }" non valide : le nom est vide

journal.cli.talent.hook.lookup.kind = { $path } n’est pas un répertoire ({ $kind })

journal.cli.talent.hook.lookup.layout = la structure directe exige le flux "{ $default_stream }". flux reçu : { $stream }

journal.cli.talent.hook.lookup.rootorprefix = composant de chemin "{ $candidate }" non valide : le nom doit être un seul composant relatif

journal.cli.talent.hook.lookup.separator = composant de chemin "{ $candidate }" non valide : le nom contient un séparateur de chemin

journal.cli.talent.hook.possible.no.prompt = le talent n’a pas de prompt

journal.cli.talent.hook.resolution.absent = la correspondance incertaine résolue { $ambiguity } désigne l’entité { $entity }, absente de cet appel de résolution

journal.cli.talent.hook.resolution.hidden = la correspondance incertaine résolue { $ambiguity } désigne l’entité masquée { $entity }

journal.cli.talent.hook.review.changed = les entrées de la vérification ont changé pendant la préparation

journal.cli.talent.hook.stream.layout = la structure directe exige le flux "{ $default_stream }". flux reçu : "{ $stream }"

journal.cli.talent.hook.suggest.size = le contexte des suggestions d’entité compte { $count } caractères ; le maximum est { $maximum }

journal.cli.talent.hook.suggestions.array = il manque le tableau { $entities } dans le JSON des suggestions

journal.cli.talent.hook.suggestions.json = JSON des suggestions non valide dans { $path } : { $error }

journal.cli.talent.hook.suggestions.missing = artefact des suggestions manquant : { $path }

journal.cli.talent.hook.sunday = le jour demandé { $day } n’est pas un dimanche

journal.cli.talent.hook.transcript.bytes = les octets de la transcription ne sont pas en UTF-8 valide

journal.cli.talent.hook.transcript.read = impossible de lire la transcription { $file } : { $error }

journal.cli.talent.hook.transcript.utf8 = la transcription { $file } n’est pas en UTF-8 : { $error }

journal.cli.talent.hook.week.incomplete = la semaine qui se termine le { $end } n’est pas terminée avant aujourd’hui ({ $today })

journal.cli.talent.last.age = il y a { $age }

journal.cli.talent.last.age.duration = il y a { $age } ({ $duration })

journal.cli.talent.list.empty = Aucun prompt ne correspond aux filtres.

journal.cli.talent.list.group.activity = par activité :

journal.cli.talent.list.group.cadence = fréquence :

journal.cli.talent.list.group.daily = quotidien :

journal.cli.talent.list.group.segment = par segment :

journal.cli.talent.list.group.unscheduled = non planifié :

journal.cli.talent.list.group.weekly = hebdomadaire :

journal.cli.talent.list.header.last = DERNIÈRE EXÉCUTION

journal.cli.talent.list.header.name = NOM

journal.cli.talent.list.header.tags = ÉTIQUETTES

journal.cli.talent.list.header.title = TITRE

journal.cli.talent.list.tag.disabled = désactivé

journal.cli.talent.list.tag.fail = ÉCHEC

journal.cli.talent.list.visible = { $count ->
    [one] { $count } prompt (masqués car désactivés : { $hidden }. Utilise { $disabled_flag })
    [many] { $count } de prompts (masqués car désactivés : { $hidden }. Utilise { $disabled_flag })
   *[other] { $count } prompts (masqués car désactivés : { $hidden }. Utilise { $disabled_flag })
}

journal.cli.talent.log.event.thinking = réflexion

journal.cli.talent.log.event.tool = outil

journal.cli.talent.log.event.updated = mis à jour

journal.cli.talent.log.missing = Exécution de talent introuvable : { $run }

journal.cli.talent.log.tokens = { $result } [{ $input }in/{ $output }out]

journal.cli.talent.logs.day.invalid = Format { $day_flag } non valide : { $day }. Format attendu : { $day_format }.

journal.cli.talent.logs.total = total

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = le résultat n’est pas un objet JSON

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities n’est pas une liste

journal.cli.talent.outcome.observer.parse = impossible d’analyser le résultat comme du JSON

journal.cli.talent.outcome.review.arrays = il manque les tableaux attendus dans le résultat

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON non valide

journal.cli.talent.passages.generate = impossible d’atteindre generate pour les passages de la source : { $error }

journal.cli.talent.passages.generate.missing = impossible d’atteindre generate pour les passages de la source : exécutable voisin { $path } manquant

journal.cli.talent.passages.generate.parent = impossible d’atteindre generate pour les passages de la source : exécutable actuel sans répertoire parent

journal.cli.talent.passages.incomplete = certaines unités source n’ont pas de passages ; consulte le résultat de chaque unité

journal.cli.talent.passages.unavailable = passages de la source indisponibles : { $detail }

journal.cli.talent.passages.unit.failed = # unité { $index } · { $kind } · aucun passage : { $reason }

journal.cli.talent.passages.unit.failed.time = # unité { $index } · { $kind } · { $time } · aucun passage : { $reason }

journal.cli.talent.passages.unit.not.attempted = # unité { $index } · { $kind } · aucune tentative

journal.cli.talent.passages.unit.not.attempted.time = # unité { $index } · { $kind } · { $time } · aucune tentative

journal.cli.talent.passages.unit.passages = { $count ->
    [one] # unité { $index } · { $kind } · { $count } passage
    [many] # unité { $index } · { $kind } · { $count } de passages
   *[other] # unité { $index } · { $kind } · { $count } passages
}

journal.cli.talent.passages.unit.passages.time = { $count ->
    [one] # unité { $index } · { $kind } · { $time } · { $count } passage
    [many] # unité { $index } · { $kind } · { $time } · { $count } de passages
   *[other] # unité { $index } · { $kind } · { $time } · { $count } passages
}

journal.cli.talent.passages.verbatim = Texte exact de la source :

journal.cli.talent.path.absolute = le chemin du journal doit être relatif

journal.cli.talent.path.backslash = le chemin du journal doit utiliser des barres obliques (/)

journal.cli.talent.path.component = le chemin du journal contient un composant non valide

journal.cli.talent.path.day = le jour doit être au format { $day_format }

journal.cli.talent.path.empty = le chemin du journal ne doit pas être vide

journal.cli.talent.path.escape = { $relative } sort de la racine du journal (chemin résolu : { $path })

journal.cli.talent.path.unreadable = le chemin du journal est illisible

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = la configuration "{ $name }" déclare un { $timeout } non valide

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = Configuration non valide : { $type }, { $day } ou { $prompt } doit être présent

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = Configuration non valide : { $segment } ou { $span } exige { $day }

journal.cli.talent.prepare.invalid.talent.type.kind = type de talent "{ $kind }" non valide

journal.cli.talent.prepare.memory.incomplete = le contexte des souvenirs privés est incomplet

journal.cli.talent.prepare.request.field.field.is.retired = le champ de requête "{ $field }" a été retiré

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = Impossible de remplacer "{ $field }" dans la requête pour le talent "{ $name }" ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = impossible de remplacer "{ $field }" dans la requête ; le fournisseur et le modèle de réflexion se règlent uniquement dans Réflexion

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = impossible de remplacer "{ $field }" dans la requête ; les budgets d’un talent lui sont propres

journal.cli.talent.prepare.segment.missing = { $count ->
    [one] Répertoire de segment introuvable : { $segments }
    [many] Répertoires de segments introuvables : { $segments }
   *[other] Répertoires de segments introuvables : { $segments }
}

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = le talent "{ $name }" déclare "{ $field }" dans son en-tête ; le fournisseur et le modèle de réflexion se règlent uniquement dans Réflexion

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = le talent "{ $name }" déclare { $outbound_approval } dans son en-tête ; ce champ est réservé à la configuration de lancement et ne peut pas venir d’une définition de talent

journal.cli.talent.prepare.talent.name.not.found = talent "{ $name }" introuvable

journal.cli.talent.prepare.talent.request.missing.name = la requête du talent ne contient pas de nom

journal.cli.talent.preview.all.lines = (utilise { $full_flag } pour afficher les { $count } lignes)

journal.cli.talent.preview.banner = Aperçu de ce que ce talent enverrait. L’assemblage est le même qu’en exécution réelle. Le modèle n’est pas appelé.

journal.cli.talent.preview.effective = Prompt utilisé pour : { $talent }

journal.cli.talent.preview.empty = (vide)

journal.cli.talent.preview.instruction = INSTRUCTION

journal.cli.talent.preview.no.day = Aucun jour indiqué, donc cet aperçu ne contient les segments d’aucun jour. Passe { $day_flag } { $day_format } pour les inclure.

journal.cli.talent.preview.omitted = { $count ->
    [one] ... ({ $count } ligne omise)
    [many] ... ({ $count } de lignes omises)
   *[other] ... ({ $count } lignes omises)
}

journal.cli.talent.preview.omitted.legacy = ... ({ $count } lignes omises)

journal.cli.talent.preview.prestep = Impossible d’assembler ce talent pour l’aperçu du prompt : une étape préalable requise est indisponible.

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = Choisis une activité terminée du propriétaire, hors éléments de type anticipated ou cogitate.

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = Choisis un talent configuré pour ce type d’activité.

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = Choisis un talent qui charge les sources de son activité.

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = Choisis un talent qui lit la source de son activité sans étape préalable.

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = Choisis un talent dont l’étape préalable requise est disponible dans l’environnement d’exécution natif.

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = Choisis un talent dont le mode de planification est { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = Choisis un identifiant d’activité enregistré pour le jour et la facette demandés.

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = Choisis une activité avec au moins un segment.

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = Choisis soit { $activity_flag }, soit { $segment_flag }.

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = Corrige l’entrée de l’aperçu de l’activité, puis réessaie : { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = Corrige la configuration du talent : { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = Rends l’activité et le talent sélectionnés admissibles, puis réessaie.

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = Rends le talent sélectionné admissible, puis réessaie.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = Passe { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } et { $activity_flag } ID.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = Passe { $day_flag } { $yyyymmdd } avec { $activity_flag }.

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = Passe { $facet_flag } { $name } avec { $activity_flag }.

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = Supprime les éléments en double portant cet ID pour le jour et la facette demandés.

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = Répare l’intervalle de l’activité pour que chaque segment soit une chaîne non vide.

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = Restaure un fichier d’élément d’activité lisible, puis réessaie : { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = Restaure un répertoire de segment lisible, puis réessaie : { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = Restaure des répertoires de segments lisibles, puis réessaie : { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = Restaure le segment sélectionné de l’activité, puis réessaie.

journal.cli.talent.preview.skipped = Ce talent ne s’exécuterait pas : { $reason }

journal.cli.talent.show.body = corps :

journal.cli.talent.show.body.lines = { $count ->
    [one] { $count } ligne
    [many] { $count } de lignes
   *[other] { $count } lignes
}

journal.cli.talent.show.hook = Le prompt "{ $talent }" est un prompt de hook et ne peut pas être exécuté directement.

journal.cli.talent.show.missing = Prompt introuvable : { $talent }

journal.cli.talent.show.missing.path = Prompt introuvable : { $talent }{ $line_break }  chemin vérifié : { $path }

journal.cli.talent.show.variables = variables :

journal.cli.talent.startup.executable = échec de talent : impossible d’examiner l’exécutable actuel : { $error }

journal.cli.talent.startup.package = échec de talent : impossible de trouver le paquet { $package } installé

journal.cli.talent.work.duration = durée de la source Work non valide : { $error }

journal.cli.talent.work.duration.range = la durée de la source Work est hors limites

journal.cli.talent.work.interval = intervalle de la source Work non valide : { $error }

journal.cli.talent.work.interval.range = l’intervalle de la source Work est hors limites

journal.cli.talent.work.key = segment de la source Work non valide : { $segment }

journal.cli.talent.work.read = impossible de lire les résultats du segment Work : { $error }

journal.cli.talent.work.unavailable = segment de la source Work indisponible : { $day }/{ $segment }

journal.cli.top.crashed.attempts = { $name } (tentatives : { $attempts })

journal.cli.top.crashed.crashed = { $name } (Arrêt inattendu ; tentatives : { $attempts })

journal.cli.top.crashed.heading.attention = Services à vérifier :

journal.cli.top.crashed.heading.crashed = Arrêts inattendus :

journal.cli.top.crashed.retrying = { $name } (Nouvelle tentative en cours ; tentatives : { $attempts })

journal.cli.top.error.apply = échec de l’application au terminal : { $detail }

journal.cli.top.error.journal.config = configuration du journal : { $detail }

journal.cli.top.error.screen = échec de l’ouverture de l’écran du terminal : { $detail }

journal.cli.top.error.stdin.not.tty = stdin n’est pas un terminal

journal.cli.top.error.stdout.not.tty = stdout n’est pas un terminal

journal.cli.top.error.terminal = échec du terminal : { $detail }

journal.cli.top.error.transport = échec du transport : { $detail }

journal.cli.top.error.width = impossible de lire la largeur du terminal : { $detail }

journal.cli.top.error.width.unavailable = largeur du terminal indisponible

journal.cli.top.footer.empty = q: Quitter

journal.cli.top.footer.multi = ↑/↓: Naviguer  q: Quitter


journal.cli.top.header.last.log = Dernier log

journal.cli.top.header.mb = Mo

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = Durée

journal.cli.top.header.service = Service

journal.cli.top.header.task = Tâche

journal.cli.top.header.uptime = Durée active

journal.cli.top.malformed.events = évènements mal formés : { $count } ({ $reason })

journal.cli.top.observe.describe = describe

journal.cli.top.observe.idle = [INACTIF]

journal.cli.top.observe.idle.locked = [INACTIF] verrouillé

journal.cli.top.observe.live.badge = [EN COURS]

journal.cli.top.observe.recent = Récents : { $segments }

journal.cli.top.observe.screencast = enregistrement de l’écran { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
    [one] { $count } image
    [many] { $count } d’images
   *[other] { $count } images
}

journal.cli.top.observe.transcribe = transcribe

journal.cli.top.observe.voice = voix { $hits }

journal.cli.top.queued = en file d’attente : { $commands }

journal.cli.top.reconnecting = (reconnexion en cours)

journal.cli.top.section.observe = Réception

journal.cli.top.section.think = Réflexion

journal.cli.top.section.thinking.health = État de la réflexion

journal.cli.top.task.status.failed = échec

journal.cli.top.task.status.gone = introuvable

journal.cli.top.task.status.ok = ok

journal.cli.top.think.agents = { $total_quantity ->
    [one] exécutions : { $completed }/{ $total }
    [many] exécutions : { $completed }/{ $total }
   *[other] exécutions : { $completed }/{ $total }
}

journal.cli.top.think.last.failed = { $failed } en échec

journal.cli.top.think.last.prefix = Dernière exécution : { $success } sans erreur

journal.cli.top.think.segments = seg { $completed }/{ $total }

journal.cli.top.thinking.checking = (vérification en cours)

journal.cli.top.thinking.unavailable = (état indisponible)

journal.cli.top.title = gestionnaire d’activité de solstone

journal.cli.top.unknown = inconnu

journal.cli.top.waiting.services = (en attente des services)

journal.cli.top.waiting.status = (en attente de l’état)

journal.cli.top.waiting.think = (en attente de la réflexion)

journal.cli.maintenance.backup.prune.skipped.reason = élagage de la sauvegarde : ignoré { $reason_field }{ $reason }

journal.cli.maintenance.backup.taken.over = sauvegarde : une autre copie de ton journal a pris en charge la sauvegarde chiffrée, elle est donc désactivée ici. demande de l’aide avant de reconfigurer la sauvegarde : { $support_link }

journal.cli.offload.stopped.binding.invalid = libération d’espace interrompue : le lien de ton journal vers la sauvegarde chiffrée a été refusé.

journal.cli.offload.stopped.binding.superseded = libération d’espace interrompue : une autre copie de ton journal a repris la sauvegarde chiffrée.

journal.cli.offload.stopped.broker.error = libération d’espace interrompue : le service de sauvegarde exploité par { $company } n’a pas pu traiter la demande.

journal.cli.offload.stopped.broker.unreachable = libération d’espace interrompue : impossible de joindre le service de sauvegarde exploité par { $company }.


journal.cli.depict.input.kind = pas une image : { $path }. rien n’a été modifié. choisis plutôt un fichier image.

journal.cli.describe.input.kind = pas un enregistrement de l’écran ni une image : { $path }. rien n’a été modifié. choisis plutôt un fichier vidéo ou image.

journal.cli.segment.help.move.limits = un enregistrement dont des originaux ont été déplacés vers ta sauvegarde ne peut pas être déplacé tant qu’ils ne sont pas revenus : lance d’abord `{ $command }` avec son jour. une lueur ne peut pas être déplacée vers un nouvel emplacement, seulement là où elle était au départ.

journal.cli.segment.move.held.changed = un autre enregistrement est arrivé après celui-ci au début du déplacement, ou le suivant a été déplacé. rien n’a été modifié. relance la même commande.

journal.cli.segment.move.held.destination = ta sauvegarde détient encore des originaux déplacés depuis un enregistrement à { $path } ; rien ne peut donc y être déplacé. rien n’a été modifié. choisis un autre jour ou une autre heure. si tu ramènes un enregistrement ici, demande d’abord de l’aide, et laisse ta sauvegarde telle quelle d’ici là : ne la désactive pas et ne change pas sa destination.

journal.cli.segment.move.held.source = certains originaux de { $path } ont été déplacés vers ta sauvegarde, et déplacer cet enregistrement l’en couperait. rien n’a été modifié. pour récupérer les originaux de ce jour, lance `{ $command } { $day }`, puis déplace l’enregistrement.

journal.cli.segment.move.held.unknown = une partie du registre de ce que contient ta sauvegarde pour le { $day } est manquante ou illisible ; ton journal ne peut donc pas savoir si cet enregistrement peut être déplacé sans risque. rien n’a été modifié. demande de l’aide pour cela, et laisse ta sauvegarde telle quelle d’ici là : ne la désactive pas et ne change pas sa destination.

journal.cli.segment.relocation.glow = ceci est une lueur, et une lueur ne peut pas être déplacée vers un nouvel emplacement, seulement là où elle était au départ. rien n’a été modifié.

journal.cli.segment.relocation.successor = l’enregistrement suivant ne suit plus celui-ci ; il a donc été laissé tel quel

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = libération d’espace interrompue : la sauvegarde chiffrée n’est pas activée dans le portail des services.

journal.cli.talent.hook.week.arguments = utilise think --weekly avec une seule date --day.

journal.cli.talent.hook.week.changed = le premier jour de la semaine a changé. vérifie le pays dans les paramètres avant de relancer la tâche hebdomadaire.

journal.cli.talent.hook.week.repair = cette correction hebdomadaire n’est plus en attente. vérifie la page enregistrée avant de demander une autre correction.

journal.cli.talent.hook.week.start = { $day } tombe en cours de semaine. utilise { $start } comme premier jour ou vérifie le pays dans les paramètres.

journal.cli.talent.hook.week.unreadable = ton journal n’a pas pu vérifier la semaine enregistrée pour { $day }. vérifie les fichiers dans reflections/weekly avant de réessayer.

journal.cli.talent.hook.week.wait = ton journal n’a pas pu mettre à jour la semaine qui commence par { $day }. vérifie la page enregistrée et toute correction en attente avant de réessayer.
