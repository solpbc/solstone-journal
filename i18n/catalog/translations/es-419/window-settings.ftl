journal.window.local.access.instruction.other = abre tu diario desde la app del diario en una mac, o ejecuta { $open_command } en una terminal.

journal.window.local.access.instruction.windows = si este diario es tuyo, ábrelo desde la app del diario, o ejecuta { $open_command } en una terminal.

journal.window.network.address.home.invalid.port = usa la dirección en la que tu diario es accesible, con el puerto { $port }: una de tu propia red, como 192.168.1.44:{ $port }, o una dirección pública que hayas configurado.

journal.window.network.client.last.added.at = se agregó por última vez { $timestamp }

journal.window.network.delivery.checkin.never = nunca

journal.window.network.device.forget.confirm = ¿olvidar { $device_name }? tendrá que vincularse de nuevo para agregar algo.

journal.window.network.device.refusal.that.device.couldn.t.be.forgotten = no se pudo olvidar ese dispositivo.

journal.window.network.device.refusal.that.device.couldn.t.be.forgotten.variant2 = no se pudo olvidar ese dispositivo. es posible que no se pueda conectar con tu diario.

journal.window.network.device.refusal.that.device.couldn.t.be.removed = no se pudo quitar ese dispositivo. es posible que no se pueda conectar con tu diario.

journal.window.network.pair.network.expiry = este dispositivo debe estar en tu red o tu VPN para vincularse. vence en { $remaining_time }.

journal.window.network.pair.public.address.expiry = este enlace de vinculación usa tu dirección pública. vence en { $remaining_time }.

journal.window.network.pair.relay.expiry = este enlace permite vincular por tu red privada, así que el dispositivo puede estar en cualquier lugar. vence en { $remaining_time }.

journal.window.network.pair.success.named.device = "{ $device_name }" ahora puede conectar con tu diario

journal.window.network.pair.this.computer.expiry = este enlace solo funciona para la app de solstone en esta computadora. vence en { $remaining_time }.

journal.window.network.private.link.disable.keep = mantenerla activada

journal.window.network.unpair.body.named = { $device_name } pierde el acceso de inmediato. la sincronización de la fototeca y las notificaciones de ese dispositivo se detienen hasta que lo vuelvas a vincular. lo que todavía no llegó a tu diario se queda solo en el dispositivo. los recuerdos que ya están en tu diario quedan a salvo.

journal.window.network.unpair.cancel = mantener la vinculación

journal.window.network.unpair.named.device = ¿desvincular '{ $device_name }'?

journal.window.network.unpair.unnamed.device = ¿desvincular 'este dispositivo'?

journal.window.network.window.state.text.app = app

journal.window.network.window.state.text.platform = plataforma

journal.window.not.found.detail = No se encontró la URL solicitada en el servidor. Si escribiste la URL a mano, revisa cómo la escribiste y vuelve a intentarlo, por favor.

journal.window.not.found.heading = No encontrado

journal.window.not.found.title = 404 No encontrado

journal.window.settings.accessible.name.icon.picker.tabs = tipo de ícono

journal.window.settings.button.label.apply = aplicar

journal.window.settings.button.label.change = cambiar

journal.window.settings.button.label.emoji = emoji

journal.window.settings.button.label.icons = íconos

journal.window.settings.button.label.no.icon = sin ícono

journal.window.settings.button.label.no.icon.dot.only = sin ícono (solo el punto)

journal.window.settings.button.label.notices = notificaciones

journal.window.settings.config.detail.owner.name.invalid = escribe tu nombre como texto sin formato.

journal.window.settings.config.detail.owner.name.placeholder = escribe un nombre por el que te conozcan, no una etiqueta genérica. tu diario lo usa para distinguirte de otras personas.

journal.window.settings.credentials.environment.unconfigured = { $environment_variable }{ $slot1 }sin configurar.

journal.window.settings.faces.state.off.note = las fotos de perfil están ocultas y no se detectan rostros nuevos. no se borró nada. vuelve a activar esta opción cuando quieras para mostrarlas de nuevo.

journal.window.settings.faces.state.on.note = al desactivar esta opción, se ocultan en todo tu diario las fotos de perfil elegidas y se dejan de detectar rostros nuevos. no se borra nada.

journal.window.settings.facet.mute.scope.note = si silencias esta faceta, los momentos nuevos dejan de ir aquí y la faceta desaparece de las vistas predeterminadas y las pistas. tus momentos y notas anteriores se quedan.

journal.window.settings.facet.mute.toast = se silenció "{ $facet }". se conservan el historial y las notas, y no se agregarán momentos nuevos aquí.

journal.window.settings.facet.mute.toast.unmute = dejar de silenciar

journal.window.settings.facet.receipt.erase.failed = no se pudo borrar esa faceta

journal.window.settings.facet.receipt.erased = faceta borrada de tu diario

journal.window.settings.facet.receipt.recover.failed = no se pudo recuperar esa faceta

journal.window.settings.facet.receipt.recovered = faceta recuperada

journal.window.settings.field.label.journal.language = idioma de tu diario

journal.window.settings.field.label.or.paste.any.emoji = o pegar cualquier emoji

journal.window.settings.field.label.search.emoji = buscar emoji

journal.window.settings.field.placeholder.facet.description.example = p. ej. trabajo para el cliente acme: reuniones, revisión de código y facturas. excluye el correo personal

journal.window.settings.field.placeholder.search.emoji.by.keyword = buscar emoji por palabra clave...

journal.window.settings.field.placeholder.search.icons.by.name.or.topic = buscar íconos por nombre o tema...

journal.window.settings.garmin.facet.one.time.note = solo puedes elegir una vez. fija la faceta predeterminada para los datos de cuerpo de Garmin que lleguen en adelante y para otras importaciones de cuerpo. después no se puede cambiar en la configuración. si no eliges una faceta, los datos nuevos de cuerpo solo aparecen en la búsqueda y en cuerpo. quedan fuera de las actividades y de los agentes con acceso limitado a facetas.

journal.window.settings.garmin.facet.use.named = usar la faceta "{ $facet }"

journal.window.settings.garmin.facet.use.none = no usar una faceta

journal.window.settings.granola.attention.meeting.count = { $quantity ->
        [one] la reunión que ya está en tu diario se conserva.
        [many] las { $meetings } reuniones que ya están en tu diario permanecen.
       *[other] las { $meetings } reuniones que ya están en tu diario permanecen.
    }

journal.window.settings.granola.clock.hours.ago = { $quantity ->
        [one] hace 1 hora
        [many] hace { $hours } horas
       *[other] hace { $hours } horas
    }

journal.window.settings.granola.clock.minutes.ago = { $quantity ->
        [one] hace { $minutes } min
        [many] hace { $minutes } min
       *[other] hace { $minutes } min
    }

journal.window.settings.granola.disconnected.meeting.count = { $quantity ->
        [one] la reunión de { $provider } se conserva en tu diario.
        [many] las { $meetings } reuniones de { $provider } permanecen en tu diario.
       *[other] las { $meetings } reuniones de { $provider } permanecen en tu diario.
    }

journal.window.settings.granola.disconnected.reconnect = vuelve a conectarte para mantenerlas al día. ninguna reunión se importa dos veces.

journal.window.settings.granola.disconnected.status = desconectado.

journal.window.settings.granola.guide.connectors = elige { $connectors }, luego { $personal_keys } en API.

journal.window.settings.granola.guide.create.key = haz clic en { $create_key }, marca { $personal_notes }, y haz clic en { $generate_key }.

journal.window.settings.granola.guide.paste.key = copia la clave, que empieza con { $key_prefix }, y pégala abajo.

journal.window.settings.granola.guide.settings = haz clic en el nombre de tu espacio de trabajo, abajo a la izquierda, y luego en { $settings }.

journal.window.settings.granola.progress.intro = importando tus reuniones de { $source }.

journal.window.settings.granola.progress.meeting.count = { $quantity ->
        [one] 1 reunión hasta ahora.
        [many] { $meetings } reuniones hasta ahora.
       *[other] { $meetings } reuniones hasta ahora.
    }

journal.window.settings.group.label.notices = notificaciones

journal.window.settings.journal.language.help = tu diario usa este idioma para sus textos y resúmenes. lo que ya está escrito queda como está, y las citas y las transcripciones no se traducen. el idioma de estas pantallas no cambia.

journal.window.settings.journal.language.saved = guardado. lo próximo que escriba tu diario estará en este idioma.

journal.window.settings.local.access.bookmark.address = un marcador a{ $slot1 }{ $journal_address }{ $slot2 }abre una página que te pide abrir tu diario desde la app del diario o con el comando solstone journal open. este navegador conserva el acceso hasta que tu diario se reinicie. cualquier otro navegador necesita un nuevo enlace de un solo uso.

journal.window.settings.local.access.open.address = abierto: cualquier persona que use la computadora de tu diario, y cualquier programa que se ejecute en ella, puede abrir tu diario en{ $slot1 }{ $journal_address }.

journal.window.settings.logs.class.awareness = registros de actividad en segundo plano

journal.window.settings.logs.class.chronicle.health = registros del estado del diario

journal.window.settings.logs.class.chronicle.task.log = registros de tareas diarias

journal.window.settings.logs.class.cogitate.history = caché de razonamiento

journal.window.settings.logs.class.config.actions = registros de cambios en la configuración

journal.window.settings.logs.class.facet = registros de actividad de facetas

journal.window.settings.logs.class.health.diagnostic = registros de diagnóstico

journal.window.settings.logs.class.incomplete.answers = registros de respuestas incompletas

journal.window.settings.logs.class.local.inference = registros del modelo local

journal.window.settings.logs.class.oplog.retention = registros de operaciones terminadas

journal.window.settings.logs.class.pruning.runs = registros de limpiezas anteriores

journal.window.settings.logs.class.root.task.log = registros de tareas del diario

journal.window.settings.logs.class.supervisor = registros de servicios en segundo plano

journal.window.settings.logs.class.talent.day.index = registros diarios de razonamiento

journal.window.settings.logs.class.talent.run = registros de ejecuciones de razonamiento

journal.window.settings.logs.class.tokens = registros de uso de tokens

journal.window.settings.logs.directory.count = { $quantity ->
      [one] { $count } directorio de caché
      [many] { $count } directorios de caché
     *[other] { $count } directorios de caché
    }

journal.window.settings.logs.file.count = { $quantity ->
      [one] { $count } archivo
      [many] { $count } archivos
     *[other] { $count } archivos
    }

journal.window.settings.logs.fold.body = registros de diagnóstico y de servicios, registros de tareas, registros de actividad de facetas, historial de configuración, registros de uso de tokens, registros y caché de razonamiento y otros registros operativos.

journal.window.settings.logs.fold.summary = qué se borra con los registros anteriores

journal.window.settings.logs.preview.file.and.directory.count = { $quantity ->
      [one] { $files } archivo de registro operativo y { $directory_quantity ->
      [one] { $directories } directorio de caché
      [many] { $directories } directorios de caché
     *[other] { $directories } directorios de caché
    } ({ $bytes } B) se eliminarían.
      [many] { $files } archivos de registro operativo y { $directory_quantity ->
      [one] { $directories } directorio de caché
      [many] { $directories } directorios de caché
     *[other] { $directories } directorios de caché
    } ({ $bytes } B) se eliminarían.
     *[other] { $files } archivos de registro operativo y { $directory_quantity ->
      [one] { $directories } directorio de caché
      [many] { $directories } directorios de caché
     *[other] { $directories } directorios de caché
    } ({ $bytes } B) se eliminarían.
    }

journal.window.settings.logs.preview.retention.compacted.count = { $quantity ->
      [one] { $lines } línea del registro de retención se compactaría ({ $bytes } B).
      [many] { $lines } líneas del registro de retención se compactarían ({ $bytes } B).
     *[other] { $lines } líneas del registro de retención se compactarían ({ $bytes } B).
    }

journal.window.settings.logs.result.file.and.directory.count = { $quantity ->
      [one] { $files } archivo de registro operativo y { $directory_quantity ->
      [one] { $directories } directorio de caché
      [many] { $directories } directorios de caché
     *[other] { $directories } directorios de caché
    } ({ $bytes } B) se eliminaron.
      [many] { $files } archivos de registro operativo y { $directory_quantity ->
      [one] { $directories } directorio de caché
      [many] { $directories } directorios de caché
     *[other] { $directories } directorios de caché
    } ({ $bytes } B) se eliminaron.
     *[other] { $files } archivos de registro operativo y { $directory_quantity ->
      [one] { $directories } directorio de caché
      [many] { $directories } directorios de caché
     *[other] { $directories } directorios de caché
    } ({ $bytes } B) se eliminaron.
    }

journal.window.settings.logs.result.retention.compacted.count = { $quantity ->
      [one] { $lines } línea del registro de retención se compactó ({ $bytes } B).
      [many] { $lines } líneas del registro de retención se compactaron ({ $bytes } B).
     *[other] { $lines } líneas del registro de retención se compactaron ({ $bytes } B).
    }

journal.window.settings.logs.skipped.count = { $quantity ->
      [one] { $count } omitido
      [many] { $count } omitidos
     *[other] { $count } omitidos
    }

journal.window.settings.option.label.notices = notificaciones

journal.window.settings.plaud.response.credentials.unreadable = tu diario no pudo leer tu acceso guardado de { $provider }. inicia sesión de nuevo o revisa el almacenamiento de tu diario.

journal.window.settings.removal.history.action.backup.erase = { $presentation ->
    *[none-plain] se quitó de tus copias de seguridad
     [none-erasing] se quitó de tus copias de seguridad, borrando lo que estaba en el camino
     [none-except] se quitó de tus copias de seguridad, excepto notas en facetas que ya no están en tu diario
     [none-both] se quitó de tus copias de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se quitó de tus copias de seguridad en la vista recuerdos
     [transcripts-erasing] se quitó de tus copias de seguridad en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se quitó de tus copias de seguridad en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se quitó de tus copias de seguridad en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se quitó de tus copias de seguridad en la vista del cuerpo
     [body-erasing] se quitó de tus copias de seguridad en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se quitó de tus copias de seguridad en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se quitó de tus copias de seguridad en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se quitó de tus copias de seguridad en la vista de importaciones
     [import-erasing] se quitó de tus copias de seguridad en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se quitó de tus copias de seguridad en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se quitó de tus copias de seguridad en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se quitó de tus copias de seguridad en la vista de entidades
     [entities-erasing] se quitó de tus copias de seguridad en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se quitó de tus copias de seguridad en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se quitó de tus copias de seguridad en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se quitó de tus copias de seguridad en la configuración
     [settings-erasing] se quitó de tus copias de seguridad en la configuración, borrando lo que estaba en el camino
     [settings-except] se quitó de tus copias de seguridad en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se quitó de tus copias de seguridad en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se quitó de tus copias de seguridad en la vista de hoy
     [home-erasing] se quitó de tus copias de seguridad en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se quitó de tus copias de seguridad en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se quitó de tus copias de seguridad en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se quitó de tus copias de seguridad
     [backup-erasing] se quitó de tus copias de seguridad, borrando lo que estaba en el camino
     [backup-except] se quitó de tus copias de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se quitó de tus copias de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se quitó de tus copias de seguridad en la vista de agentes
     [agents-erasing] se quitó de tus copias de seguridad en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se quitó de tus copias de seguridad en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se quitó de tus copias de seguridad en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se quitó de tus copias de seguridad en la vista de actividades
     [activities-erasing] se quitó de tus copias de seguridad en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se quitó de tus copias de seguridad en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se quitó de tus copias de seguridad en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se quitó de tus copias de seguridad en la vista de hablantes
     [speakers-erasing] se quitó de tus copias de seguridad en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se quitó de tus copias de seguridad en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se quitó de tus copias de seguridad en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se quitó de tus copias de seguridad desde la línea de comandos
     [cli-erasing] se quitó de tus copias de seguridad desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se quitó de tus copias de seguridad desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se quitó de tus copias de seguridad desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.backup.erase.partly = { $presentation ->
    *[none-plain] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [none-erasing] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [none-except] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [none-both] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [transcripts-plain] en la vista recuerdos, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [transcripts-erasing] en la vista recuerdos, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [transcripts-except] en la vista recuerdos, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [transcripts-both] en la vista recuerdos, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [body-plain] en la vista del cuerpo, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [body-erasing] en la vista del cuerpo, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [body-except] en la vista del cuerpo, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [body-both] en la vista del cuerpo, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [import-plain] en la vista de importaciones, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [import-erasing] en la vista de importaciones, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [import-except] en la vista de importaciones, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [import-both] en la vista de importaciones, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [entities-plain] en la vista de entidades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [entities-erasing] en la vista de entidades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [entities-except] en la vista de entidades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [entities-both] en la vista de entidades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [settings-plain] desde "configuración" se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [settings-erasing] desde "configuración" se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [settings-except] desde "configuración" se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [settings-both] desde "configuración" se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [home-plain] se quitó de tus copias de seguridad en la vista de hoy, excepto de algunas copias más antiguas que todavía lo conservan
     [home-erasing] se quitó de tus copias de seguridad en la vista de hoy, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [home-except] se quitó de tus copias de seguridad en la vista de hoy, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [home-both] se quitó de tus copias de seguridad en la vista de hoy, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [backup-plain] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [backup-erasing] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [backup-except] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [backup-both] se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [agents-plain] en la vista de agentes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [agents-erasing] en la vista de agentes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [agents-except] en la vista de agentes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [agents-both] en la vista de agentes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [activities-plain] en la vista de actividades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [activities-erasing] en la vista de actividades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [activities-except] en la vista de actividades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [activities-both] en la vista de actividades, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [speakers-plain] en la vista de hablantes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [speakers-erasing] en la vista de hablantes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [speakers-except] en la vista de hablantes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [speakers-both] en la vista de hablantes, se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [cli-plain] desde la línea de comandos se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan
     [cli-erasing] desde la línea de comandos se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación
     [cli-except] desde la línea de comandos se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. quedan fuera las notas de las facetas que ya no están en tu diario
     [cli-both] desde la línea de comandos se quitó de tus copias de seguridad, excepto de algunas copias más antiguas que todavía lo conservan. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.backup.erase.shared = { $presentation ->
    *[none-plain] se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [none-erasing] se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [none-except] se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [none-both] se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [transcripts-plain] en la vista recuerdos, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [transcripts-erasing] en la vista recuerdos, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [transcripts-except] en la vista recuerdos, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [transcripts-both] en la vista recuerdos, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [body-plain] en la vista del cuerpo, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [body-erasing] en la vista del cuerpo, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [body-except] en la vista del cuerpo, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [body-both] en la vista del cuerpo, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [import-plain] en la vista de importaciones, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [import-erasing] en la vista de importaciones, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [import-except] en la vista de importaciones, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [import-both] en la vista de importaciones, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [entities-plain] en la vista de entidades, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [entities-erasing] en la vista de entidades, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [entities-except] en la vista de entidades, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [entities-both] en la vista de entidades, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [settings-plain] desde "configuración" se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [settings-erasing] desde "configuración" se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [settings-except] desde "configuración" se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [settings-both] desde "configuración" se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [home-plain] se quitó de tus copias de seguridad en la vista de hoy · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [home-erasing] se quitó de tus copias de seguridad en la vista de hoy. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [home-except] se quitó de tus copias de seguridad en la vista de hoy. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [home-both] se quitó de tus copias de seguridad en la vista de hoy. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [backup-plain] se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [backup-erasing] se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [backup-except] se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [backup-both] se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [agents-plain] en la vista de agentes, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [agents-erasing] en la vista de agentes, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [agents-except] en la vista de agentes, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [agents-both] en la vista de agentes, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [activities-plain] en la vista de actividades, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [activities-erasing] en la vista de actividades, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [activities-except] en la vista de actividades, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [activities-both] en la vista de actividades, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [speakers-plain] en la vista de hablantes, se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [speakers-erasing] en la vista de hablantes, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [speakers-except] en la vista de hablantes, se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [speakers-both] en la vista de hablantes, se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [cli-plain] desde la línea de comandos se quitó de tus copias de seguridad · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [cli-erasing] desde la línea de comandos se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [cli-except] desde la línea de comandos se quitó de tus copias de seguridad. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
     [cli-both] desde la línea de comandos se quitó de tus copias de seguridad. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario · una parte idéntica a algo que conservaste se queda como parte de ese contenido
    }

journal.window.settings.removal.history.action.backup.erase.stays = { $presentation ->
    *[none-plain] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [none-erasing] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [none-except] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [none-both] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [transcripts-plain] en la vista recuerdos, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [transcripts-erasing] en la vista recuerdos, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [transcripts-except] en la vista recuerdos, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [transcripts-both] en la vista recuerdos, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [body-plain] en la vista del cuerpo, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [body-erasing] en la vista del cuerpo, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [body-except] en la vista del cuerpo, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [body-both] en la vista del cuerpo, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [import-plain] en la vista de importaciones, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [import-erasing] en la vista de importaciones, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [import-except] en la vista de importaciones, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [import-both] en la vista de importaciones, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [entities-plain] en la vista de entidades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [entities-erasing] en la vista de entidades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [entities-except] en la vista de entidades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [entities-both] en la vista de entidades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [settings-plain] desde "configuración" se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [settings-erasing] desde "configuración" se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [settings-except] desde "configuración" se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [settings-both] desde "configuración" se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [home-plain] se quitó de tus copias de seguridad en la vista de hoy, pero puede que queden copias en el almacenamiento
     [home-erasing] se quitó de tus copias de seguridad en la vista de hoy, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [home-except] se quitó de tus copias de seguridad en la vista de hoy, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [home-both] se quitó de tus copias de seguridad en la vista de hoy, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [backup-plain] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [backup-erasing] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [backup-except] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [backup-both] se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [agents-plain] en la vista de agentes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [agents-erasing] en la vista de agentes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [agents-except] en la vista de agentes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [agents-both] en la vista de agentes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [activities-plain] en la vista de actividades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [activities-erasing] en la vista de actividades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [activities-except] en la vista de actividades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [activities-both] en la vista de actividades, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [speakers-plain] en la vista de hablantes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [speakers-erasing] en la vista de hablantes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [speakers-except] en la vista de hablantes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [speakers-both] en la vista de hablantes, se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [cli-plain] desde la línea de comandos se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento
     [cli-erasing] desde la línea de comandos se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación
     [cli-except] desde la línea de comandos se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. quedan fuera las notas de las facetas que ya no están en tu diario
     [cli-both] desde la línea de comandos se quitó de tus copias de seguridad, pero puede que queden copias en el almacenamiento. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.backup.off = { $presentation ->
    *[none-plain] se eliminó cuando desactivaste la copia de seguridad
     [none-erasing] se eliminó cuando desactivaste la copia de seguridad, borrando lo que estaba en el camino
     [none-except] se eliminó cuando desactivaste la copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [none-both] se eliminó cuando desactivaste la copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se eliminó cuando desactivaste la copia de seguridad en la vista recuerdos
     [transcripts-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se eliminó cuando desactivaste la copia de seguridad en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se eliminó cuando desactivaste la copia de seguridad en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se eliminó cuando desactivaste la copia de seguridad en la vista del cuerpo
     [body-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se eliminó cuando desactivaste la copia de seguridad en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se eliminó cuando desactivaste la copia de seguridad en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se eliminó cuando desactivaste la copia de seguridad en la vista de importaciones
     [import-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se eliminó cuando desactivaste la copia de seguridad en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se eliminó cuando desactivaste la copia de seguridad en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se eliminó cuando desactivaste la copia de seguridad en la vista de entidades
     [entities-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se eliminó cuando desactivaste la copia de seguridad en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se eliminó cuando desactivaste la copia de seguridad en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se eliminó cuando desactivaste la copia de seguridad en la configuración
     [settings-erasing] se eliminó cuando desactivaste la copia de seguridad en la configuración, borrando lo que estaba en el camino
     [settings-except] se eliminó cuando desactivaste la copia de seguridad en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se eliminó cuando desactivaste la copia de seguridad en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se eliminó cuando desactivaste la copia de seguridad en la vista de hoy
     [home-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se eliminó cuando desactivaste la copia de seguridad en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se eliminó cuando desactivaste la copia de seguridad en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se eliminó cuando desactivaste la copia de seguridad
     [backup-erasing] se eliminó cuando desactivaste la copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se eliminó cuando desactivaste la copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se eliminó cuando desactivaste la copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se eliminó cuando desactivaste la copia de seguridad en la vista de agentes
     [agents-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se eliminó cuando desactivaste la copia de seguridad en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se eliminó cuando desactivaste la copia de seguridad en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se eliminó cuando desactivaste la copia de seguridad en la vista de actividades
     [activities-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se eliminó cuando desactivaste la copia de seguridad en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se eliminó cuando desactivaste la copia de seguridad en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se eliminó cuando desactivaste la copia de seguridad en la vista de hablantes
     [speakers-erasing] se eliminó cuando desactivaste la copia de seguridad en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se eliminó cuando desactivaste la copia de seguridad en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se eliminó cuando desactivaste la copia de seguridad en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se eliminó cuando desactivaste la copia de seguridad desde la línea de comandos
     [cli-erasing] se eliminó cuando desactivaste la copia de seguridad desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se eliminó cuando desactivaste la copia de seguridad desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se eliminó cuando desactivaste la copia de seguridad desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.facet.merge = { $presentation ->
    *[none-plain] se fusionó en otra faceta
     [none-erasing] se fusionó en otra faceta, borrando lo que estaba en el camino
     [none-except] se fusionó en otra faceta, excepto notas en facetas que ya no están en tu diario
     [none-both] se fusionó en otra faceta, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se fusionó en otra faceta en la vista recuerdos
     [transcripts-erasing] se fusionó en otra faceta en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se fusionó en otra faceta en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se fusionó en otra faceta en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se fusionó en otra faceta en la vista del cuerpo
     [body-erasing] se fusionó en otra faceta en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se fusionó en otra faceta en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se fusionó en otra faceta en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se fusionó en otra faceta en la vista de importaciones
     [import-erasing] se fusionó en otra faceta en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se fusionó en otra faceta en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se fusionó en otra faceta en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se fusionó en otra faceta en la vista de entidades
     [entities-erasing] se fusionó en otra faceta en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se fusionó en otra faceta en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se fusionó en otra faceta en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se fusionó en otra faceta en la configuración
     [settings-erasing] se fusionó en otra faceta en la configuración, borrando lo que estaba en el camino
     [settings-except] se fusionó en otra faceta en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se fusionó en otra faceta en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se fusionó en otra faceta en la vista de hoy
     [home-erasing] se fusionó en otra faceta en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se fusionó en otra faceta en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se fusionó en otra faceta en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se fusionó en otra faceta en la vista de copia de seguridad
     [backup-erasing] se fusionó en otra faceta en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se fusionó en otra faceta en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se fusionó en otra faceta en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se fusionó en otra faceta en la vista de agentes
     [agents-erasing] se fusionó en otra faceta en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se fusionó en otra faceta en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se fusionó en otra faceta en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se fusionó en otra faceta en la vista de actividades
     [activities-erasing] se fusionó en otra faceta en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se fusionó en otra faceta en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se fusionó en otra faceta en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se fusionó en otra faceta en la vista de hablantes
     [speakers-erasing] se fusionó en otra faceta en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se fusionó en otra faceta en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se fusionó en otra faceta en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se fusionó en otra faceta desde la línea de comandos
     [cli-erasing] se fusionó en otra faceta desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se fusionó en otra faceta desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se fusionó en otra faceta desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.finish.stopped = { $presentation ->
    *[none-plain] se terminó de eliminar
     [none-erasing] se terminó de eliminar, borrando lo que estaba en el camino
     [none-except] se terminó de eliminar, excepto notas en facetas que ya no están en tu diario
     [none-both] se terminó de eliminar, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se terminó de eliminar en la vista recuerdos
     [transcripts-erasing] se terminó de eliminar en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se terminó de eliminar en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se terminó de eliminar en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se terminó de eliminar en la vista del cuerpo
     [body-erasing] se terminó de eliminar en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se terminó de eliminar en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se terminó de eliminar en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se terminó de eliminar en la vista de importaciones
     [import-erasing] se terminó de eliminar en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se terminó de eliminar en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se terminó de eliminar en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se terminó de eliminar en la vista de entidades
     [entities-erasing] se terminó de eliminar en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se terminó de eliminar en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se terminó de eliminar en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se terminó de eliminar en la configuración
     [settings-erasing] se terminó de eliminar en la configuración, borrando lo que estaba en el camino
     [settings-except] se terminó de eliminar en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se terminó de eliminar en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se terminó de eliminar en la vista de originales
     [home-erasing] se terminó de eliminar en la vista de originales, borrando lo que estaba en el camino
     [home-except] se terminó de eliminar en la vista de originales, excepto notas en facetas que ya no están en tu diario
     [home-both] se terminó de eliminar en la vista de originales, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se terminó de eliminar en la vista de copia de seguridad
     [backup-erasing] se terminó de eliminar en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se terminó de eliminar en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se terminó de eliminar en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se terminó de eliminar en la vista de agentes
     [agents-erasing] se terminó de eliminar en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se terminó de eliminar en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se terminó de eliminar en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se terminó de eliminar en la vista de actividades
     [activities-erasing] se terminó de eliminar en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se terminó de eliminar en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se terminó de eliminar en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se terminó de eliminar en la vista de hablantes
     [speakers-erasing] se terminó de eliminar en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se terminó de eliminar en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se terminó de eliminar en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se terminó de eliminar desde la línea de comandos
     [cli-erasing] se terminó de eliminar desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se terminó de eliminar desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se terminó de eliminar desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.originals.release = { $presentation ->
    *[none-plain] se quitó después de que lo aprobaste
     [none-erasing] se quitó después de que lo aprobaste, borrando lo que estaba en el camino
     [none-except] se quitó después de que lo aprobaste, excepto notas en facetas que ya no están en tu diario
     [none-both] se quitó después de que lo aprobaste, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se quitó después de que lo aprobaste en la vista recuerdos
     [transcripts-erasing] se quitó después de que lo aprobaste en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se quitó después de que lo aprobaste en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se quitó después de que lo aprobaste en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se quitó después de que lo aprobaste en la vista del cuerpo
     [body-erasing] se quitó después de que lo aprobaste en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se quitó después de que lo aprobaste en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se quitó después de que lo aprobaste en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se quitó después de que lo aprobaste en la vista de importaciones
     [import-erasing] se quitó después de que lo aprobaste en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se quitó después de que lo aprobaste en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se quitó después de que lo aprobaste en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se quitó después de que lo aprobaste en la vista de entidades
     [entities-erasing] se quitó después de que lo aprobaste en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se quitó después de que lo aprobaste en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se quitó después de que lo aprobaste en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se quitó después de que lo aprobaste en la configuración
     [settings-erasing] se quitó después de que lo aprobaste en la configuración, borrando lo que estaba en el camino
     [settings-except] se quitó después de que lo aprobaste en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se quitó después de que lo aprobaste en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se quitó después de que lo aprobaste en la vista de originales
     [home-erasing] se quitó después de que lo aprobaste en la vista de originales, borrando lo que estaba en el camino
     [home-except] se quitó después de que lo aprobaste en la vista de originales, excepto notas en facetas que ya no están en tu diario
     [home-both] se quitó después de que lo aprobaste en la vista de originales, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se quitó después de que lo aprobaste en la vista de copia de seguridad
     [backup-erasing] se quitó después de que lo aprobaste en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se quitó después de que lo aprobaste en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se quitó después de que lo aprobaste en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se quitó después de que lo aprobaste en la vista de agentes
     [agents-erasing] se quitó después de que lo aprobaste en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se quitó después de que lo aprobaste en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se quitó después de que lo aprobaste en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se quitó después de que lo aprobaste en la vista de actividades
     [activities-erasing] se quitó después de que lo aprobaste en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se quitó después de que lo aprobaste en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se quitó después de que lo aprobaste en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se quitó después de que lo aprobaste en la vista de hablantes
     [speakers-erasing] se quitó después de que lo aprobaste en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se quitó después de que lo aprobaste en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se quitó después de que lo aprobaste en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se quitó después de que lo aprobaste desde la línea de comandos
     [cli-erasing] se quitó después de que lo aprobaste desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se quitó después de que lo aprobaste desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se quitó después de que lo aprobaste desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.other = { $presentation ->
    *[none-plain] se quitó
     [none-erasing] se quitó, borrando lo que estaba en el camino
     [none-except] se quitó, excepto notas en facetas que ya no están en tu diario
     [none-both] se quitó, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se quitó en la vista recuerdos
     [transcripts-erasing] se quitó en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se quitó en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se quitó en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se quitó en la vista del cuerpo
     [body-erasing] se quitó en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se quitó en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se quitó en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se quitó en la vista de importaciones
     [import-erasing] se quitó en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se quitó en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se quitó en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se quitó en la vista de entidades
     [entities-erasing] se quitó en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se quitó en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se quitó en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se quitó en la configuración
     [settings-erasing] se quitó en la configuración, borrando lo que estaba en el camino
     [settings-except] se quitó en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se quitó en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se quitó en la vista de hoy
     [home-erasing] se quitó en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se quitó en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se quitó en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se quitó en la vista de copia de seguridad
     [backup-erasing] se quitó en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se quitó en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se quitó en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se quitó en la vista de agentes
     [agents-erasing] se quitó en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se quitó en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se quitó en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se quitó en la vista de actividades
     [activities-erasing] se quitó en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se quitó en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se quitó en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se quitó en la vista de hablantes
     [speakers-erasing] se quitó en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se quitó en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se quitó en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se quitó desde la línea de comandos
     [cli-erasing] se quitó desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se quitó desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se quitó desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.segment.delete = { $presentation ->
    *[none-plain] se eliminó
     [none-erasing] se eliminó, borrando lo que estaba en el camino
     [none-except] se eliminó, excepto notas en facetas que ya no están en tu diario
     [none-both] se eliminó, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se eliminó en la vista recuerdos
     [transcripts-erasing] se eliminó en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se eliminó en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se eliminó en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se eliminó en la vista del cuerpo
     [body-erasing] se eliminó en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se eliminó en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se eliminó en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se eliminó en la vista de importaciones
     [import-erasing] se eliminó en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se eliminó en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se eliminó en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se eliminó en la vista de entidades
     [entities-erasing] se eliminó en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se eliminó en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se eliminó en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se eliminó en la configuración
     [settings-erasing] se eliminó en la configuración, borrando lo que estaba en el camino
     [settings-except] se eliminó en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se eliminó en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se eliminó en la vista de hoy
     [home-erasing] se eliminó en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se eliminó en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se eliminó en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se eliminó en la vista de copia de seguridad
     [backup-erasing] se eliminó en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se eliminó en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se eliminó en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se eliminó en la vista de agentes
     [agents-erasing] se eliminó en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se eliminó en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se eliminó en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se eliminó en la vista de actividades
     [activities-erasing] se eliminó en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se eliminó en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se eliminó en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se eliminó en la vista de hablantes
     [speakers-erasing] se eliminó en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se eliminó en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se eliminó en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se eliminó desde la línea de comandos
     [cli-erasing] se eliminó desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se eliminó desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se eliminó desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.speakers.wipe = { $presentation ->
    *[none-plain] se vació
     [none-erasing] se vació, borrando lo que estaba en el camino
     [none-except] se vació, excepto notas en facetas que ya no están en tu diario
     [none-both] se vació, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se vació en la vista recuerdos
     [transcripts-erasing] se vació en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se vació en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se vació en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se vació en la vista del cuerpo
     [body-erasing] se vació en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se vació en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se vació en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se vació en la vista de importaciones
     [import-erasing] se vació en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se vació en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se vació en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se vació en la vista de entidades
     [entities-erasing] se vació en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se vació en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se vació en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se vació en la configuración
     [settings-erasing] se vació en la configuración, borrando lo que estaba en el camino
     [settings-except] se vació en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se vació en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se vació en la vista de hoy
     [home-erasing] se vació en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se vació en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se vació en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se vació en la vista de copia de seguridad
     [backup-erasing] se vació en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se vació en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se vació en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se vació en la vista de agentes
     [agents-erasing] se vació en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se vació en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se vació en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se vació en la vista de actividades
     [activities-erasing] se vació en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se vació en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se vació en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se vació en la vista de hablantes
     [speakers-erasing] se vació en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se vació en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se vació en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se vació desde la línea de comandos
     [cli-erasing] se vació desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se vació desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se vació desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.action.voice.only.release =
    { $presentation ->
    *[none-plain] se quitó porque "dejar fuera otras voces" estaba activado
     [none-erasing] se quitó porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [none-except] se quitó porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [none-both] se quitó porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se quitó en la vista recuerdos porque "dejar fuera otras voces" estaba activado
     [transcripts-erasing] se quitó en la vista recuerdos porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [transcripts-except] se quitó en la vista recuerdos porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se quitó en la vista recuerdos porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se quitó en la vista del cuerpo porque "dejar fuera otras voces" estaba activado
     [body-erasing] se quitó en la vista del cuerpo porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [body-except] se quitó en la vista del cuerpo porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [body-both] se quitó en la vista del cuerpo porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se quitó en la vista de importaciones porque "dejar fuera otras voces" estaba activado
     [import-erasing] se quitó en la vista de importaciones porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [import-except] se quitó en la vista de importaciones porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [import-both] se quitó en la vista de importaciones porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se quitó en la vista de entidades porque "dejar fuera otras voces" estaba activado
     [entities-erasing] se quitó en la vista de entidades porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [entities-except] se quitó en la vista de entidades porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [entities-both] se quitó en la vista de entidades porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se quitó en la configuración porque "dejar fuera otras voces" estaba activado
     [settings-erasing] se quitó en la configuración porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [settings-except] se quitó en la configuración porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [settings-both] se quitó en la configuración porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se quitó en la vista de hoy porque "dejar fuera otras voces" estaba activado
     [home-erasing] se quitó en la vista de hoy porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [home-except] se quitó en la vista de hoy porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [home-both] se quitó en la vista de hoy porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se quitó en la vista de copia de seguridad porque "dejar fuera otras voces" estaba activado
     [backup-erasing] se quitó en la vista de copia de seguridad porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [backup-except] se quitó en la vista de copia de seguridad porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [backup-both] se quitó en la vista de copia de seguridad porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se quitó en la vista de agentes porque "dejar fuera otras voces" estaba activado
     [agents-erasing] se quitó en la vista de agentes porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [agents-except] se quitó en la vista de agentes porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [agents-both] se quitó en la vista de agentes porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se quitó en la vista de actividades porque "dejar fuera otras voces" estaba activado
     [activities-erasing] se quitó en la vista de actividades porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [activities-except] se quitó en la vista de actividades porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [activities-both] se quitó en la vista de actividades porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se quitó en la vista de hablantes porque "dejar fuera otras voces" estaba activado
     [speakers-erasing] se quitó en la vista de hablantes porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [speakers-except] se quitó en la vista de hablantes porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se quitó en la vista de hablantes porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se quitó desde la línea de comandos porque "dejar fuera otras voces" estaba activado
     [cli-erasing] se quitó desde la línea de comandos porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino
     [cli-except] se quitó desde la línea de comandos porque "dejar fuera otras voces" estaba activado, excepto notas en facetas que ya no están en tu diario
     [cli-both] se quitó desde la línea de comandos porque "dejar fuera otras voces" estaba activado, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.event.erased = { $presentation ->
    *[none-plain] se borró
     [none-erasing] se borró, borrando lo que estaba en el camino
     [none-except] se borró, excepto notas en facetas que ya no están en tu diario
     [none-both] se borró, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se borró en la vista recuerdos
     [transcripts-erasing] se borró en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se borró en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se borró en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se borró en la vista del cuerpo
     [body-erasing] se borró en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se borró en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se borró en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se borró en la vista de importaciones
     [import-erasing] se borró en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se borró en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se borró en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se borró en la vista de entidades
     [entities-erasing] se borró en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se borró en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se borró en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se borró en la configuración
     [settings-erasing] se borró en la configuración, borrando lo que estaba en el camino
     [settings-except] se borró en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se borró en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se borró en la vista de hoy
     [home-erasing] se borró en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se borró en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se borró en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se borró en la vista de copia de seguridad
     [backup-erasing] se borró en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se borró en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se borró en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se borró en la vista de agentes
     [agents-erasing] se borró en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se borró en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se borró en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se borró en la vista de actividades
     [activities-erasing] se borró en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se borró en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se borró en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se borró en la vista de hablantes
     [speakers-erasing] se borró en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se borró en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se borró en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se borró desde la línea de comandos
     [cli-erasing] se borró desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se borró desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se borró desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.event.erased.on.date =
    { $presentation ->
    *[none-plain] se borró automáticamente de la papelera
     [none-erasing] se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [none-except] se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [none-both] se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [transcripts-plain] en la vista recuerdos, se borró automáticamente de la papelera
     [transcripts-erasing] en la vista recuerdos, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [transcripts-except] en la vista recuerdos, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [transcripts-both] en la vista recuerdos, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [body-plain] en la vista del cuerpo, se borró automáticamente de la papelera
     [body-erasing] en la vista del cuerpo, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [body-except] en la vista del cuerpo, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [body-both] en la vista del cuerpo, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [import-plain] en la vista de importaciones, se borró automáticamente de la papelera
     [import-erasing] en la vista de importaciones, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [import-except] en la vista de importaciones, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [import-both] en la vista de importaciones, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [entities-plain] en la vista de entidades, se borró automáticamente de la papelera
     [entities-erasing] en la vista de entidades, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [entities-except] en la vista de entidades, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [entities-both] en la vista de entidades, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [settings-plain] desde "configuración" se borró automáticamente de la papelera
     [settings-erasing] desde "configuración" se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [settings-except] desde "configuración" se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [settings-both] desde "configuración" se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [home-plain] se borró automáticamente de la papelera en la vista de hoy
     [home-erasing] se borró automáticamente de la papelera en la vista de hoy. se borró el contenido que impedía la recuperación
     [home-except] se borró automáticamente de la papelera en la vista de hoy. quedan fuera las notas de las facetas que ya no están en tu diario
     [home-both] se borró automáticamente de la papelera en la vista de hoy. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [backup-plain] en la vista de copia de seguridad, se borró automáticamente de la papelera
     [backup-erasing] en la vista de copia de seguridad, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [backup-except] en la vista de copia de seguridad, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [backup-both] en la vista de copia de seguridad, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [agents-plain] en la vista de agentes, se borró automáticamente de la papelera
     [agents-erasing] en la vista de agentes, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [agents-except] en la vista de agentes, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [agents-both] en la vista de agentes, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [activities-plain] en la vista de actividades, se borró automáticamente de la papelera
     [activities-erasing] en la vista de actividades, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [activities-except] en la vista de actividades, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [activities-both] en la vista de actividades, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [speakers-plain] en la vista de hablantes, se borró automáticamente de la papelera
     [speakers-erasing] en la vista de hablantes, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [speakers-except] en la vista de hablantes, se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [speakers-both] en la vista de hablantes, se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
     [cli-plain] se borró automáticamente de la papelera
     [cli-erasing] se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación
     [cli-except] se borró automáticamente de la papelera. quedan fuera las notas de las facetas que ya no están en tu diario
     [cli-both] se borró automáticamente de la papelera. se borró el contenido que impedía la recuperación. quedan fuera las notas de las facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.event.recovered = { $presentation ->
    *[none-plain] se recuperó
     [none-erasing] se recuperó, borrando lo que estaba en el camino
     [none-except] se recuperó, excepto notas en facetas que ya no están en tu diario
     [none-both] se recuperó, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se recuperó en la vista recuerdos
     [transcripts-erasing] se recuperó en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se recuperó en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se recuperó en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se recuperó en la vista del cuerpo
     [body-erasing] se recuperó en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se recuperó en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se recuperó en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se recuperó en la vista de importaciones
     [import-erasing] se recuperó en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se recuperó en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se recuperó en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se recuperó en la vista de entidades
     [entities-erasing] se recuperó en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se recuperó en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se recuperó en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se recuperó en la configuración
     [settings-erasing] se recuperó en la configuración, borrando lo que estaba en el camino
     [settings-except] se recuperó en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se recuperó en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se recuperó en la vista de hoy
     [home-erasing] se recuperó en la vista de hoy, borrando lo que estaba en el camino
     [home-except] se recuperó en la vista de hoy, excepto notas en facetas que ya no están en tu diario
     [home-both] se recuperó en la vista de hoy, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se recuperó en la vista de copia de seguridad
     [backup-erasing] se recuperó en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se recuperó en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se recuperó en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se recuperó en la vista de agentes
     [agents-erasing] se recuperó en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se recuperó en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se recuperó en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se recuperó en la vista de actividades
     [activities-erasing] se recuperó en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se recuperó en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se recuperó en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se recuperó en la vista de hablantes
     [speakers-erasing] se recuperó en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se recuperó en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se recuperó en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se recuperó desde la línea de comandos
     [cli-erasing] se recuperó desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se recuperó desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se recuperó desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.event.trashed = { $presentation ->
    *[none-plain] se movió a la papelera
     [none-erasing] se movió a la papelera, borrando lo que estaba en el camino
     [none-except] se movió a la papelera, excepto notas en facetas que ya no están en tu diario
     [none-both] se movió a la papelera, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [transcripts-plain] se movió a la papelera en la vista recuerdos
     [transcripts-erasing] se movió a la papelera en la vista recuerdos, borrando lo que estaba en el camino
     [transcripts-except] se movió a la papelera en la vista recuerdos, excepto notas en facetas que ya no están en tu diario
     [transcripts-both] se movió a la papelera en la vista recuerdos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [body-plain] se movió a la papelera en la vista del cuerpo
     [body-erasing] se movió a la papelera en la vista del cuerpo, borrando lo que estaba en el camino
     [body-except] se movió a la papelera en la vista del cuerpo, excepto notas en facetas que ya no están en tu diario
     [body-both] se movió a la papelera en la vista del cuerpo, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [import-plain] se movió a la papelera en la vista de importaciones
     [import-erasing] se movió a la papelera en la vista de importaciones, borrando lo que estaba en el camino
     [import-except] se movió a la papelera en la vista de importaciones, excepto notas en facetas que ya no están en tu diario
     [import-both] se movió a la papelera en la vista de importaciones, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [entities-plain] se movió a la papelera en la vista de entidades
     [entities-erasing] se movió a la papelera en la vista de entidades, borrando lo que estaba en el camino
     [entities-except] se movió a la papelera en la vista de entidades, excepto notas en facetas que ya no están en tu diario
     [entities-both] se movió a la papelera en la vista de entidades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [settings-plain] se movió a la papelera en la configuración
     [settings-erasing] se movió a la papelera en la configuración, borrando lo que estaba en el camino
     [settings-except] se movió a la papelera en la configuración, excepto notas en facetas que ya no están en tu diario
     [settings-both] se movió a la papelera en la configuración, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [home-plain] se movió a la papelera en la vista de originales
     [home-erasing] se movió a la papelera en la vista de originales, borrando lo que estaba en el camino
     [home-except] se movió a la papelera en la vista de originales, excepto notas en facetas que ya no están en tu diario
     [home-both] se movió a la papelera en la vista de originales, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [backup-plain] se movió a la papelera en la vista de copia de seguridad
     [backup-erasing] se movió a la papelera en la vista de copia de seguridad, borrando lo que estaba en el camino
     [backup-except] se movió a la papelera en la vista de copia de seguridad, excepto notas en facetas que ya no están en tu diario
     [backup-both] se movió a la papelera en la vista de copia de seguridad, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [agents-plain] se movió a la papelera en la vista de agentes
     [agents-erasing] se movió a la papelera en la vista de agentes, borrando lo que estaba en el camino
     [agents-except] se movió a la papelera en la vista de agentes, excepto notas en facetas que ya no están en tu diario
     [agents-both] se movió a la papelera en la vista de agentes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [activities-plain] se movió a la papelera en la vista de actividades
     [activities-erasing] se movió a la papelera en la vista de actividades, borrando lo que estaba en el camino
     [activities-except] se movió a la papelera en la vista de actividades, excepto notas en facetas que ya no están en tu diario
     [activities-both] se movió a la papelera en la vista de actividades, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [speakers-plain] se movió a la papelera en la vista de hablantes
     [speakers-erasing] se movió a la papelera en la vista de hablantes, borrando lo que estaba en el camino
     [speakers-except] se movió a la papelera en la vista de hablantes, excepto notas en facetas que ya no están en tu diario
     [speakers-both] se movió a la papelera en la vista de hablantes, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
     [cli-plain] se movió a la papelera desde la línea de comandos
     [cli-erasing] se movió a la papelera desde la línea de comandos, borrando lo que estaba en el camino
     [cli-except] se movió a la papelera desde la línea de comandos, excepto notas en facetas que ya no están en tu diario
     [cli-both] se movió a la papelera desde la línea de comandos, borrando lo que estaba en el camino, excepto notas en facetas que ya no están en tu diario
    }

journal.window.settings.removal.history.group.backup.count = { $quantity ->
    [one] { $count } copia de seguridad
    [many] { $count } copias de seguridad
   *[other] { $count } copias de seguridad
}

journal.window.settings.removal.history.group.detected.entities.count = { $quantity ->
    [one] { $count } entidad detectada
    [many] { $count } entidades detectadas
   *[other] { $count } entidades detectadas
}

journal.window.settings.removal.history.group.entity.count = { $quantity ->
    [one] { $count } entidad
    [many] { $count } entidades
   *[other] { $count } entidades
}

journal.window.settings.removal.history.group.facet.count = { $quantity ->
    [one] { $count } faceta
    [many] { $count } facetas
   *[other] { $count } facetas
}

journal.window.settings.removal.history.group.facet.file.count = { $quantity ->
    [one] { $count } archivo de una fusión de facetas
    [many] { $count } archivos de una fusión de facetas
   *[other] { $count } archivos de una fusión de facetas
}

journal.window.settings.removal.history.group.import.count = { $quantity ->
    [one] { $count } importación
    [many] { $count } importaciones
   *[other] { $count } importaciones
}

journal.window.settings.removal.history.group.memory.count = { $quantity ->
    [one] { $count } recuerdo que guardaron agentes
    [many] { $count } recuerdos que guardaron agentes
   *[other] { $count } recuerdos que guardaron agentes
}

journal.window.settings.removal.history.group.mixed.count = { $quantity ->
    [one] { $count } cosa
    [many] { $count } cosas
   *[other] { $count } cosas
}

journal.window.settings.removal.history.group.original.count = { $quantity ->
    [one] { $count } original
    [many] { $count } originales
   *[other] { $count } originales
}

journal.window.settings.removal.history.group.originals.count = { $quantity ->
    [one] contenido multimedia original de { $count } segmento
    [many] contenido multimedia original de { $count } segmentos
   *[other] contenido multimedia original de { $count } segmentos
}

journal.window.settings.removal.history.group.originals.document.count = { $quantity ->
        [one] documentos originales de { $count } segmento
        [many] documentos originales de { $count } segmentos
       *[other] documentos originales de { $count } segmentos
    }

journal.window.settings.removal.history.group.segment.count = { $quantity ->
    [one] { $count } segmento
    [many] { $count } segmentos
   *[other] { $count } segmentos
}

journal.window.settings.removal.history.group.speakers.count = { $quantity ->
    [one] { $count } dato que tu diario guarda sobre voces
    [many] { $count } datos que tu diario guarda sobre voces
   *[other] { $count } datos que tu diario guarda sobre voces
}

journal.window.settings.removal.history.group.unknown.count = { $quantity ->
    [one] { $count } otra cosa
    [many] { $count } otras cosas
   *[other] { $count } otras cosas
}

journal.window.settings.removal.history.group.workout.count = { $quantity ->
    [one] { $count } entrenamiento
    [many] { $count } entrenamientos
   *[other] { $count } entrenamientos
}

journal.window.settings.removal.history.imported.day = importado { $imported_day }

journal.window.settings.removal.history.visible.count = mostrando los { $shown } más recientes de { $total }.

journal.window.settings.request.failed.network = no se pudo conectar con tu diario en este momento. revisa que se esté ejecutando y vuelve a intentarlo.

journal.window.settings.retention.logs.keep.days = { $quantity ->
    [one] actualmente: conservar los registros operativos durante { $days } día
    [many] actualmente: conservar los registros operativos durante { $days } días
   *[other] actualmente: conservar los registros operativos durante { $days } días
}

journal.window.settings.retention.originals.after.days.except.silent.audio = { $quantity ->
    [one] actualmente: listar originales para quitarlos después de { $days } día, excepto el audio sin voz.
    [many] actualmente: listar originales para quitarlos después de { $days } de días, excepto el audio sin voz.
   *[other] actualmente: listar originales para quitarlos después de { $days } días, excepto el audio sin voz.
}

journal.window.settings.retention.originals.after.days.include.silent.audio = { $quantity ->
    [one] actualmente: listar originales para quitarlos después de { $days } día, y el audio sin voz después del procesamiento.
    [many] actualmente: listar originales para quitarlos después de { $days } de días, y el audio sin voz después del procesamiento.
   *[other] actualmente: listar originales para quitarlos después de { $days } días, y el audio sin voz después del procesamiento.
}

journal.window.settings.section.heading.choose.an.icon = elegir un ícono

journal.window.settings.section.heading.storage = almacenamiento

journal.window.settings.settings.feedback.emoji.search.failed = no se pudieron cargar los emojis

journal.window.settings.settings.feedback.loading.emoji = cargando emoji...

journal.window.settings.settings.feedback.no.emoji.available = no hay emojis disponibles

journal.window.settings.settings.feedback.no.emoji.match = no se encontraron emojis

journal.window.settings.speech.left.out.recording.count = { $quantity ->
    [one] habla excluida hoy: { $duration } en 1 grabación
    [many] habla excluida hoy: { $duration } en { $recordings } grabaciones
   *[other] habla excluida hoy: { $duration } en { $recordings } grabaciones
}

journal.window.settings.storage.mark.blocked.count = { $quantity ->
    [one] { $count } segmento bloqueado.
    [many] { $count } segmentos bloqueados.
   *[other] { $count } segmentos bloqueados.
}

journal.window.settings.storage.mark.no.media.count = { $quantity ->
    [one] { $count } segmento sin contenido multimedia original.
    [many] { $count } segmentos sin contenido multimedia original.
   *[other] { $count } segmentos sin contenido multimedia original.
}

journal.window.settings.storage.mark.not.ready.count = { $quantity ->
    [one] { $count } segmento que todavía no está listo.
    [many] { $count } segmentos que todavía no están listos.
   *[other] { $count } segmentos que todavía no están listos.
}

journal.window.settings.storage.mark.review.link = { $count_quantity ->
    [one] revisar { $count } original
    [many] revisar { $count } originales
   *[other] revisar { $count } originales
}

journal.window.settings.storage.mark.summary.added =
    { $added_quantity ->
    [one] se agregó { $added } elemento. { $total_quantity ->
        [one] { $total } original está listo para revisar en la vista de originales.
        [many] { $total } de originales están listos para revisar en la vista de originales.
       *[other] { $total } originales están listos para revisar en la vista de originales.
    }
    [many] se agregaron { $added } de elementos. { $total_quantity ->
        [one] { $total } original está listo para revisar en la vista de originales.
        [many] { $total } de originales están listos para revisar en la vista de originales.
       *[other] { $total } originales están listos para revisar en la vista de originales.
    }
   *[other] se agregaron { $added } elementos. { $total_quantity ->
        [one] { $total } original está listo para revisar en la vista de originales.
        [many] { $total } de originales están listos para revisar en la vista de originales.
       *[other] { $total } originales están listos para revisar en la vista de originales.
    }
    }

journal.window.settings.storage.mark.unchanged.total = nada nuevo para agregar a la lista. en la lista para quitar: { $listed_originals }.

journal.window.settings.storage.media.summary = { $quantity ->
    [one] { $raw_segments } con contenido multimedia sin procesar · { $purged_quantity ->
        [one] { $purged_segments } sin originales
        [many] { $purged_segments } sin originales
       *[other] { $purged_segments } sin originales
    }
    [many] { $raw_segments } con contenido multimedia sin procesar · { $purged_quantity ->
        [one] { $purged_segments } sin originales
        [many] { $purged_segments } sin originales
       *[other] { $purged_segments } sin originales
    }
   *[other] { $raw_segments } con contenido multimedia sin procesar · { $purged_quantity ->
        [one] { $purged_segments } sin originales
        [many] { $purged_segments } sin originales
       *[other] { $purged_segments } sin originales
    }
}

journal.window.settings.storage.retention.keep.all = conservar todo

journal.window.settings.storage.retention.safe.note = las transcripciones, las descripciones de pantalla, las actividades, los resúmenes y los recuerdos quedan intactos. no se quita nada de la computadora de tu diario hasta que lo apruebes en la vista de originales.

journal.window.settings.storage.warning.media.gb = el contenido multimedia sin procesar ocupa { $current } GB (umbral: { $threshold } GB). puedes ajustar tu configuración de retención o elegir "listar originales para revisar" para ver qué contenido multimedia original está listo para quitarse.

journal.window.settings.storage.warning.no.automatic.removal = tu diario está configurado para conservar siempre el contenido multimedia original, así que no se agrega nada a la lista automáticamente.

journal.window.settings.timezone.save.action = guardar zona horaria

journal.window.settings.timezone.saved.receipt = zona horaria de casa configurada en { $tz }. se están actualizando en segundo plano las fechas del calendario y las horas de búsqueda.

journal.window.settings.timezone.scope.generic = al guardar, se actualizan las fechas de los eventos del calendario que ya están en tu diario y las horas de búsqueda según la zona horaria que elegiste. también cambia la hora del mantenimiento diario. no se quita nada.

journal.window.settings.timezone.scope.named = al guardar, se actualizan las fechas de los eventos del calendario que ya están en tu diario y las horas de búsqueda según { $tz }. también cambia la hora del mantenimiento diario. no se quita nada.

journal.window.settings.transcribe.backend.label.local.on.this.computer.linux.and.windows = local en la computadora de tu diario (linux y windows)

journal.window.settings.transcribe.backend.label.local.on.this.device = local en este dispositivo

journal.window.settings.transcribe.languages.body = la transcripción funciona en inglés y otros 24 idiomas europeos. estamos trabajando en más idiomas. el habla en cualquier otro idioma todavía no tendrá una transcripción legible.

journal.window.settings.transcribe.languages.detail.list = alemán, búlgaro, checo, croata, danés, eslovaco, esloveno, español, estonio, finlandés, francés, griego, húngaro, inglés, italiano, letón, lituano, maltés, neerlandés, polaco, portugués, rumano, ruso, sueco y ucraniano.

journal.window.settings.transcribe.languages.detail.summary = qué idiomas

journal.window.settings.transcribe.languages.tell = cuéntanos cómo funciona la transcripción en tu idioma, ya sea bien o mal, con "hacer un reporte" en soporte.

journal.window.settings.trash.backup.failed.count = { $quantity ->
    [one] no se pudo quitar 1 elemento borrado de tus copias de seguridad esta vez.
    [many] no se pudo quitar { $erased } elementos borrados de tus copias de seguridad esta vez.
   *[other] no se pudo quitar { $erased } elementos borrados de tus copias de seguridad esta vez.
}

journal.window.settings.trash.backup.partly.erased.count = { $quantity ->
    [one] se quitó 1 elemento borrado de tus copias de seguridad. algunas copias anteriores todavía lo guardan.
    [many] { $erased } elementos borrados se quitaron de tus copias de seguridad. algunas copias anteriores todavía los guardan.
   *[other] { $erased } elementos borrados se quitaron de tus copias de seguridad. algunas copias anteriores todavía los guardan.
}

journal.window.settings.trash.backup.refused.count = { $quantity ->
    [one] ninguna copia de seguridad puede restaurar 1 elemento borrado, pero tu almacenamiento no eliminó sus copias.
    [many] ninguna copia de seguridad puede restaurar { $remaining } elementos borrados, pero tu almacenamiento no eliminó sus copias.
   *[other] ninguna copia de seguridad puede restaurar { $remaining } elementos borrados, pero tu almacenamiento no eliminó sus copias.
}

journal.window.settings.trash.backup.retry.clock = tu diario vuelve a intentarlo a las { $time }.

journal.window.settings.trash.backup.retry.later = tu diario vuelve a intentarlo más tarde.

journal.window.settings.trash.backup.running.count = { $quantity ->
    [one] quitando 1 elemento borrado de tus copias de seguridad…
    [many] quitando { $erased } elementos borrados de tus copias de seguridad…
   *[other] quitando { $erased } elementos borrados de tus copias de seguridad…
}

journal.window.settings.trash.backup.stays.count = { $quantity ->
    [one] ninguna copia de seguridad puede restaurar 1 elemento borrado, pero sus copias se quedan en tu bucket.
    [many] ninguna copia de seguridad puede restaurar { $remaining } elementos borrados, pero sus copias se quedan en tu bucket.
   *[other] ninguna copia de seguridad puede restaurar { $remaining } elementos borrados, pero sus copias se quedan en tu bucket.
}

journal.window.settings.trash.backup.storage.refused = tu almacenamiento dijo que no, o que sí y las conservó. si la clave de almacenamiento que usa tu diario no puede eliminar archivos, concédele ese permiso.

journal.window.settings.trash.backup.unknown.count = { $quantity ->
    [one] ninguna copia de seguridad puede restaurar 1 elemento borrado. tu diario no pudo confirmar que sus copias ya no están en tu bucket.
    [many] ninguna copia de seguridad puede restaurar { $remaining } elementos borrados. tu diario no pudo confirmar que sus copias ya no están en tu bucket.
   *[other] ninguna copia de seguridad puede restaurar { $remaining } elementos borrados. tu diario no pudo confirmar que sus copias ya no están en tu bucket.
}

journal.window.settings.trash.backup.waiting.count = { $quantity ->
    [one] 1 elemento borrado está pendiente de quitarse de tus copias de seguridad.
    [many] { $waiting } elementos borrados están pendientes de quitarse de tus copias de seguridad.
   *[other] { $waiting } elementos borrados están pendientes de quitarse de tus copias de seguridad.
}

journal.window.settings.trash.body.span = { $first_day } a { $last_day }

journal.window.settings.trash.confirm.empty.entity.count = { $quantity ->
    [one] no se puede recuperar { $count } entidad después de esto.
    [many] no se pueden recuperar { $count } entidades después de esto.
   *[other] no se pueden recuperar { $count } entidades después de esto.
}

journal.window.settings.trash.confirm.empty.facet.count = { $quantity ->
    [one] no se puede recuperar { $count } faceta después de esto.
    [many] no se pueden recuperar { $count } facetas después de esto.
   *[other] no se pueden recuperar { $count } facetas después de esto.
}

journal.window.settings.trash.confirm.empty.generic.count = { $quantity ->
    [one] no se puede recuperar { $count } elemento después de esto.
    [many] no se pueden recuperar { $count } elementos después de esto.
   *[other] no se pueden recuperar { $count } elementos después de esto.
}

journal.window.settings.trash.confirm.empty.import.count = { $quantity ->
    [one] no se puede recuperar { $count } importación después de esto.
    [many] no se pueden recuperar { $count } importaciones después de esto.
   *[other] no se pueden recuperar { $count } importaciones después de esto.
}

journal.window.settings.trash.confirm.empty.memory.count = { $quantity ->
    [one] no se puede recuperar { $count } recuerdo después de esto.
    [many] no se pueden recuperar { $count } recuerdos después de esto.
   *[other] no se pueden recuperar { $count } recuerdos después de esto.
}

journal.window.settings.trash.confirm.empty.segment.count = { $quantity ->
    [one] no se puede recuperar { $count } segmento después de esto.
    [many] no se pueden recuperar { $count } segmentos después de esto.
   *[other] no se pueden recuperar { $count } segmentos después de esto.
}

journal.window.settings.trash.confirm.empty.stretch.count = { $quantity ->
    [one] no se puede recuperar { $count } tramo de tiempo después de esto.
    [many] no se pueden recuperar { $count } tramos de tiempo después de esto.
   *[other] no se pueden recuperar { $count } tramos de tiempo después de esto.
}

journal.window.settings.trash.confirm.empty.workout.count = { $quantity ->
    [one] no se puede recuperar { $count } entrenamiento después de esto.
    [many] no se pueden recuperar { $count } entrenamientos después de esto.
   *[other] no se pueden recuperar { $count } entrenamientos después de esto.
}

journal.window.settings.trash.confirm.erase.entity.count = { $quantity ->
    [one] ¿borrar esta entidad ahora?
    [many] ¿borrar { $count } entidades ahora?
   *[other] ¿borrar { $count } entidades ahora?
}

journal.window.settings.trash.confirm.erase.facet.count = { $quantity ->
    [one] ¿borrar esta faceta ahora?
    [many] ¿borrar { $count } facetas ahora?
   *[other] ¿borrar { $count } facetas ahora?
}

journal.window.settings.trash.confirm.erase.generic.count = { $quantity ->
    [one] ¿borrar este elemento ahora?
    [many] ¿borrar { $count } elementos ahora?
   *[other] ¿borrar { $count } elementos ahora?
}

journal.window.settings.trash.confirm.erase.import.count = { $quantity ->
    [one] ¿borrar esta importación ahora?
    [many] ¿borrar { $count } importaciones ahora?
   *[other] ¿borrar { $count } importaciones ahora?
}

journal.window.settings.trash.confirm.erase.memory.count = { $quantity ->
    [one] ¿borrar este recuerdo ahora?
    [many] ¿borrar { $count } recuerdos ahora?
   *[other] ¿borrar { $count } recuerdos ahora?
}

journal.window.settings.trash.confirm.erase.segment.count = { $quantity ->
    [one] ¿borrar este segmento ahora?
    [many] ¿borrar { $count } segmentos ahora?
   *[other] ¿borrar { $count } segmentos ahora?
}

journal.window.settings.trash.confirm.erase.stretch.count = { $quantity ->
    [one] ¿borrar este tramo de tiempo ahora?
    [many] ¿borrar { $count } tramos de tiempo ahora?
   *[other] ¿borrar { $count } tramos de tiempo ahora?
}

journal.window.settings.trash.confirm.erase.workout.count = { $quantity ->
    [one] ¿borrar este entrenamiento ahora?
    [many] ¿borrar { $count } entrenamientos ahora?
   *[other] ¿borrar { $count } entrenamientos ahora?
}

journal.window.settings.trash.confirm.recover.over.existing.facets = { $quantity ->
    [one] { $facets } faceta que elegiste tiene ahora otra con el mismo nombre en tu diario. al recuperarla se borra la que está en tu diario, con todo su contenido, y vuelve la que elegiste.
    [many] { $facets } facetas que elegiste tienen cada una otra con el mismo nombre en tu diario ahora. al recuperarlas se borran las que están en tu diario, con todo su contenido, y vuelven las que elegiste.
   *[other] { $facets } facetas que elegiste tienen cada una otra con el mismo nombre en tu diario ahora. al recuperarlas se borran las que están en tu diario, con todo su contenido, y vuelven las que elegiste.
}

journal.window.settings.trash.confirm.stretch.held.imports = { $quantity ->
    [one] { $imports } importación que guarda, y los archivos que conservó, se borran junto con el tramo.
    [many] las { $imports } importaciones que guarda, y los archivos que conservaron, se borran junto con el tramo.
   *[other] las { $imports } importaciones que guarda, y los archivos que conservaron, se borran junto con el tramo.
}

journal.window.settings.trash.confirm.stretch.held.imports.none.kept = { $quantity ->
    [one] { $imports } importación que guarda se borra junto con el tramo.
    [many] las { $imports } importaciones que guarda se borran junto con el tramo.
   *[other] las { $imports } importaciones que guarda se borran junto con el tramo.
}

journal.window.settings.trash.confirm.waiting.segments.multiple.imports = { $quantity ->
    [one] { $segments } segmento de esas importaciones que está por separado en la papelera se borra con ellas.
    [many] los { $segments } segmentos de esas importaciones que están por separado en la papelera se borran con ellas.
   *[other] los { $segments } segmentos de esas importaciones que están por separado en la papelera se borran con ellas.
}

journal.window.settings.trash.confirm.waiting.segments.one.import = { $quantity ->
    [one] { $segments } segmento de esa importación que está por separado en la papelera se borra con ella.
    [many] los { $segments } segmentos de esa importación que están por separado en la papelera se borran con ella.
   *[other] los { $segments } segmentos de esa importación que están por separado en la papelera se borran con ella.
}

journal.window.settings.trash.erase.entity.count = { $quantity ->
    [one] se borró { $count } entidad de tu diario.
    [many] se borraron { $count } entidades de tu diario.
   *[other] se borraron { $count } entidades de tu diario.
}

journal.window.settings.trash.erase.facet.count = { $quantity ->
    [one] se borró { $count } faceta de tu diario.
    [many] se borraron { $count } facetas de tu diario.
   *[other] se borraron { $count } facetas de tu diario.
}

journal.window.settings.trash.erase.generic.count = { $quantity ->
    [one] se borró { $count } elemento de tu diario.
    [many] se borraron { $count } elementos de tu diario.
   *[other] se borraron { $count } elementos de tu diario.
}

journal.window.settings.trash.erase.import.count = { $quantity ->
    [one] se borró { $count } importación de tu diario.
    [many] se borraron { $count } importaciones de tu diario.
   *[other] se borraron { $count } importaciones de tu diario.
}

journal.window.settings.trash.erase.memory.count = { $quantity ->
    [one] se borró { $count } recuerdo de tu diario.
    [many] se borraron { $count } recuerdos de tu diario.
   *[other] se borraron { $count } recuerdos de tu diario.
}

journal.window.settings.trash.erase.segment.count = { $quantity ->
        [one] se borró { $count } segmento de tu diario.
        [many] se borraron { $count } segmentos de tu diario.
       *[other] se borraron { $count } segmentos de tu diario.
    }

journal.window.settings.trash.erase.stretch.count = { $quantity ->
        [one] se borró { $count } tramo de tiempo de tu diario.
        [many] se borraron { $count } tramos de tiempo de tu diario.
       *[other] se borraron { $count } tramos de tiempo de tu diario.
    }

journal.window.settings.trash.erase.workout.count = { $quantity ->
        [one] se borró { $count } entrenamiento de tu diario.
        [many] se borraron { $count } entrenamientos de tu diario.
       *[other] se borraron { $count } entrenamientos de tu diario.
    }

journal.window.settings.trash.receipt.erased.partial.multiple.left = { $quantity ->
        [one] se borró { $erased } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. el resto no se pudo borrar y sigue en la papelera.
        [many] se borraron { $erased } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. el resto no se pudo borrar y sigue en la papelera.
       *[other] se borraron { $erased } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. el resto no se pudo borrar y sigue en la papelera.
    }

journal.window.settings.trash.receipt.erased.partial.one.left = { $quantity ->
        [one] se borró { $erased } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. lo que queda no se pudo borrar y sigue en la papelera.
        [many] se borraron { $erased } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. lo que queda no se pudo borrar y sigue en la papelera.
       *[other] se borraron { $erased } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. lo que queda no se pudo borrar y sigue en la papelera.
    }

journal.window.settings.trash.receipt.gone.additional = { $quantity ->
        [one] { $gone } más ya no está en la papelera.
        [many] { $gone } más ya no están en la papelera.
       *[other] { $gone } más ya no están en la papelera.
    }

journal.window.settings.trash.receipt.recovered.partial.multiple.left = { $quantity ->
        [one] se recuperó { $recovered } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. el resto no se pudo recuperar y sigue en la papelera.
        [many] se recuperaron { $recovered } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. el resto no se pudo recuperar y sigue en la papelera.
       *[other] se recuperaron { $recovered } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. el resto no se pudo recuperar y sigue en la papelera.
    }

journal.window.settings.trash.receipt.recovered.partial.one.left = { $quantity ->
        [one] se recuperó { $recovered } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. lo que queda no se pudo recuperar y sigue en la papelera.
        [many] se recuperaron { $recovered } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. lo que queda no se pudo recuperar y sigue en la papelera.
       *[other] se recuperaron { $recovered } de { $selected_quantity ->
        [one] { $selected }
        [many] { $selected }
       *[other] { $selected }
    }. lo que queda no se pudo recuperar y sigue en la papelera.
    }

journal.window.settings.trash.recover.entity.count = { $quantity ->
        [one] se recuperó { $count } entidad.
        [many] se recuperaron { $count } entidades.
       *[other] se recuperaron { $count } entidades.
    }

journal.window.settings.trash.recover.facet.count = { $quantity ->
        [one] se recuperó { $count } faceta.
        [many] se recuperaron { $count } facetas.
       *[other] se recuperaron { $count } facetas.
    }

journal.window.settings.trash.recover.generic.count = { $quantity ->
        [one] se recuperó { $count } elemento.
        [many] se recuperaron { $count } elementos.
       *[other] se recuperaron { $count } elementos.
    }

journal.window.settings.trash.recover.import.count = { $quantity ->
        [one] se recuperó { $count } importación.
        [many] se recuperaron { $count } importaciones.
       *[other] se recuperaron { $count } importaciones.
    }

journal.window.settings.trash.recover.memory.count = { $quantity ->
        [one] se recuperó { $count } recuerdo.
        [many] se recuperaron { $count } recuerdos.
       *[other] se recuperaron { $count } recuerdos.
    }

journal.window.settings.trash.recover.segment.count = { $quantity ->
        [one] se recuperó { $count } segmento.
        [many] se recuperaron { $count } segmentos.
       *[other] se recuperaron { $count } segmentos.
    }

journal.window.settings.trash.recover.stretch.count = { $quantity ->
        [one] se recuperó { $count } tramo de tiempo.
        [many] se recuperaron { $count } tramos de tiempo.
       *[other] se recuperaron { $count } tramos de tiempo.
    }

journal.window.settings.trash.recover.workout.count = { $quantity ->
        [one] se recuperó { $count } entrenamiento.
        [many] se recuperaron { $count } entrenamientos.
       *[other] se recuperaron { $count } entrenamientos.
    }

journal.window.settings.trash.refusal.facets.named = recupera { $facet_name } de la papelera primero y después esto.

journal.window.settings.trash.refusal.facets.named.multiple.others = { $quantity ->
        [one] recupera { $facet_name } y { $other_facets } más de la papelera primero y después esto.
        [many] recupera { $facet_name } y { $other_facets } más de la papelera primero y después esto.
       *[other] recupera { $facet_name } y { $other_facets } más de la papelera primero y después esto.
    }

journal.window.settings.trash.refusal.facets.named.one.other = recupera { $facet_name } y 1 más de la papelera primero y después esto.

journal.window.settings.trash.refusal.imports.count = { $quantity ->
        [one] recupera primero la importación de la que se quitaron los datos de voz. está en la papelera.
        [many] recupera primero las { $imports } importaciones de las que se quitaron los datos de voz. están en la papelera.
       *[other] recupera primero las { $imports } importaciones de las que se quitaron los datos de voz. están en la papelera.
    }

journal.window.settings.trash.refusal.people.named = recupera { $person_name } de la papelera primero y después esto.

journal.window.settings.trash.refusal.people.named.multiple.others = { $quantity ->
        [one] recupera { $person_name } y { $other_people } más de la papelera primero y después esto.
        [many] recupera { $person_name } y { $other_people } más de la papelera primero y después esto.
       *[other] recupera { $person_name } y { $other_people } más de la papelera primero y después esto.
    }

journal.window.settings.trash.refusal.people.named.one.other = recupera { $person_name } y 1 más de la papelera primero y después esto.

journal.window.settings.trash.refusal.segments.count = { $quantity ->
        [one] recupera primero el segmento del que se quitaron los datos de voz. está en la papelera.
        [many] recupera primero los { $segments } segmentos de los que se quitaron los datos de voz. están en la papelera.
       *[other] recupera primero los { $segments } segmentos de los que se quitaron los datos de voz. están en la papelera.
    }

journal.window.settings.trash.replace.item.body.dated = esto borra de forma definitiva la copia que ahora está en tu diario y vuelve a poner en su lugar la que se envió a la papelera ({ $day }). se pierden los cambios hechos desde entonces.

journal.window.settings.trash.replace.item.body.many = { $count_quantity ->
    [one] al recuperar se reemplaza de forma definitiva { $count } copia que ya está en tu diario. se pierden los cambios hechos desde entonces.
    [many] al recuperar se reemplazan de forma definitiva { $count } copias que ya están en tu diario. se pierden los cambios hechos desde entonces.
   *[other] al recuperar se reemplazan de forma definitiva { $count } copias que ya están en tu diario. se pierden los cambios hechos desde entonces.
}

journal.window.settings.trash.replace.item.body.undated = esto borra de forma definitiva la copia que ahora está en tu diario y vuelve a poner en su lugar la que está en la papelera. se pierden los cambios hechos desde entonces.

journal.window.settings.trash.replace.item.title.many = ¿reemplazar las copias de tu diario?

journal.window.settings.trash.replace.item.title.one = ¿reemplazar la copia de tu diario?

journal.window.settings.trash.replace.keep.newer = conservar lo que está en tu diario

journal.window.settings.trash.row.cleared.day = datos de voz quitados: { $cleared_day }

journal.window.settings.trash.row.facets.count = { $quantity ->
        [one] en 1 faceta
        [many] en { $facets } facetas
       *[other] en { $facets } facetas
    }

journal.window.settings.trash.row.import.source.trashed = su importación, { $import_label }, está en la papelera. recupera esa primero y después esto.

journal.window.settings.trash.row.merge.destination = se integró en { $destination }

journal.window.settings.trash.row.merge.destination.live = cuando las dos facetas tenían un archivo con el mismo nombre, la fusión conservó el de { $destination }. al recuperar, se borra el de { $destination }. en su lugar queda el de la otra faceta.

journal.window.settings.trash.row.merge.destination.trashed = la faceta en la que se fusionaron, { $destination }, está en la papelera. recupera esa primero y después esto.

journal.window.settings.trash.row.segment.count = { $quantity ->
        [one] { $segments } segmento
        [many] { $segments } segmentos
       *[other] { $segments } segmentos
    }

journal.window.settings.trash.row.stretch.blocked.by.import = parte viene de { $import_label }, una importación que está en la papelera. recupera esa primero y después esto.

journal.window.settings.trash.row.stretch.held.import.label = también guarda { $import_label } y el archivo que conservó.

journal.window.settings.trash.row.stretch.held.imports = { $quantity ->
        [one] también guarda { $imports } importación y los archivos que conservó.
        [many] también guarda { $imports } importaciones y los archivos que conservaron.
       *[other] también guarda { $imports } importaciones y los archivos que conservaron.
    }

journal.window.settings.trash.row.stretch.held.imports.none.kept = { $quantity ->
        [one] también guarda { $imports } importación.
        [many] también guarda { $imports } importaciones.
       *[other] también guarda { $imports } importaciones.
    }

journal.window.settings.trash.selection.count = { $quantity ->
        [one] { $selected } seleccionado
        [many] { $selected } seleccionados
       *[other] { $selected } seleccionados
    }

journal.window.settings.visible.text.emoji = emoji

journal.window.settings.facet.description.automatic = tu diario sugiere esta descripción según las actividades de esta faceta.

journal.window.settings.facet.description.keep = conservar este texto

journal.window.settings.facet.description.owner = tu diario conserva tu texto. borra el contenido de este campo para que pueda actualizar la descripción.

journal.window.settings.facet.description.suggestion = una sugerencia de tu diario

journal.window.settings.facet.description.use = usar este texto

journal.window.settings.facet.description.undo = deshacer el cambio

journal.window.settings.visible.text.facet.description.appearance.hint = le dice a tu diario qué pertenece aquí y qué no, para que pueda clasificar tu día entre facetas. selecciona o presiona enter para editar.

journal.window.settings.visible.text.facet.description.hint = le dice a tu diario qué pertenece aquí y qué no, para que pueda clasificar tu día entre facetas.

journal.window.settings.visible.text.facet.icon.hint = se muestra en configuración, actividades, hoy, entidades y agentes.

journal.window.settings.visible.text.facet.no.description.detail.note = agrega una descripción para ayudar a tu diario a distinguir "{ $facet_name }" de tus otras facetas.

journal.window.settings.visible.text.facet.no.description.list.hint = todavía no hay descripción. agrega una para ayudar a tu diario a distinguir esta faceta.

journal.window.settings.visible.text.no.icon = sin ícono

journal.window.settings.visible.text.runtime.preference.for.local.helper = hardware para usar en la transcripción local en la computadora de tu diario

journal.window.settings.visible.text.you.can.change.all.of.these.later = puedes cambiar todo esto después.

journal.window.network.modal.title = vincular un dispositivo

journal.window.network.pair.type.prompt = ¿qué dispositivo quieres vincular?

journal.window.network.pair.type.phone = un teléfono

journal.window.network.pair.type.computer = otra computadora

journal.window.network.phone.step.one = abre la app de solstone en tu teléfono y escanea este código

journal.window.network.phone.step.two = o apunta la cámara de tu teléfono hacia él y toca el enlace

journal.window.network.this.computer.app.finds = si la app de solstone en esta computadora todavía no está vinculada, ábrela y elige "ya tengo un diario" o "conectar", si te aparece. si encuentra tu diario en esta computadora, elige "conectar con tu diario". para usar un enlace en su lugar:

journal.window.network.this.computer.step.one = copia el enlace de vinculación de abajo y ábrelo en tu navegador en esta computadora

journal.window.network.computer.step.one = envía el enlace de vinculación de abajo a esa computadora y ábrelo ahí

journal.window.network.computer.step.two = elige "abrir en la app de solstone", o pega el enlace en la app de solstone donde lo pida

journal.window.network.computer.linux.note = en linux, también puedes guardar el enlace como { $filename } y ejecutar:

journal.window.network.pair.link.addresses.line = este enlace dirige tus dispositivos a:

journal.window.network.details.disclosure = detalles técnicos

journal.window.network.ca.fp.label = huella

journal.window.network.ca.fp.note = tu dispositivo revisa esta huella al conectarse para que nadie en el camino pueda hacerse pasar por tu diario.

journal.window.network.pair.link.field.label = enlace de vinculación

journal.window.network.pair.link.copy.label = copiar enlace

journal.window.network.pair.link.copy.success.toast = enlace de vinculación copiado

journal.window.network.pair.link.copy.fail.toast = no se pudo copiar el enlace de vinculación

journal.window.network.expired.button = este código está vencido. muestra uno nuevo

journal.window.network.window.closed.button = se acabó el tiempo para vincular. empieza de nuevo

journal.window.network.success.heading.unnamed = un dispositivo nuevo ya puede conectarse con tu diario

journal.window.network.success.done = listo

journal.window.network.pair.error.body = no se puede iniciar la vinculación. todavía no se puede conectar con tu diario por ninguna dirección de red.

journal.window.network.success.verify.note = en ese dispositivo, revisa que muestre esta misma marca y responde ahí. ¿no lo vinculaste?

journal.window.network.success.verify.note.anywhere = en ese dispositivo, revisa que muestre esta misma marca y responde ahí. puede conectarse con tu diario desde cualquier lugar. ¿no lo vinculaste?

journal.window.network.success.verify.note.this.computer = si la app de solstone pregunta, revisa que muestre esta misma marca y responde ahí. ¿no lo vinculaste?

journal.window.network.success.remove.label = desvincular este dispositivo

journal.window.network.success.removed = desvinculado. el dispositivo no puede conectarse con tu diario hasta que se vuelva a vincular.

journal.window.network.success.remove.fail = no se pudo desvincular este dispositivo. vuelve a intentarlo, o desvincúlalo en dispositivos.

journal.window.network.status.direct.online = tu diario es accesible en tu red.

journal.window.network.status.direct.online.vpn = tu diario es accesible en tu red y por tu VPN.

journal.window.network.status.reconnecting = volviendo a conectar con tu diario…

journal.window.network.status.offline = no se puede conectar con tu diario ahora.

journal.window.network.status.lan.unreachable = tu diario está funcionando, pero los dispositivos todavía no pueden conectar con él para vincularse.

journal.window.network.status.spl.online = se puede conectar con tu diario desde cualquier lugar.

journal.window.network.status.spl.not.enrolled = tu red privada todavía no está configurada. los dispositivos no pueden conectar desde otro lugar.

journal.window.network.status.spl.finishing.setup = terminando la configuración con tu red privada…

journal.window.network.status.spl.offline = tu diario no puede conectarse a la red ahora. los dispositivos no pueden conectarse desde fuera de tu red. en la misma red wifi que tu diario, siguen funcionando.

journal.window.network.status.checking = revisando tu diario…

journal.window.network.status.direct.closed = tu diario está cerrado a los dispositivos de tu red.

journal.window.network.spl.not.enrolled.repair.cta = terminar de configurar la red privada

journal.window.network.brandlock.line = tu diario es siempre privado, solo tuyo.

journal.window.network.reach.selector.title = cómo se conectan tus dispositivos con tu diario

journal.window.network.reach.selector.hint = tu elección, cambia cuando quieras. de cualquier forma, lo que se sincroniza está cifrado de extremo a extremo y solo tus dispositivos pueden leerlo.

journal.window.network.mode.byo.name = tu propia red

journal.window.network.mode.hosted.name = red privada

journal.window.network.mode.hosted.desc = conéctate con tu diario desde cualquier lugar por un servidor de retransmisión que { $company } opera para ti.

journal.window.network.mode.byo.body.note = tus dispositivos se conectan directamente con tu diario. nada pasa por { $company }.

journal.window.network.mode.hosted.setup.note = el servidor de retransmisión solo reenvía tráfico cifrado que no puede leer.

journal.window.network.mode.hosted.setup.cta = configurar el servidor de retransmisión →

journal.window.network.app.onoff.label = red

journal.window.network.app.onoff.sub.byo = activada, accesible por tu propia red

journal.window.network.app.onoff.sub.hosted = activada, se puede conectar desde cualquier lugar

journal.window.network.reach.home.address.label = dirección de tu diario

journal.window.network.reach.home.address.unusable = esta dirección guardada no se puede usar para vincular.

journal.window.network.reach.host.address.disclosure = usar otra dirección

journal.window.network.reach.host.address.note = puede ser una dirección de tu propia red, de tu VPN o una dirección pública que hayas configurado tú, por ejemplo al reenviar un puerto en tu router.

journal.window.network.reach.host.address.apply.label = aplicar

journal.window.network.reach.host.address.clear.label = limpiar

journal.window.network.reach.home.candidates.label = elige una dirección para tu diario

journal.window.network.reach.home.candidates.refresh.fail = se guardó, pero no se pudo actualizar. se muestra la última dirección confirmada.

journal.window.network.reach.home.candidates.unavailable = no se pudieron revisar las direcciones de tu diario. todavía puedes escribir una abajo.

journal.window.network.home.candidates.error = no se pudieron revisar las direcciones de tu diario

journal.window.network.reach.vpn.candidate.label = dirección VPN

journal.window.network.reach.vpn.use.this = usar esto

journal.window.network.reach.device.addresses.label = direcciones que usan tus dispositivos

journal.window.network.reach.device.address.local = red local

journal.window.network.reach.device.address.vpn = VPN

journal.window.network.reach.spl.active.body = tus dispositivos se conectan con tu diario por internet, estés donde estés.

journal.window.network.reach.spl.trust.line = la conexión está cifrada de extremo a extremo. { $company } y Cloudflare pueden ver cuándo se conectaron tu dispositivo y tu diario y cuántos datos pasaron, pero no su contenido.

journal.window.network.reach.spl.manage.label = administrar tu red privada en el portal de servicios →

journal.window.network.reach.spl.connecting.note = tu diario se está conectando. esto suele ser rápido.

journal.window.network.check.again.label = revisar de nuevo

journal.window.network.check.pairing.cta = revisar vinculación

journal.window.network.pair.start.fail.body = no se pudo empezar a vincular. vuelve a intentarlo.

journal.window.network.pair.start.paired.device.body = la vinculación no empezó. termina de vincular este dispositivo primero.

journal.window.network.private.link.disable.cta = desactivar red privada

journal.window.network.private.link.disable.confirm = ¿desactivar tu red privada? hasta que la vuelvas a activar, tus dispositivos solo podrán conectarse con tu diario por tu propia red wifi o VPN. los dispositivos siguen vinculados. desactivarla aquí no cambia nada en el portal de servicios.

journal.window.network.private.link.setting.up = configurando tu red privada…

journal.window.network.private.link.portal.cta = continuar para aprobar →

journal.window.network.private.link.setup.success = tu red privada está activada. tus dispositivos pueden conectar con tu diario desde cualquier lugar.

journal.window.network.private.link.setup.failed = no se pudo terminar de configurar tu red privada.

journal.window.network.private.link.needs.subscription.headline = la red privada todavía no está activada

journal.window.network.private.link.needs.subscription.detail = tu consentimiento está guardado. termina de activarla en el portal de servicios en el plazo de una hora y tu diario detectará el cambio por sí solo.

journal.window.network.private.link.needs.subscription.cta = abrir el portal de servicios

journal.window.network.private.link.disable.success = la red privada está desactivada. tus dispositivos aún pueden conectarse por tu red wifi o VPN.

journal.window.network.private.link.disable.failed = no se pudo desactivar tu red privada. sigue activada. vuelve a intentarlo.

journal.window.network.private.link.needs.repair = tu red privada necesita configurarse de nuevo.

journal.window.network.private.link.retry.cta = reintentar

journal.window.network.private.link.timeout.body = tu red privada no respondió a tiempo. vuelve a intentarlo.

journal.window.network.device.pair.cta = vincular un dispositivo

journal.window.network.device.empty.title = todavía no hay dispositivos conectados

journal.window.network.device.empty.body = vincula un dispositivo para leer tu diario donde vayas.

journal.window.network.unpair.body = este dispositivo pierde el acceso de inmediato. la sincronización de la biblioteca de fotos y las notificaciones de este dispositivo se detienen hasta que lo vuelvas a vincular. lo que todavía no llegó a tu diario se queda solo en el dispositivo. los recuerdos que ya están en tu diario siguen a salvo.

journal.window.network.identity.header.label = este es tu diario

journal.window.network.identity.id.label = id del diario

journal.window.network.identity.id.copy.label = copiar

journal.window.network.identity.id.copy.success.toast = id del diario copiado

journal.window.network.identity.id.copy.fail.toast = no se pudo copiar el id del diario

journal.window.network.app.onoff.sub.byo.closed = activada, cerrada a los dispositivos de tu red

journal.window.network.local.network.this.pc = cerrado a los dispositivos en tu red

journal.window.network.local.network.this.pc.note = la app de solstone de esta computadora todavía puede vincularse desde "vincular un dispositivo". los demás dispositivos también pueden hacerlo cuando actives tu red privada. para vincular un teléfono u otra computadora por tu propia red, abre tu diario a los dispositivos de esa red.

journal.window.network.local.network.other.devices.note = los dispositivos pueden vincularse por tu red privada cuando está activada. abre tu diario a los dispositivos de tu red para vincular directamente.

journal.window.network.local.network.windows.asks.note = windows puede entonces preguntar si journal puede usar la red, y en una cuenta estándar un administrador tiene que permitirlo.

journal.window.network.local.network.open.cta = abrir a los dispositivos de tu red

journal.window.network.local.network.open = abierto a los dispositivos de tu red

journal.window.network.local.network.open.note = los dispositivos en la misma red pueden vincularse directamente con tu diario.

journal.window.network.local.network.firewall.note = si windows no preguntó y un dispositivo todavía no puede conectar con tu diario, una elección anterior en windows puede estar bloqueando journal. un administrador puede permitirlo en { $windowsSecurity }, bajo { $windowsPath }.

journal.window.network.local.network.firewall.blocked = windows está impidiendo que los dispositivos de tu red se conecten con tu diario.

journal.window.network.local.network.firewall.blocked.note = windows tiene una regla de bloqueo de entrada para journal, que puede permanecer después de elegir Cancelar. un administrador tiene que abrir { $windowsRules } y quitar las reglas de bloqueo para { $executable } de este diario, y luego permitir journal en el firewall. después, vuelve a cargar esta vista.

journal.window.network.local.network.close.cta = cerrar a los dispositivos en tu red

journal.window.network.local.network.close.confirm = ¿cerrar tu diario a los dispositivos en tu red? cualquier dispositivo conectado por tu red ahora se desconectará.

journal.window.network.local.network.not.reachable = los dispositivos no pueden conectarse con tu diario en este momento.

journal.window.network.local.network.failed = no se pudo cambiar el acceso a tu diario desde los dispositivos de tu red. vuelve a intentarlo.

journal.window.network.pair.local.network.closed.body = tu diario está cerrado a los dispositivos de tu red, así que un teléfono u otra computadora todavía no puede conectar con él para vincularse. abrirlo permite que los dispositivos en el mismo wifi o VPN se vinculen directamente con tu diario. también puedes vincular la app de solstone en esta computadora, o configurar el servidor de retransmisión que { $company } opera para vincular desde cualquier lugar.

journal.window.network.pair.local.network.closed.without.local.body = tu diario está cerrado a los dispositivos de tu red. ábrelo para vincular dispositivos en el mismo wifi o VPN, o configura el servidor de retransmisión que { $company } opera para vincular desde cualquier lugar.

journal.window.network.pair.this.computer.cta = vincular la app de solstone en esta computadora

journal.window.network.private.link.disable.confirm.closed = ¿desactivar tu red privada? mientras el acceso por la red local esté desactivado, tus otros dispositivos no podrán conectarse con tu diario. los dispositivos siguen vinculados y desactivar la red privada aquí no cambia nada en el portal de servicios.

journal.window.network.private.link.disable.success.closed = la red privada está desactivada. permite el acceso por la red local o vuelve a activar la red privada para que otros dispositivos puedan conectarse con tu diario.

journal.window.network.local.network.agents.note = tu diario se queda abierto a los dispositivos en tu red mientras "agentes en tu red" está activado.

journal.window.network.local.network.agents.closes.note = se les cierra cuando lo desactivas en agentes.

journal.window.local.access.consent.needed = abrir el acceso local permite que cualquier cuenta en la computadora de tu diario, y cualquier programa que se ejecute ahí, abra tu diario sin preguntar. confirma para activarlo.

journal.window.local.access.heading = abre tu diario

journal.window.local.access.invalid.open = indica si el acceso local está abierto: { $slot1 } o { $slot2 }.

journal.window.local.access.link.expired = este enlace ya se usó o está vencido.

journal.window.local.access.save.failed = no se pudo guardar tu elección. vuelve a intentarlo, por favor.

journal.window.local.access.unavailable = esta opción necesita la conexión privada de tu diario, que ahora mismo no se está ejecutando en la computadora de tu diario. el acceso local sigue abierto hasta que esa conexión se esté ejecutando.

journal.window.network.accessible.label.your.journal.not.set.up.yet = tu diario, todavía sin configurar

journal.window.network.accessible.label.your.journal.s.mark.unavailable.right = la marca de tu diario, no disponible ahora

journal.window.network.accessible.name.close = cerrar

journal.window.network.accessible.name.devices = dispositivos

journal.window.network.accessible.name.how.your.devices.reach.your.journal = cómo se conectan tus dispositivos con tu diario

journal.window.network.address.home.address.hostname.unsupported = esto necesita una dirección IP. para conectar con tu diario por nombre desde cualquier lugar, activa tu red privada.

journal.window.network.button.label.cancel.edit = cancelar edición

journal.window.network.button.label.clear.your.name = borrar tu nombre

journal.window.network.button.label.forget = olvidar

journal.window.network.button.label.forget.this.device = olvidar este dispositivo

journal.window.network.button.label.keep.it = conservarlo

journal.window.network.button.label.save.name = guardar nombre

journal.window.network.button.label.unpair = desvincular

journal.window.network.connection.line.labels.connected.connected.now = conectado ahora

journal.window.network.connection.line.labels.disconnected.not.connected.right.now = no está conectado ahora

journal.window.network.connection.line.labels.stale.connection.not.reporting = sin novedades de la conexión

journal.window.network.delivery.adding = agregando ahora

journal.window.network.delivery.connection.unavailable = conexión no disponible

journal.window.network.delivery.earlier = agregado antes

journal.window.network.delivery.failing = subidas rechazadas

journal.window.network.delivery.group.labels.adding.adding.to.your.journal.now = agregando ahora a tu diario

journal.window.network.delivery.group.labels.failing.not.adding.right.now = no está agregando ahora

journal.window.network.delivery.group.labels.never.nothing.added.yet = todavía no se agregó nada

journal.window.network.delivery.group.labels.quiet.quiet.for.a.while = en silencio desde hace un rato

journal.window.network.delivery.group.labels.recent.added.recently = agregado hace poco

journal.window.network.delivery.group.labels.unknown.delivery.unavailable = entrega no disponible

journal.window.network.delivery.never = todavía no se agregó nada

journal.window.network.delivery.pair.image = QR para vincular

journal.window.network.delivery.unknown = entrega no disponible

journal.window.network.disclosure.label.device.details = detalles del dispositivo

journal.window.network.error.access.basis.required = se necesita la base de acceso

journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a = el registro de clientes autorizados contiene un identificador de cliente duplicado

journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid = el registro de clientes autorizados no es válido

journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not = no se pudo leer el registro de clientes autorizados

journal.window.network.error.client.description.unreadable.client.description.store.could.not = no se pudo leer el almacén de descripciones de clientes

journal.window.network.error.device.activity.unavailable.the.delivery.record.for.this = no se pudo leer el registro de entrega de este dispositivo, así que no se puede olvidar ahora.

journal.window.network.error.device.has.delivered.this.device.has.added.material = este dispositivo agregó material a tu diario, así que no se puede olvidar desde aquí. en su lugar, desvincúlalo desde los detalles del dispositivo.

journal.window.network.error.device.is.this.host.this.is.the.computer.your = esta es la computadora donde vive tu diario. esta computadora no se puede olvidar desde aquí.

journal.window.network.error.internal.error.couldn.t.read.journal.config = no se pudo leer la configuración del diario

journal.window.network.error.internal.error.couldn.t.unpair.this.device = no se pudo desvincular este dispositivo

journal.window.network.error.invalid.operation.for.state.device.label.matches.more.than = la etiqueta del dispositivo coincide con más de un dispositivo vinculado

journal.window.network.error.linked.device.access.required = se necesita acceso del dispositivo vinculado

journal.window.network.error.linked.device.revoked.or.unlisted = acceso revocado o dispositivo vinculado fuera de la lista

journal.window.network.error.local.network.closed.your.journal.is.closed.to = tu diario está cerrado a tu red. ábrelo para vincular otro dispositivo directamente o activa tu red privada para hacerlo por el servidor de retransmisión.

journal.window.network.error.missing.required.field.fingerprint.or.device.label.is = se necesita fingerprint o device_label

journal.window.network.error.missing.required.field.nonce.is.required = se necesita el nonce

journal.window.network.error.missing.required.field.that.device.couldn.t.be = no se pudo identificar ese dispositivo.

journal.window.network.error.pair.window.manager.unavailable = gestor de la ventana de vinculación no disponible

journal.window.network.error.paired.device.not.found.paired.device.not.found = no se encontró el dispositivo vinculado

journal.window.network.error.pairing.request.invalid.owner.access.is.required = se necesita acceso del propietario

journal.window.network.error.pairing.request.invalid.pairing.nonce.does.not.match = el nonce de vinculación no coincide con el canal de vinculación

journal.window.network.error.pairing.request.invalid.pairing.request.could.not.be = no se pudo completar la solicitud de vinculación

journal.window.network.error.pairing.request.invalid.pairing.request.must.be.an = la solicitud de vinculación tiene que ser un objeto

journal.window.network.error.pairing.request.invalid.pairing.requires.a.pairing.carrier = la vinculación requiere un canal de vinculación

journal.window.network.error.relay.access.is.unavailable = el acceso al servidor de retransmisión no está disponible

journal.window.network.error.relay.service.configuration.changed = cambió la configuración del servidor de retransmisión

journal.window.network.error.same.computer.pairing.unavailable.same.computer.pairing.isn.t = la vinculación en la misma computadora no está disponible donde está tu diario

journal.window.network.error.service.operation.failed.couldn.t.save.your.journal = no se pudo guardar la dirección de tu diario

journal.window.network.error.the.choice.couldn.t.be.saved.nothing.changed = no se pudo guardar la elección. nada cambió.

journal.window.network.error.the.journal.is.stopping = el diario se está deteniendo.

journal.window.network.field.label.your.name.for.this.device = tu nombre para este dispositivo

journal.window.network.heading.can.t.reach.pairing.service = no se puede conectar con tu diario ahora

journal.window.network.heading.couldn.t.load.network = no se pudo cargar la red

journal.window.network.heading.your.devices.couldn.t.be.loaded = no se pudieron cargar tus dispositivos.

journal.window.network.local.network.agents.on = tu diario sigue abierto a los dispositivos de tu red mientras "agentes en tu red" está activado. se les cierra cuando lo desactivas en agentes.

journal.window.network.offered.busy = la operación del servicio ya está en curso. vuelve a intentarlo en un momento.

journal.window.network.operation.busy = la operación ya está en curso

journal.window.network.paired.day = vinculado el{ $slot1 }{ $date }

journal.window.network.section.heading.devices = dispositivos

journal.window.network.status.text.checking.your.journal = revisando tu diario…

journal.window.network.status.text.continue.to.approve = continuar para aprobar →

journal.window.network.status.text.couldn.t.copy.journal.id = no se pudo copiar el id del diario

journal.window.network.status.text.journal.id.copied = id del diario copiado

journal.window.network.status.text.open.the.services.portal = abrir el portal de servicios

journal.window.network.status.text.time.unavailable = hora no disponible

journal.window.network.status.text.try.again = reintentar

journal.window.network.text.loading.network = cargando la red…

journal.window.network.title.pair.qr = QR para vincular

journal.window.network.unpair.action = desvincular dispositivo

journal.window.network.visible.text.connection = conexión

journal.window.network.visible.text.delivery.detail = detalle de entrega

journal.window.network.visible.text.device.details.haven.t.been.shared = los detalles del dispositivo todavía no se compartieron.

journal.window.network.visible.text.device.id = id del dispositivo

journal.window.network.visible.text.journal = diario

journal.window.network.visible.text.last.added = última incorporación

journal.window.network.visible.text.last.check.in = último contacto

journal.window.network.visible.text.last.journal.segment = último segmento del diario

journal.window.network.visible.text.leave.blank.to.use.the.device = déjalo en blanco para usar el nombre que indicó el dispositivo, si está disponible.

journal.window.network.visible.text.loading.devices = cargando dispositivos…

journal.window.network.visible.text.mark = marca

journal.window.network.visible.text.still.working = todavía en curso…

journal.window.network.visible.text.unavailable = no disponible

journal.window.network.visible.text.use.this = usar esto

journal.window.network.visible.text.your = tu

journal.window.network.window.explanation.a.device.can.add.material.without = un dispositivo puede agregar material sin volver a hacer contacto, así que estos dos pueden diferir.

journal.window.network.window.explanation.couldn.t.confirm.the.save.check = no se pudo confirmar el guardado. revisa el nombre actual antes de volver a intentarlo.

journal.window.network.window.explanation.couldn.t.finish.setting.up.your = no se pudo terminar de configurar tu red privada.

journal.window.network.window.explanation.couldn.t.finish.that.request = no se pudo terminar esa solicitud.

journal.window.network.window.explanation.couldn.t.turn.off.your.private = no se pudo desactivar tu red privada.

journal.window.network.window.explanation.link.pairing.link.clipboard.write.failed = enlace: no se pudo escribir el enlace de vinculación en el portapapeles

journal.window.network.window.explanation.private.network.isn.t.on.yet = la red privada todavía no está activada

journal.window.network.window.explanation.timed.out.waiting.for.your.private = se agotó el tiempo esperando tu red privada.

journal.window.network.window.explanation.use.a.shorter.name.without.control = usa un nombre más corto sin caracteres de control.

journal.window.network.window.explanation.your.private.network.is.off = tu red privada está desactivada.

journal.window.network.window.explanation.your.private.network.is.on = tu red privada está activada.

journal.window.network.window.explanation.your.private.network.needs.setting.up = tu red privada necesita configurarse de nuevo.

journal.window.network.window.state.text.another.journal = otro diario

journal.window.network.window.state.text.app.version = versión de la app

journal.window.network.window.state.text.device.type = tipo de dispositivo

journal.window.network.window.state.text.failed.to.unpair = no se pudo desvincular este dispositivo

journal.window.network.window.state.text.nothing.yet = todavía no hay nada

journal.window.network.window.state.text.reported.name = nombre informado

journal.window.network.window.state.text.setting.up.your.private.network = configurando tu red privada…

journal.window.network.window.state.text.this.device = este dispositivo

journal.window.sources.bluesky.state.attn.storage = tu diario no pudo guardar elementos nuevos de { $account }. revisa que tu diario tenga espacio libre. los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.state.attn.storage.short = no se pudieron guardar elementos nuevos de { $account }. revisa que tu diario tenga espacio libre.

journal.window.sources.catalog.device.glow.desc = un espacio privado que abres en la app de solstone para hablar o escribir en tu diario, y mostrar lo que hay a tu alrededor en teléfono o tableta.
journal.window.sources.catalog.device.glow.name = glow
journal.window.sources.copy.empty.no.devices.are.paired.yet = todavía no hay dispositivos vinculados.

journal.window.sources.copy.error.this.didn.t.load = esto no se cargó.

journal.window.sources.copy.import.import.files.from.other.apps = importar archivos de otras apps

journal.window.sources.copy.manage.manage.devices = administrar dispositivos

journal.window.sources.copy.nothing.nothing.added.yet = todavía no se agregó nada

journal.window.sources.copy.pair.pair.a.device = vincular un dispositivo

journal.window.sources.copy.retry.try.again = reintentar

journal.window.sources.copy.title.sources = fuentes

journal.window.sources.devices.attention = algunos elementos de este dispositivo no están llegando a tu diario.

journal.window.sources.devices.attention.with.sources = tu diario tiene problemas para recibir { $sources } de este dispositivo.

journal.window.sources.devices.unused.summary = { $quantity ->
    [one] 1 dispositivo sin nada agregado todavía
    [many] { $count } de dispositivos sin nada agregado todavía
   *[other] { $count } dispositivos sin nada agregado todavía
}

journal.window.sources.email.error.storage = tu diario no pudo guardar lo que llegó del correo electrónico. revisa que tu diario tenga espacio libre y luego vuelve a intentarlo. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.gmail.recover.warning = cambiar a una contraseña de aplicación quita tu inicio de sesión de Google guardado.

journal.window.sources.email.gmail.signout.warning = cuando puede, tu diario le pide a Google que quite el acceso de solstone a este buzón.

journal.window.sources.email.row.attention.storage = no se pudo guardar el correo nuevo. revisa que tu diario tenga espacio libre.

journal.window.sources.email.steady.action.switch = cambiar de buzón

journal.window.sources.email.steady.boundary.fold.body = si eliminas de tu buzón un correo al que respondiste, tu respuesta se queda sin el mensaje eliminado. los archivos adjuntos que pertenecían solo al correo eliminado se quitan con él.

journal.window.sources.email.steady.boundary.fold.summary = qué pasa con las respuestas y los archivos adjuntos

journal.window.sources.email.switch.banner = buzón actual: { $account }. al cambiar, solo se reemplaza después de que termines de conectar un buzón nuevo.

journal.window.sources.email.switch.banner.back = conservar { $account }

journal.window.sources.facebook.activity.reaction = reacción a algo en { $slot1 }.

journal.window.sources.ha.add = conectar otro hogar

journal.window.sources.ha.address = dirección de Home Assistant

journal.window.sources.ha.alone = solo eventos del hogar

journal.window.sources.ha.cancel = cancelar

journal.window.sources.ha.change = si eliges a otra persona, tu diario empieza a guardar sus llegadas y salidas a partir de ahora.

journal.window.sources.ha.check = revisar ahora

journal.window.sources.ha.checked = última revisión

journal.window.sources.ha.confirm = empezar a sincronizar

journal.window.sources.ha.connect = iniciar sesión en Home Assistant

journal.window.sources.ha.date = fecha de inicio (opcional)

journal.window.sources.ha.description = trae a tu diario llegadas, salidas, cambios en puertas y cerraduras, toques de timbre, alarmas y cambios de alimentación.

journal.window.sources.ha.disconnect = desconectar

journal.window.sources.ha.earliest = primer cambio encontrado

journal.window.sources.ha.edit = cambiar dirección o persona

journal.window.sources.ha.empty = todavía no hay momentos.

journal.window.sources.ha.error.address = ingresa la dirección de Home Assistant en la red doméstica, sin nombre de página ni datos de inicio de sesión.

journal.window.sources.ha.error.busy = hay otra revisión u otro inicio de sesión en curso. vuelve a intentarlo en breve.

journal.window.sources.ha.error.cancelled = este inicio de sesión terminó. empieza de nuevo para conectar.

journal.window.sources.ha.error.changed = la dirección o la cuenta cambió. revisa la dirección e inicia sesión de nuevo.

journal.window.sources.ha.error.date = elige hoy o una fecha anterior.

journal.window.sources.ha.error.gap = falta un cambio de Home Assistant en Historial. revisa qué dispositivos registra Home Assistant.

journal.window.sources.ha.error.history = revisa que Historial esté activado en Home Assistant.

journal.window.sources.ha.error.large = hay demasiado historial para leerlo de una sola vez.

journal.window.sources.ha.error.login = inicia sesión de nuevo en Home Assistant para reanudar las revisiones.

journal.window.sources.ha.error.response = Home Assistant envió una respuesta que tu diario no pudo leer. revisa tu versión de Home Assistant.

journal.window.sources.ha.error.selection = elige tu persona de nuevo. tu diario puede seguir guardando eventos del hogar.

journal.window.sources.ha.error.storage = tu diario no pudo leer ni guardar la conexión. revisa el espacio y los permisos en la unidad de tu diario.

journal.window.sources.ha.error.tracker = esta persona no tiene dispositivo de seguimiento. vincula uno en Home Assistant para guardar llegadas y salidas.

journal.window.sources.ha.error.trust = elige HTTPS o confirma que confías en esta red doméstica.

journal.window.sources.ha.error.unsupported = tu diario no pudo confirmar que esta dirección admita el inicio de sesión. revisa la dirección y tu versión de Home Assistant.

journal.window.sources.ha.example = usa la dirección que abres en casa, incluidos http:// o https:// y el puerto. tanto este dispositivo como tu diario deben poder conectarse a esa dirección.

journal.window.sources.ha.finish = terminar de iniciar sesión

journal.window.sources.ha.grant = inicia sesión desde tu red doméstica. Home Assistant le da a tu diario el mismo acceso que tienes, incluido el control de dispositivos. tu diario usa este acceso para leer Home Assistant, nunca para controlar dispositivos.

journal.window.sources.ha.latest = momento más reciente

journal.window.sources.lunchmoney.name = Lunch Money

journal.window.sources.lunchmoney.description = trae a tu diario las transacciones de las cuentas que elijas.

journal.window.sources.lunchmoney.token = token personal de API de la página para desarrolladores de Lunch Money

journal.window.sources.lunchmoney.choose = elegir cuentas

journal.window.sources.lunchmoney.history = todo el historial de transacciones de las cuentas que elijas pasa a tu diario, empezando por lo más reciente. después, tu diario revisa cada hora. las transacciones que elimines en Lunch Money pueden quedarse en tu diario.

journal.window.sources.lunchmoney.cash = efectivo

journal.window.sources.lunchmoney.synced = sincronizada

journal.window.sources.lunchmoney.manual = manual

journal.window.sources.lunchmoney.estimate = revisar estimación

journal.window.sources.lunchmoney.start = iniciar sincronización

journal.window.sources.lunchmoney.add = conectar otro presupuesto

journal.window.sources.lunchmoney.remove = al desconectar, se quita el token guardado. las transacciones que ya están en tu diario se conservan.

journal.window.sources.lunchmoney.error.token = revisa el token o crea uno nuevo en Lunch Money.

journal.window.sources.lunchmoney.error.selection = elige al menos una cuenta disponible o efectivo.

journal.window.sources.lunchmoney.error.changed = este token pertenece a otro presupuesto. revísalo y vuelve a intentarlo.

journal.window.sources.lunchmoney.error.limited = Lunch Money le pidió a tu diario que espere. vuelve a intentarlo en unos minutos.

journal.window.sources.lunchmoney.error.failed = no se completó la revisión. revisa tu conexión y vuelve a intentarlo.

journal.window.sources.ha.name = Home Assistant

journal.window.sources.ha.never = ninguno todavía

journal.window.sources.ha.no.devices = todavía no hay dispositivos compatibles. una vez conectado, tu diario revisa automáticamente si hay nuevos dispositivos.

journal.window.sources.ha.off = desconectado

journal.window.sources.ha.open = abrir Home Assistant

journal.window.sources.ha.paste = si el navegador no puede abrir la última página, copia su dirección completa y pégala aquí

journal.window.sources.ha.pause = pausar

journal.window.sources.ha.paused = en pausa

journal.window.sources.ha.person = tu diario guarda los cambios en la ubicación de esta persona, incluidas las zonas con nombre. omite el historial de ubicación de todas las demás personas.

journal.window.sources.ha.range = déjalo en blanco para empezar con los últimos diez días. se revisa cada cinco minutos mientras está en ejecución. Home Assistant puede conservar menos historial.

journal.window.sources.ha.recent = momentos recientes

journal.window.sources.ha.remove = al desconectar, se detienen las nuevas revisiones y se conservan los momentos guardados. para quitar un momento, abre su día y muévelo a la papelera.

journal.window.sources.ha.resume = reanudar

journal.window.sources.ha.retry = reintentar

journal.window.sources.ha.revoke = tu diario quitó el inicio de sesión. abre tu perfil de Home Assistant y revoca el acceso en seguridad.

journal.window.sources.ha.since = revisando desde

journal.window.sources.ha.through = revisado hasta

journal.window.sources.ha.trust = confío en esta red doméstica. con HTTP, alguien que pueda leer el tráfico podría iniciar sesión como yo y controlar mis dispositivos.

journal.window.sources.ha.unavailable = tu diario no pudo conectarse con Home Assistant. revisa la dirección y la red doméstica.

journal.window.sources.ha.untracked = sin rastreador

journal.window.sources.ha.waiting = termina de iniciar sesión y luego vuelve aquí.

journal.window.sources.ha.who = ¿qué persona eres?

journal.window.sources.ha.working = revisando Home Assistant…

journal.window.sources.lede.when.your.devices.last.added.something = cuándo tus dispositivos agregaron algo a tu diario por última vez.

journal.window.sources.months.label.april = abril

journal.window.sources.months.label.august = agosto

journal.window.sources.months.label.december = diciembre

journal.window.sources.months.label.february = febrero

journal.window.sources.months.label.january = enero

journal.window.sources.months.label.july = julio

journal.window.sources.months.label.june = junio

journal.window.sources.months.label.march = marzo

journal.window.sources.months.label.may = mayo

journal.window.sources.months.label.november = noviembre

journal.window.sources.months.label.october = octubre

journal.window.sources.months.label.september = septiembre

journal.window.sources.oura.attention.auth = Oura ya no acepta este inicio de sesión. vuelve a iniciar sesión para continuar.

journal.window.sources.oura.attention.membership = Oura dice que esta cuenta no tiene una membresía activa, así que no se recibe nada nuevo. renueva tu membresía en Oura para continuar.

journal.window.sources.source.or.date.unit.label.audio = audio

journal.window.sources.source.or.date.unit.label.browsers = navegadores

journal.window.sources.source.or.date.unit.label.calendar = calendario

journal.window.sources.source.or.date.unit.label.camera = cámara

journal.window.sources.source.or.date.unit.label.glow = glow
journal.window.sources.source.or.date.unit.label.location = ubicación

journal.window.sources.source.or.date.unit.label.obsidian = Obsidian

journal.window.sources.source.or.date.unit.label.screen = pantalla

journal.window.sources.source.or.date.unit.label.screenshots = capturas de pantalla

journal.window.sources.source.or.date.unit.label.terminal = terminal

journal.window.sources.source.or.date.unit.label.watch = reloj

journal.window.support.report.automatic.disclosure = el diario no envía un reporte ni te registra con soporte por su cuenta.

journal.window.support.report.open = hacer un reporte

journal.window.support.report.open.failed = no se pudo abrir el reporte. inténtalo de nuevo.

journal.window.support.report.review.disclosure = haz un reporte aquí. vas a revisar todo antes de que el diario abra el sitio de soporte.

journal.window.support.requests.link = seguir solicitudes

journal.window.system.health.backlog.age.day = { $quantity ->
    [one] 1 día
    [many] { $count } días
   *[other] { $count } días
}

journal.window.system.health.backlog.age.hour = { $quantity ->
    [one] 1 hora
    [many] { $count } horas
   *[other] { $count } horas
}

journal.window.system.health.backlog.age.minute = { $quantity ->
    [one] 1 minuto
    [many] { $count } minutos
   *[other] { $count } minutos
}

journal.window.system.health.backlog.day.a.chatgpt.usage.limit.was.reached.check.usage.and.app.limits.in.chatgpt = se alcanzó un límite de uso de ChatGPT. revisa el uso y los límites de la app en la configuración de ChatGPT

journal.window.system.health.backlog.day.a.processing.step.keeps.failing.try.again = un paso del procesamiento sigue fallando. vuelve a intentarlo

journal.window.system.health.backlog.day.a.setting.s.missing.check.your.journal.s.setup = falta una configuración. revisa la configuración inicial de tu diario

journal.window.system.health.backlog.day.confidential.processing.isn.t.active.for.this.journal.open.the.thinking = el procesamiento confidencial no está activo para este diario. abre la vista de razonamiento para ver por qué.

journal.window.system.health.backlog.day.original.raw.media.is.missing.or.damaged.re.import.it = falta el contenido multimedia original sin procesar o está dañado. vuelve a importar

journal.window.system.health.backlog.day.repair.has.stalled.try.again = la reparación se estancó. vuelve a intentarlo

journal.window.system.health.backlog.day.repair.is.having.trouble.keeping.up.may.need.a.hand = la reparación tiene problemas para seguir el ritmo. puede necesitar ayuda

journal.window.system.health.backlog.day.repair.status.is.unclear.right.now = el estado de la reparación no está claro en este momento

journal.window.system.health.backlog.day.repairing.itself.check.back.soon = se está reparando. vuelve a revisar pronto

journal.window.system.health.backlog.day.signed.out.of.chatgpt.sign.in.again.on.the.thinking.page = se cerró la sesión de ChatGPT. inicia sesión de nuevo en la página de razonamiento

journal.window.system.health.backlog.day.the.ai.model.spent.its.whole.reply.thinking.try.another.model.on.the.th = el modelo de IA dedicó toda su respuesta al razonamiento. prueba otro modelo en la página de razonamiento

journal.window.system.health.backlog.day.the.ai.provider.refused.a.request.retrying.won.t.help.this.is.a.defect = el proveedor de IA rechazó una solicitud. reintentar no ayudará. es un defecto que conviene reportar.

journal.window.system.health.backlog.day.the.ai.provider.was.unreachable.try.again = no se pudo conectar con el proveedor de IA. vuelve a intentarlo

journal.window.system.health.backlog.day.this.chatgpt.account.can.t.be.used.for.thinking.pick.another.provider.o = esta cuenta de ChatGPT no se puede usar para el razonamiento. elige otro proveedor en la página de razonamiento

journal.window.system.health.backlog.day.this.day.s.remaining.content.still.will.not.fit.the.on.device.model.aft = incluso tras el recorte, lo que queda de ese día no cabe en el modelo del dispositivo. se seguirá intentando

journal.window.system.health.backlog.day.waiting.to.retry.automatically.no.action.needed.yet = en espera de reintentar automáticamente. todavía no hace falta ninguna acción

journal.window.system.health.backlog.day.your.ai.provider.turned.down.your.key.check.it.on.the.thinking.page = tu proveedor de IA rechazó tu clave. revísala en la página de razonamiento

journal.window.system.health.backlog.verdict.age.unknown = sin saber con certeza cuándo se actualizó el estado, tu diario no puede determinar si está al día.

journal.window.system.health.backlog.verdict.all.caught.up = tu diario ya está al día.

journal.window.system.health.backlog.verdict.caught.up = tu diario está al día.

journal.window.system.health.backlog.verdict.mixed = { $stuck_quantity ->
    [one] 1 día necesita ayuda. { $pending_quantity ->
        [one] 1 día más todavía se está poniendo al día.
        [many] { $pending_days } días más todavía se están poniendo al día.
       *[other] { $pending_days } días más todavía se están poniendo al día.
    }
    [many] { $stuck_days } días necesitan ayuda. { $pending_quantity ->
        [one] 1 día más todavía se está poniendo al día.
        [many] { $pending_days } días más todavía se están poniendo al día.
       *[other] { $pending_days } días más todavía se están poniendo al día.
    }
   *[other] { $stuck_days } días necesitan ayuda. { $pending_quantity ->
        [one] 1 día más todavía se está poniendo al día.
        [many] { $pending_days } días más todavía se están poniendo al día.
       *[other] { $pending_days } días más todavía se están poniendo al día.
    }
}

journal.window.system.health.backlog.verdict.pending = { $quantity ->
    [one] 1 día todavía se está poniendo al día.
    [many] { $count } días todavía se están poniendo al día.
   *[other] { $count } días todavía se están poniendo al día.
}

journal.window.system.health.backlog.verdict.stale.day = { $quantity ->
    [one] no está claro si tu diario está al día; la última actualización fue hace 1 día.
    [many] no está claro si tu diario está al día; la última actualización fue hace { $count } días.
   *[other] no está claro si tu diario está al día; la última actualización fue hace { $count } días.
}

journal.window.system.health.backlog.verdict.stale.hour = { $quantity ->
    [one] no está claro si tu diario está al día; la última actualización fue hace 1 hora.
    [many] no está claro si tu diario está al día; la última actualización fue hace { $count } horas.
   *[other] no está claro si tu diario está al día; la última actualización fue hace { $count } horas.
}

journal.window.system.health.backlog.verdict.stale.unknown = sin saber con certeza cuándo se actualizó el estado, tu diario no puede determinar si está al día.

journal.window.system.health.backlog.verdict.stuck = { $quantity ->
    [one] al día, excepto 1 día que necesita ayuda.
    [many] al día, excepto { $count } días que necesitan ayuda.
   *[other] al día, excepto { $count } días que necesitan ayuda.
}

journal.window.system.health.backlog.verdict.unclear.now = no está claro si tu diario está al día ahora mismo.

journal.window.system.health.index.behind.count = { $quantity ->
    [one] la búsqueda está incorporando 1 cambio de tu diario.
    [many] la búsqueda está incorporando { $count } cambios de tu diario.
   *[other] la búsqueda está incorporando { $count } cambios de tu diario.
}

journal.window.system.health.index.building = la búsqueda todavía se está preparando.

journal.window.system.health.index.catching.up = la búsqueda se está poniendo al día con tu diario.

journal.window.system.health.index.check.overdue = la revisión diaria de búsqueda lleva más de dos días sin terminar. algunos cambios quizá no aparezcan.

journal.window.system.health.index.classification.stalled = la búsqueda dejó de clasificar algunas entradas más antiguas en tus facetas y necesita una reparación.

journal.window.system.health.index.damage.check = la búsqueda encontró un problema en su índice y lo está revisando.

journal.window.system.health.index.failed.deletions = no se pudieron sacar de la búsqueda algunas entradas que quitaste.

journal.window.system.health.index.failed.files = no se pudieron agregar a la búsqueda algunos cambios de tu diario.

journal.window.system.health.index.newer.generation = una versión más reciente de solstone actualizó la búsqueda por última vez. esta versión no añadirá cambios nuevos.

journal.window.system.health.index.ok = la búsqueda está al día con tu diario.

journal.window.system.health.index.queued.unavailable = la búsqueda no puede revisar sus actualizaciones en cola en este momento.

journal.window.system.health.index.repair = la búsqueda dejó de actualizarse y necesita una reparación.

journal.window.system.health.index.repeated.rebuild = la búsqueda tuvo que reconstruirse más de una vez esta semana, lo que puede indicar que el disco está fallando.

journal.window.system.health.index.retained.count = { $quantity ->
    [one] la búsqueda todavía muestra 1 entrada que ya no está en tu diario.
    [many] la búsqueda todavía muestra { $count } entradas que ya no están en tu diario.
   *[other] la búsqueda todavía muestra { $count } entradas que ya no están en tu diario.
}

journal.window.system.health.index.unreadable = la búsqueda no puede leer su índice en este momento.

journal.window.system.health.not.yet.engine = tu diario empieza a ponerse al día cuando elijas dónde se ejecuta el razonamiento.

journal.window.system.health.not.yet.engine.byo = tu diario empieza a ponerse al día una vez que tu propio modelo esté configurado.

journal.window.system.health.not.yet.engine.local = tu diario empieza a ponerse al día una vez que el razonamiento local esté configurado.

journal.window.system.health.not.yet.engine.spp = tu diario empieza a ponerse al día una vez que el procesamiento confidencial esté configurado.

journal.window.system.health.not.yet.first.night = vas a ver si tu diario está al día después de su primera noche.

journal.window.system.health.not.yet.search = la búsqueda se pone al día durante la noche.

journal.window.system.health.unfinished.template.many.days = no se pudo terminar de procesar { $slot1 } actividades. la más antigua: { $slot2 }

journal.window.system.health.unfinished.template.many.one.day = no se pudo terminar de procesar { $slot1 } actividades de { $slot2 }

journal.window.system.health.unfinished.template.one = no se pudo terminar de procesar una actividad de { $slot1 }

journal.window.settings.accessible.name.close = cerrar

journal.window.settings.accessible.name.close.add.custom.activity = cerrar el cuadro para agregar una actividad personalizada

journal.window.settings.accessible.name.close.add.facet = cerrar el cuadro para agregar una faceta

journal.window.settings.accessible.name.facet.settings = configuración de la faceta

journal.window.settings.accessible.name.settings.section = sección de configuración

journal.window.settings.accessible.name.settings.sections = secciones de configuración

journal.window.settings.activities.detail.either.id.or.name.is.required = Se requiere el id o el nombre

journal.window.settings.activities.detail.icon.must.be.a.lucide.name = el ícono debe tener un nombre de { $slot1 }; envía el emoji en el campo emoji

journal.window.settings.activities.detail.invalid.priority = prioridad no válida

journal.window.settings.activities.detail.name.is.required.for.custom.activities = el nombre es obligatorio para las actividades personalizadas

journal.window.settings.activity.default.add = haz clic para agregar

journal.window.settings.activity.default.ai.conversation.description = Conversaciones con asistentes de IA como ChatGPT, Claude y Gemini

journal.window.settings.activity.default.ai.conversation.name = Conversación con IA

journal.window.settings.activity.default.appointment.description = una cita en tu calendario

journal.window.settings.activity.default.appointment.name = cita

journal.window.settings.activity.default.browsing.description = Navegación web, investigación y lectura en línea

journal.window.settings.activity.default.browsing.name = Navegación

journal.window.settings.activity.default.call.description = una llamada que tienes planeada

journal.window.settings.activity.default.call.name = llamada

journal.window.settings.activity.default.celebration.description = una celebración en el calendario

journal.window.settings.activity.default.celebration.name = celebración

journal.window.settings.activity.default.coding.description = Programación, revisión de código y depuración

journal.window.settings.activity.default.coding.name = Programación

journal.window.settings.activity.default.deadline.description = una fecha límite que estás tratando de cumplir

journal.window.settings.activity.default.deadline.name = fecha límite

journal.window.settings.activity.default.design.description = Herramientas de diseño y edición de imágenes

journal.window.settings.activity.default.design.name = Diseño

journal.window.settings.activity.default.doctor.appointment.description = una cita médica en tu calendario

journal.window.settings.activity.default.doctor.appointment.name = cita con el médico

journal.window.settings.activity.default.email.description = Lectura y redacción de correo

journal.window.settings.activity.default.email.name = Correo

journal.window.settings.activity.default.errand.description = un pendiente que planeas hacer

journal.window.settings.activity.default.errand.name = pendiente

journal.window.settings.activity.default.event.description = un evento al que planeas asistir

journal.window.settings.activity.default.event.name = evento

journal.window.settings.activity.default.gaming.description = Juegos y entretenimiento

journal.window.settings.activity.default.gaming.name = Juegos

journal.window.settings.activity.default.media.description = Ver o escuchar programas, pódcasts y grabaciones

journal.window.settings.activity.default.media.name = Contenido multimedia

journal.window.settings.activity.default.meeting.description = Videollamadas, reuniones en persona y conferencias

journal.window.settings.activity.default.meeting.name = Reuniones

journal.window.settings.activity.default.messaging.description = Chat, Slack, Discord y mensajes de texto

journal.window.settings.activity.default.messaging.name = Mensajería

journal.window.settings.activity.default.music.description = Escucha de música y audio

journal.window.settings.activity.default.music.name = Música

journal.window.settings.activity.default.planning.description = Organización de horarios, gestión del calendario, preparación de reuniones y definición de la agenda

journal.window.settings.activity.default.planning.name = Planificación

journal.window.settings.activity.default.productivity.description = Hojas de cálculo, diapositivas y gestión de tareas

journal.window.settings.activity.default.productivity.name = Productividad

journal.window.settings.activity.default.reading.description = Libros, PDFs, artículos, resaltados y documentación

journal.window.settings.activity.default.reading.name = Lectura

journal.window.settings.activity.default.reminder.description = un recordatorio de algo próximo

journal.window.settings.activity.default.reminder.name = recordatorio

journal.window.settings.activity.default.social.description = Navegación e interacción en redes sociales

journal.window.settings.activity.default.social.name = Redes sociales

journal.window.settings.activity.default.terminal.description = Línea de comandos y sesiones de shell

journal.window.settings.activity.default.terminal.name = Terminal

journal.window.settings.activity.default.travel.description = viajes que tienes planeados

journal.window.settings.activity.default.travel.name = viaje

journal.window.settings.activity.default.video.description = Ver en pantalla videos y contenido por streaming

journal.window.settings.activity.default.video.name = Video

journal.window.settings.activity.default.writing.description = Documentos, notas y redacción de textos largos

journal.window.settings.activity.default.writing.name = Escritura

journal.window.settings.activity.icon.placeholder = p. ej., 🔬

journal.window.settings.button.label.about = acerca de

journal.window.settings.button.label.activities = actividades

journal.window.settings.button.label.activity.log = registro de actividad

journal.window.settings.button.label.add = + agregar

journal.window.settings.button.label.add.activity = agregar actividad

journal.window.settings.button.label.add.custom.activity = + agregar actividad personalizada

journal.window.settings.button.label.add.variant2 = agregar

journal.window.settings.button.label.appearance = apariencia

journal.window.settings.button.label.apply.color = aplicar color

journal.window.settings.button.label.apply.icon = aplicar ícono

journal.window.settings.button.label.build.the.list = listar originales para revisar

journal.window.settings.button.label.cancel = cancelar

journal.window.settings.button.label.check.now = revisar ahora

journal.window.settings.button.label.clean.up.logs = borrar registros antiguos

journal.window.settings.button.label.connect = conectar

journal.window.settings.button.label.copy = copiar

journal.window.settings.button.label.delete.logs = borrar registros antiguos

journal.window.settings.button.label.disconnect = desconectar

journal.window.settings.button.label.done = listo

journal.window.settings.button.label.erase.face.data = borrar datos faciales…

journal.window.settings.button.label.erase.face.data.variant2 = borrar datos faciales

journal.window.settings.button.label.facets = facetas

journal.window.settings.button.label.guide = guía

journal.window.settings.button.label.load.older = cargar registros anteriores

journal.window.settings.button.label.local.access = acceso local

journal.window.settings.button.label.mute = silenciar faceta

journal.window.settings.button.label.preview = vista previa

journal.window.settings.button.label.profile = perfil

journal.window.settings.button.label.show.older = mostrar anteriores

journal.window.settings.button.label.storage = almacenamiento

journal.window.settings.button.label.sync = sincronizar

journal.window.settings.button.label.transcription = transcripción

journal.window.settings.button.label.trash = papelera

journal.window.settings.button.label.try.again = reintentar

journal.window.settings.button.label.turn.on = activar

journal.window.settings.button.label.use.a.new.key = usar una clave nueva

journal.window.settings.button.label.use.emoji.instead = usar emoji en su lugar

journal.window.settings.button.label.vision = visión

journal.window.settings.config.detail.also.removing.erased.things.from.backups = quitar lo borrado también de las copias de seguridad: activado o desactivado

journal.window.settings.config.detail.backend = Backend no válido:{ $slot1 }{ $backend }. Debe ser uno de:{ $slot2 }{ $allowed }

journal.window.settings.config.detail.erase.window.days = días hasta que la papelera borre: entero de{ $slot1 }{ $min }{ $slot2 }a{ $slot3 }{ $max }

journal.window.settings.config.detail.faces.enabled.must.be.a.boolean = faces.enabled debe ser un booleano

journal.window.settings.config.detail.home.timezone.must.be.a.name = la zona horaria de casa debe ser un nombre como { $slot1 }

journal.window.settings.config.detail.macos.backend = Backend no válido: { $slot1 } no puede ejecutarse en una mac. Usa { $slot2 }.

journal.window.settings.config.detail.no.section.specified = No se especificó una sección

journal.window.settings.config.detail.owner.name.must.not.be.a = escribe un nombre, no una ruta de archivo.

journal.window.settings.config.detail.photo.suggestions.run.only.in.a = las sugerencias de foto de perfil solo funcionan en un diario en una computadora

journal.window.settings.config.detail.providers.byo.thinking.budget.must.be = providers.byo_thinking_budget debe ser uno de: 0, 8192, 16384, 32768

journal.window.settings.config.detail.request.must.be.an.object = la solicitud debe ser un objeto

journal.window.settings.config.detail.section.must.be.an.object = la sección debe ser un objeto

journal.window.settings.config.detail.transcribe.boolean = { $field }{ $slot1 }debe ser un booleano

journal.window.settings.config.detail.transcribe.parakeet.cpp.device.must.be = transcribe.parakeet-cpp.device debe ser uno de: auto, cpu

journal.window.settings.config.detail.unknown.section = Sección desconocida:{ $slot1 }{ $section }

journal.window.settings.consent.facet.delete.copy.back.back = atrás

journal.window.settings.consent.facet.delete.copy.busy.something.else.is.changing.it.right = algo más la está cambiando en este momento. vuelve a intentarlo en un minuto.

journal.window.settings.consent.facet.delete.copy.button.delete.this.facet = eliminar esta faceta

journal.window.settings.consent.facet.delete.copy.cancel.cancel = cancelar

journal.window.settings.consent.facet.delete.copy.erasenow.erase.now = borrar ahora

journal.window.settings.consent.facet.delete.copy.gone.it.s.no.longer.in.your = ya no está en tu diario.

journal.window.settings.consent.facet.delete.copy.last.facet.your.journal.needs.at.least.one = tu diario necesita al menos una faceta que no esté silenciada.

journal.window.settings.consent.facet.delete.copy.last.your.journal.needs.at.least.one = tu diario necesita al menos una faceta sin silenciar. para eliminar esta, primero activa otra faceta silenciada o agrega una nueva.

journal.window.settings.consent.facet.delete.copy.lead.this.erases.everything.in.the.facet = esto borra todo lo que hay en la faceta:

journal.window.settings.consent.facet.delete.copy.lead.this.moves.everything.in.the.facet = esto mueve todo lo que hay en la faceta:

journal.window.settings.consent.facet.delete.copy.list.its.activity.log = su registro de actividad

journal.window.settings.consent.facet.delete.copy.list.its.settings.and.the.activities.it = su configuración y las actividades que busca

journal.window.settings.consent.facet.delete.copy.list.the.activities.it.found.and.what = las actividades que encontró y lo que se escribió sobre ellas

journal.window.settings.consent.facet.delete.copy.list.the.notes.it.keeps.about.its = las notas que conserva sobre sus entidades

journal.window.settings.consent.facet.delete.copy.message.it.may.already.be.back.in = puede que ya haya vuelto a tu diario. recarga para revisar.

journal.window.settings.consent.facet.delete.copy.message.it.may.already.be.erased.reload = puede que ya se haya borrado. recarga para revisar.

journal.window.settings.consent.facet.delete.copy.message.it.may.already.be.in.the = puede que ya esté en la papelera. recarga para revisar.

journal.window.settings.consent.facet.delete.copy.message.it.s.back.in.your.journal = volvió a tu diario.

journal.window.settings.consent.facet.delete.copy.message.it.s.in.the.trash.you = está en la papelera. puedes volver a intentarlo desde ahí.

journal.window.settings.consent.facet.delete.copy.message.it.s.still.in.the.trash = sigue en la papelera. puedes volver a intentarlo desde ahí.

journal.window.settings.consent.facet.delete.copy.message.it.s.still.in.your.journal = sigue en tu diario.

journal.window.settings.consent.facet.delete.copy.movetotrash.move.to.trash = mover a la papelera

journal.window.settings.consent.facet.delete.copy.newname.a.new.facet.you.give.this = una faceta nueva a la que le des este nombre guardará esos segmentos.

journal.window.settings.consent.facet.delete.copy.opentrash.open.trash = abrir la papelera

journal.window.settings.consent.facet.delete.copy.reach.it.leaves.your.journal.now.and = sale de tu diario ahora y no se puede recuperar.

journal.window.settings.consent.facet.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = sale de tu diario ahora y se queda en la papelera. después se borra. puedes recuperarla hasta entonces.

journal.window.settings.consent.facet.delete.copy.recover.recover = recuperar

journal.window.settings.consent.facet.delete.copy.recovering.if.you.recover.it.what.came = si la recuperas, lo que entró a tu diario mientras estaba en la papelera no queda clasificado en ella, y un segmento que compartió con otra faceta puede no volver a ella.

journal.window.settings.consent.facet.delete.copy.stays.segments.sorted.into.it.and.the = los segmentos clasificados en ella, y las entidades asociadas a ella, se quedan en tu diario. los resúmenes en otra parte de tu diario no se borran y pueden seguir mencionándola.

journal.window.settings.consent.facet.delete.copy.stays.segments.sorted.into.it.and.the.variant2 = los segmentos clasificados en ella, y las entidades asociadas a ella, se quedan en tu diario. los resúmenes en otra parte de tu diario se quedan donde están y pueden seguir mencionándola.

journal.window.settings.consent.facet.delete.copy.title.couldn.t.move.that.to.the = no se pudo mover la faceta a la papelera

journal.window.settings.consent.facet.delete.copy.title.delete.this.facet = ¿eliminar esta faceta?

journal.window.settings.consent.facet.delete.copy.title.erase.this.facet.now = ¿borrar esta faceta ahora?

journal.window.settings.consent.facet.delete.copy.title.moved.to.the.trash = se movió a la papelera

journal.window.settings.consent.facet.delete.copy.title.your.journal.didn.t.answer = tu diario no respondió

journal.window.settings.consent.settings.feedback.close.local.access = cerrar el acceso local

journal.window.settings.consent.settings.feedback.close.local.access.to.this.computer = ¿cerrar el acceso local en la computadora de tu diario?

journal.window.settings.consent.settings.feedback.keep.it.closed = mantenerlo cerrado

journal.window.settings.consent.settings.feedback.keep.it.open = mantenerlo abierto

journal.window.settings.consent.settings.feedback.open.your.journal.to.everyone.on = ¿abrir tu diario a todas las personas en la computadora de tu diario?

journal.window.settings.consent.settings.feedback.yes.open.it = sí, abrirlo

journal.window.settings.consent.trash.copy.agentmany.anything.an.agent.already.read.stays = lo que un agente ya leyó se queda con ese agente.

journal.window.settings.consent.trash.copy.agentone.anything.an.agent.already.read.stays = cualquier cosa que un agente ya leyó se queda con él.

journal.window.settings.consent.trash.copy.attaching.this.stopped.part.way.through.being = la recuperación se detuvo a medias. tu diario sigue intentando completarla.

journal.window.settings.consent.trash.copy.audio.audio = audio

journal.window.settings.consent.trash.copy.backuplink.backup = copia de seguridad →

journal.window.settings.consent.trash.copy.body.body.data = datos del cuerpo

journal.window.settings.consent.trash.copy.bodymany.they.can.t.be.recovered.after = no se pueden recuperar después de esto.

journal.window.settings.consent.trash.copy.bodyone.it.can.t.be.recovered.after = no se puede recuperar después de esto.

journal.window.settings.consent.trash.copy.busy.something.else.is.changing.this.right = algo más está cambiando esto en este momento. vuelve a intentarlo en un minuto.

journal.window.settings.consent.trash.copy.cancel.cancel = cancelar

journal.window.settings.consent.trash.copy.confirmempty.empty.the.trash = ¿vaciar la papelera?

journal.window.settings.consent.trash.copy.detaching.this.stopped.part.way.into.the = el traslado a la papelera se detuvo a medias. tu diario sigue intentando completarlo.

journal.window.settings.consent.trash.copy.elsewhere.backups.your.journal.made.while.it = las copias de seguridad que tu diario hizo mientras estaba en otra carpeta se dejan como están.

journal.window.settings.consent.trash.copy.emptyfailed.couldn.t.empty.the.trash.what = no se pudo vaciar la papelera. lo que ves aquí sigue en ella. vuelve a intentarlo.

journal.window.settings.consent.trash.copy.emptytrash.empty.trash = vaciar la papelera

journal.window.settings.consent.trash.copy.entityhidden.hidden = oculta

journal.window.settings.consent.trash.copy.entityhiddenback.recovering.puts.it.back.hidden = al recuperarla queda oculta.

journal.window.settings.consent.trash.copy.entitysamename.another.entity.with.this.name.is = ya hay otra entidad con este nombre en tu diario. si recuperas esta, quedarán las dos.

journal.window.settings.consent.trash.copy.erasefailedmany.couldn.t.erase.those.so.they = no se pudieron borrar, así que siguen en la papelera. vuelve a intentarlo.

journal.window.settings.consent.trash.copy.erasefailedone.couldn.t.erase.that.so.it = no se pudo borrar eso, así que sigue en la papelera. vuelve a intentarlo.

journal.window.settings.consent.trash.copy.erasenow.erase.now = borrar ahora

journal.window.settings.consent.trash.copy.erasingsoon.erasing.soon = se borra pronto

journal.window.settings.consent.trash.copy.error.couldn.t.load.your.trash.reload = no se pudo cargar tu papelera. recarga la página para volver a intentarlo.

journal.window.settings.consent.trash.copy.facetreplaces.another.facet.with.this.name.is = ya hay otra faceta con este nombre en tu diario. si recuperas esta, vuelve al diario y se borra la otra con todo su contenido.

journal.window.settings.consent.trash.copy.gonemany.those.are.no.longer.in.the = ya no están en la papelera.

journal.window.settings.consent.trash.copy.gonemoreone.more.is.no.longer.in.the = 1 más ya no está en la papelera.

journal.window.settings.consent.trash.copy.goneone.that.s.no.longer.in.the = eso ya no está en la papelera.

journal.window.settings.consent.trash.copy.hidden.files.the.key.your.journal.uses.for = la clave de B2 que usa tu diario no permite eliminar archivos. B2 ocultó las copias. siguen en tu bucket hasta que las elimines o una regla de ciclo de vida quite los archivos ocultos.

journal.window.settings.consent.trash.copy.imported.things.you.imported = cosas que importaste

journal.window.settings.consent.trash.copy.importgone.its.import.is.no.longer.in = su importación ya no está en tu diario, así que esto no se puede recuperar.

journal.window.settings.consent.trash.copy.importintrash.recover.its.import.from.the.trash = recupera primero su importación de la papelera y después esto.

journal.window.settings.consent.trash.copy.importtrashed.its.import.is.in.the.trash = su importación está en la papelera. recupera primero la importación y después esto.

journal.window.settings.consent.trash.copy.legacy.archive.media.your.journal.archived.before.it = no se puede extraer sin riesgo el contenido multimedia que tu diario archivó antes de anotar dónde está cada archivo. por eso sigue en ese archivo de respaldo.

journal.window.settings.consent.trash.copy.location.location = ubicación

journal.window.settings.consent.trash.copy.locks.your.bucket.can.lock.files.against = tu bucket puede impedir que se eliminen archivos. las copias se quedan ahí hasta que termine el bloqueo y elimines esas versiones o el proveedor las quite según sus reglas.

journal.window.settings.consent.trash.copy.mademany.some.of.what.was.made.from = parte de lo que se hizo a partir de ellos en otra parte de tu diario puede seguir mencionándolos.

journal.window.settings.consent.trash.copy.madeone.some.of.what.was.made.from = parte de lo que se hizo a partir de eso en otra parte de tu diario puede seguir mencionándolo.

journal.window.settings.consent.trash.copy.mentionsmany.anything.elsewhere.in.your.journal.that = cualquier cosa en otra parte de tu diario que los mencione no se borra.

journal.window.settings.consent.trash.copy.mentionsone.anything.elsewhere.in.your.journal.that = cualquier cosa en otra parte de tu diario que lo mencione no se borra.

journal.window.settings.consent.trash.copy.mergegone.the.facet.these.were.merged.into = la faceta en la que se fusionaron estos ya no está en tu diario, así que no se pueden recuperar.

journal.window.settings.consent.trash.copy.mergenomanifest.recovering.puts.these.back.where.the = al recuperarlos, vuelven adonde la fusión los dejó, fuera de cualquier faceta.

journal.window.settings.consent.trash.copy.nametaken.this.can.t.be.recovered.while = esto no se puede recuperar mientras un archivo distinto está en su lugar en el segmento.

journal.window.settings.consent.trash.copy.originalsgomany.their.original.media.in.the.trash = su contenido multimedia original en la papelera se borra con ellos.

journal.window.settings.consent.trash.copy.originalsgoone.its.original.media.in.the.trash = su contenido multimedia original en la papelera se borra con eso.

journal.window.settings.consent.trash.copy.originalslive.recovering.puts.it.back.in.its = al recuperarlo, vuelve a su segmento. si la configuración de retención todavía lo marca, vuelve a la vista de originales la próxima vez que su lista se reconstruya.

journal.window.settings.consent.trash.copy.originalssegmentgone.its.segment.is.no.longer.in = su segmento ya no está en tu diario, así que esto no se puede recuperar.

journal.window.settings.consent.trash.copy.originalssegmenttrashed.its.segment.is.in.the.trash = su segmento está en la papelera. recupera primero el segmento y después esto.

journal.window.settings.consent.trash.copy.originalsstaysmany.their.segments.and.everything.made.from = sus segmentos y todo lo que se hizo a partir de ellos no se borran con ellos.

journal.window.settings.consent.trash.copy.originalsstaysone.its.segment.and.everything.made.from = su segmento y todo lo que se hizo a partir de eso no se borran con eso.

journal.window.settings.consent.trash.copy.other.other.things.in.your.journal = otras cosas en tu diario

journal.window.settings.consent.trash.copy.range.choose.a.number.from.to = elige un número del 1 al 30.

journal.window.settings.consent.trash.copy.recordingintrash.recover.its.segment.from.the.trash = recupera primero su segmento de la papelera y después esto.

journal.window.settings.consent.trash.copy.recover.recover = recuperar

journal.window.settings.consent.trash.copy.recoverfailedmany.couldn.t.recover.those.so.they = no se pudieron recuperar, así que siguen en la papelera. vuelve a intentarlo.

journal.window.settings.consent.trash.copy.recoverfailedone.couldn.t.recover.that.so.it = no se pudo recuperar eso, así que sigue en la papelera. vuelve a intentarlo.

journal.window.settings.consent.trash.copy.recoverstuckmany.couldn.t.recover.those.so.they = no se pudieron recuperar, así que siguen en la papelera.

journal.window.settings.consent.trash.copy.recoverstuckone.couldn.t.recover.that.so.it = no se pudo recuperar eso, así que sigue en la papelera.

journal.window.settings.consent.trash.copy.redirected.this.facet.s.name.now.leads = el nombre de esta faceta ahora lleva a otra faceta, así que no se puede recuperar.

journal.window.settings.consent.trash.copy.replaceconfirm.recover.and.replace = recuperar y reemplazar

journal.window.settings.consent.trash.copy.replaceone.another.facet.with.this.name.is = ya hay otra faceta con este nombre en tu diario. si recuperas esta, vuelve al diario y se borra la otra con todo su contenido.

journal.window.settings.consent.trash.copy.replacesomeone.facet.you.picked.has.another.with = ya hay otra faceta en tu diario con el mismo nombre que 1 de las que elegiste. si la recuperas, vuelve al diario y se borra la otra con todo su contenido.

journal.window.settings.consent.trash.copy.replacetitle.recover.and.replace = ¿recuperar y reemplazar?

journal.window.settings.consent.trash.copy.returned.the.same.segment.is.back.in = el mismo segmento ya volvió a tu diario. recuperar reemplaza esa copia.

journal.window.settings.consent.trash.copy.returnedimport.some.of.what.it.brought.in = parte de lo que trajo ya volvió a tu diario. recuperar reemplaza esas copias.

journal.window.settings.consent.trash.copy.returnedworkout.the.same.workout.is.back.in = el mismo entrenamiento ya volvió a tu diario. recuperar reemplaza esa copia.

journal.window.settings.consent.trash.copy.screen.screen = pantalla

journal.window.settings.consent.trash.copy.settinglabel.also.remove.erased.things.from.your = también quitar lo borrado de tus copias de seguridad

journal.window.settings.consent.trash.copy.settingmore.how.this.works = cómo funciona

journal.window.settings.consent.trash.copy.settingmorelines.each.backup.that.holds.it.is = se reescribe sin ese elemento cada copia de seguridad que lo contiene. si el almacenamiento lo permite, se libera el espacio que ocupaba. conservas todas las copias y puedes restaurar tu diario desde cualquiera.

journal.window.settings.consent.trash.copy.settingmorelines.erase.always.happens.on.time.in = tu diario siempre borra a tiempo. si la copia de seguridad está en pausa o el almacenamiento no está disponible, se borra en las copias cuando sea posible.

journal.window.settings.consent.trash.copy.settingmorelines.if.something.you.kept.is.identical = si algo que conservaste es idéntico a lo que borraste, como una copia del mismo archivo, esa parte se queda, como parte de lo que conservaste.

journal.window.settings.consent.trash.copy.settingmorelines.it.doesn.t.reach.a.place = no incluye destinos anteriores de las copias de seguridad, las copias que tu diario hizo mientras estaba en otra carpeta, el contenido multimedia archivado antes de anotar la ubicación de cada archivo, las copias que hicieron tus otros dispositivos ni lo que tu diario borró antes de poder hacer esto.

journal.window.settings.consent.trash.copy.settingmorelines.lines.your.journal.wrote.about.it = las líneas que tu diario escribió sobre eso dentro de cosas que conservas, como los detalles de una persona, pueden quedarse en copias de seguridad de antes del borrado.

journal.window.settings.consent.trash.copy.settingmorelines.this.covers.the.backups.at.the = incluye las copias de seguridad del destino actual, incluso las anteriores a la restauración de este diario, y los archivos de respaldo multimedia. cada archivo de respaldo multimedia conserva el contenido que todavía tienes.

journal.window.settings.consent.trash.copy.settingnoteoff.erase.now.shows.the.choice.unticked = en "borrar ahora", la opción siempre sale desmarcada. lo que la papelera borra en la fecha prevista queda en tus copias de seguridad.

journal.window.settings.consent.trash.copy.settingnoteon.erase.now.starts.ticked.and.what = "borrar ahora" muestra la opción marcada. lo que la papelera borra en su fecha también se quita de tus copias de seguridad.

journal.window.settings.consent.trash.copy.sortedmany.segments.sorted.into.them.stay.in = los segmentos clasificados en ellas se quedan en tu diario.

journal.window.settings.consent.trash.copy.sortedone.segments.sorted.into.it.stay.in = los segmentos clasificados en ella se quedan en tu diario.

journal.window.settings.consent.trash.copy.speakerskept.people.and.segments.that.were.in = las personas y los segmentos en la papelera al quitar los datos de voz conservaron esos datos.

journal.window.settings.consent.trash.copy.speakersreplaces.recovering.puts.back.what.was.cleared = la recuperación vuelve a poner lo que se quitó, reemplazando lo que se ha rehecho desde entonces para los mismos segmentos y personas, incluidos los hablantes que nombraste.

journal.window.settings.consent.trash.copy.staysmany.summaries.made.from.them.elsewhere.in = los resúmenes hechos a partir de ellos en otra parte de tu diario no se borran y pueden seguir mencionándolos.

journal.window.settings.consent.trash.copy.staysone.summaries.made.from.it.elsewhere.in = los resúmenes hechos a partir de esto en otra parte de tu diario no se borran y pueden seguir mencionándolo.

journal.window.settings.consent.trash.copy.stopped.removing.erased.things.from.your.backups = quitar lo borrado de tus copias de seguridad se detuvo a medias. tu diario lo retoma por su cuenta.

journal.window.settings.consent.trash.copy.stretchblocked.part.of.it.comes.from.an = parte de esto viene de una importación que está en la papelera. recupera primero la importación y después esto.

journal.window.settings.consent.trash.copy.stretcherasesone.the.import.it.holds.and.the = la importación que guarda, y el archivo que conservó, se borran con esto.

journal.window.settings.consent.trash.copy.stretcherasesonenone.the.import.it.holds.is.erased = la importación que guarda se borra con esto.

journal.window.settings.consent.trash.copy.stretchfinishing.this.is.still.moving.into.the = esto todavía se está moviendo a la papelera. vuelve a intentarlo cuando termine.

journal.window.settings.consent.trash.copy.stretchfinishing.this.stopped.part.way.into.the = esto se detuvo a medias al ir a la papelera. tu diario sigue intentando terminar de moverlo, y puedes recuperarlo o borrarlo cuando haya terminado.

journal.window.settings.consent.trash.copy.stretchholdsone.it.holds.an.import.too = también guarda una importación.

journal.window.settings.consent.trash.copy.stretchimportintrash.recover.the.import.part.of.it = recupera primero la importación de la que proviene parte de esto. está en la papelera.

journal.window.settings.consent.trash.copy.taken.this.can.t.be.recovered.because = esto no se puede recuperar, porque otra entidad en tu diario está en su lugar.

journal.window.settings.consent.trash.copy.unknown.check.your.bucket.s.versioning.lifecycle = revisa la configuración de versiones, ciclo de vida y bloqueo de tu bucket para asegurarte de que las copias ya no están.

journal.window.settings.consent.trash.copy.versions.your.storage.keeps.earlier.versions.of = tu almacenamiento conserva versiones anteriores de los archivos eliminados, así que las copias se quedan en tu bucket hasta que elimines esas versiones o las propias reglas de tu proveedor las quiten.

journal.window.settings.consent.trash.copy.waitbusy.this.starts.when.the.backup.that = esto empieza cuando termine la copia de seguridad que se está ejecutando ahora.

journal.window.settings.consent.trash.copy.waitingownmanyone.the.segment.from.them.that.waits = el segmento que viene de ellos y que espera en la papelera por su cuenta se borra con ellos.

journal.window.settings.consent.trash.copy.waitingownoneone.the.segment.from.it.that.waits = el segmento que viene de eso y espera en la papelera por su cuenta se borra con eso.

journal.window.settings.consent.trash.copy.waitoffline.your.journal.can.t.reach.your = tu diario no puede conectar ahora con el destino de las copias de seguridad. sigue intentándolo.

journal.window.settings.consent.trash.copy.waitpaused.backup.is.paused.so.this.happens = la copia de seguridad está en pausa, así que esto ocurre una vez que la reanudes.

journal.window.settings.consent.trash.copy.waitsboth.recover.the.segments.and.imports.it = recupera primero los segmentos y las importaciones a los que se les quitaron datos de voz. están en la papelera.

journal.window.settings.consent.trash.copy.why.why.and.what.you.can.do = por qué y qué puedes hacer

journal.window.settings.consent.trash.copy.whyonly.why = por qué

journal.window.settings.disclosure.label.how.this.works = cómo funciona

journal.window.settings.disclosure.label.how.to.find.it = cómo encontrarlo

journal.window.settings.disclosure.label.how.to.get.your.key = cómo obtener tu clave

journal.window.settings.disclosure.label.installation.and.licenses = instalación y licencias

journal.window.settings.facet.action.labels.activity.add.added.an.activity = se agregó una actividad

journal.window.settings.facet.action.labels.activity.create.created.an.activity = se creó una actividad

journal.window.settings.facet.action.labels.activity.remove.removed.an.activity = se quitó una actividad

journal.window.settings.facet.action.labels.activity.update.updated.an.activity = se actualizó una actividad

journal.window.settings.facet.action.labels.entity.add.aka.added.another.name = se agregó otro nombre

journal.window.settings.facet.action.labels.entity.attach.attached.an.entity = se asoció una entidad

journal.window.settings.facet.action.labels.entity.detach.detached.an.entity = se dejó fuera una entidad

journal.window.settings.facet.action.labels.entity.update.updated.an.entity = se actualizó una entidad

journal.window.settings.facet.action.labels.facet.create.created.this.facet = se creó esta faceta

journal.window.settings.facet.action.labels.facet.mute.muted.this.facet = se silenció esta faceta

journal.window.settings.facet.action.labels.facet.rename.renamed.this.facet = se renombró esta faceta

journal.window.settings.facet.action.labels.facet.unmute.unmuted.this.facet = se dejó de silenciar esta faceta

journal.window.settings.facet.action.labels.facet.update.updated.this.facet = se actualizó esta faceta

journal.window.settings.facet.color.bronze = bronce

journal.window.settings.facet.color.burnt.orange = naranja quemado

journal.window.settings.facet.color.dark = oscuro

journal.window.settings.facet.color.forest = bosque

journal.window.settings.facet.color.gold.warning = aviso dorado

journal.window.settings.facet.color.olive.swatch = muestra oliva

journal.window.settings.facet.color.orange.gold = naranja dorado

journal.window.settings.facet.color.orange.green = naranja verde

journal.window.settings.facet.color.warning = aviso

journal.window.settings.facet.mute = silenciar

journal.window.settings.facet.mute.name = silenciar{ $slot1 }{ $title }

journal.window.settings.facet.unmute = dejar de silenciar

journal.window.settings.facet.unmute.name = dejar de silenciar{ $slot1 }{ $title }

journal.window.settings.facets.detail.backups.must.be.true.or.false = el campo "backups" debe ser true o false

journal.window.settings.facets.detail.consent.is.required = el campo "consent" es obligatorio

journal.window.settings.facets.detail.consent.must.be.boolean = el campo "consent" debe ser booleano

journal.window.settings.facets.detail.consent.must.be.true = el campo "consent" debe ser true

journal.window.settings.facets.detail.erase.must.be.true.or.false = el campo "erase" debe ser true o false

journal.window.settings.facets.detail.invalid.or.existing.facet.title = título de faceta no válido o ya existente

journal.window.settings.facets.detail.new.name.is.required = new_name es obligatorio

journal.window.settings.facets.detail.title.is.required = El título es obligatorio

journal.window.settings.facets.detail.title.must.start.with.a.letter = El título debe empezar con una letra.

journal.window.settings.facets.detail.unknown.lucide.icon = ícono { $slot1 } desconocido

journal.window.settings.facets.response.delete.busy = no se pudo mover esa faceta a la papelera en este momento, así que no se eliminó nada.

journal.window.settings.field.label.aliases = alias

journal.window.settings.field.label.audio.with.no.speech = audio sin voz

journal.window.settings.field.label.backend = motor de habla
journal.window.settings.field.label.backend.european.baseline = backend para idiomas europeos

journal.window.settings.field.label.bio = biografía

journal.window.settings.field.label.color = color

journal.window.settings.field.label.custom.color = color personalizado:

journal.window.settings.field.label.description = descripción

journal.window.settings.field.label.device = dispositivo

journal.window.settings.field.label.email.addresses = correos electrónicos

journal.window.settings.field.label.erase.after = borrar después de

journal.window.settings.field.label.frames.read.in.detail = fotogramas leídos en detalle

journal.window.settings.field.label.full.name = nombre completo

journal.window.settings.field.label.home.timezone = zona horaria de casa

journal.window.settings.field.label.hourly.sync = sincronización cada hora

journal.window.settings.field.label.icon = ícono

journal.window.settings.field.label.icon.emoji = ícono (emoji)

journal.window.settings.field.label.instructions = instrucciones

journal.window.settings.field.label.keep.audio.with.no.speech = conservar el audio sin voz

journal.window.settings.field.label.keep.originals = conservar originales

journal.window.settings.field.label.leave.out.other.voices = dejar fuera otras voces

journal.window.settings.field.label.log.retention = borrar registros anteriores automáticamente

journal.window.settings.field.label.lucide.icon = ícono de lucide

journal.window.settings.field.label.model.version = versión del modelo

journal.window.settings.field.label.name = nombre

journal.window.settings.field.label.older.than = con más de

journal.window.settings.field.label.open.to.this.computer = abierto a todas las personas en la computadora de tu diario

journal.window.settings.field.label.operational.logs = registros operativos

journal.window.settings.field.label.original.media = contenido multimedia original

journal.window.settings.field.label.personal.api.key = clave de API personal

journal.window.settings.field.label.preferred.name = nombre preferido

journal.window.settings.field.label.pronouns = pronombres

journal.window.settings.field.label.search.icons = buscar íconos

journal.window.settings.field.label.speech.processing = procesamiento del habla

journal.window.settings.field.label.stream.filter.optional = filtro de flujo (opcional)

journal.window.settings.field.label.suggest.profile.pics.from.your.meetings = fotos de perfil de tus reuniones

journal.window.settings.field.label.timeout.seconds = tiempo límite (segundos)

journal.window.settings.field.or.control.label.days = días

journal.window.settings.field.or.control.label.detection.hints.and.level.guidance = indicaciones para detectar y asignar un nivel

journal.window.settings.field.or.control.label.key.available.from.system.environment = clave disponible desde el entorno del sistema

journal.window.settings.field.or.control.label.key.configured.enter.new.value.to = clave configurada (ingresa un valor nuevo para reemplazarla)

journal.window.settings.field.placeholder.add.a.redaction.rule = algo para dejar fuera…

journal.window.settings.field.placeholder.brief.description.of.this.activity = descripción breve de esta actividad

journal.window.settings.field.placeholder.custom = personalizado

journal.window.settings.field.placeholder.detection.hints.and.level.guidance.for = indicaciones para que el modelo detecte y asigne un nivel

journal.window.settings.field.placeholder.e.g.a.software.engineer.interested = p. ej., alguien que desarrolla software y se interesa por la IA

journal.window.settings.field.placeholder.e.g.america.new.york = p. ej., { $slot1 }

journal.window.settings.field.placeholder.e.g.nickname1.nickname2 = p. ej., apodo1, apodo2

journal.window.settings.field.placeholder.e.g.research = p. ej., investigación

journal.window.settings.field.placeholder.e.g.work.company.com.personal = p. ej., { $slot1 }, { $slot2 }

journal.window.settings.field.placeholder.enter.access.token = ingresar el token de acceso

journal.window.settings.field.placeholder.paste.emoji = pegar emoji

journal.window.settings.field.placeholder.search.by.name.or.tag = buscar por nombre o etiqueta

journal.window.settings.field.placeholder.your.full.name = tu nombre completo

journal.window.settings.field.placeholder.your.preferred.name = tu nombre preferido

journal.window.settings.granola.checking.now = revisando ahora…

journal.window.settings.granola.last.added = última incorporación

journal.window.settings.granola.last.checked = última revisión

journal.window.settings.granola.meetings = reuniones

journal.window.settings.granola.meetings.in.journal = { $count }{ $slot1 }en tu diario

journal.window.settings.granola.meetings.none = todavía no hay

journal.window.settings.granola.paste.access = { $slot1 } rechazó esa clave. el acceso a la API necesita { $slot2 } o Enterprise, y en Enterprise puede que un administrador tenga que permitirlo.

journal.window.settings.granola.paste.key = { $slot1 } no aceptó esa clave. cópiala de nuevo desde { $slot2 }, o crea una nueva.

journal.window.settings.granola.response.access = { $slot1 } rechazó esta clave. el acceso a la API necesita { $slot2 } o Enterprise, y en Enterprise un administrador puede desactivarlo.

journal.window.settings.granola.response.busy = tu diario ya está revisando { $slot1 }. vuelve a intentarlo cuando termine.

journal.window.settings.granola.response.invalidkey = esa no es una clave de API personal de { $slot1 } completa. empieza con { $slot2 }.

journal.window.settings.granola.response.key = { $slot1 } ya no acepta esta clave. puede haber sido revocada o haber llegado a su fecha de vencimiento. agrega una clave nueva para continuar.

journal.window.settings.granola.response.limited = { $slot1 } le pidió a tu diario que vaya más despacio. volverá a intentarlo en su próxima revisión.

journal.window.settings.granola.response.response = { $slot1 } envió algo que tu diario no pudo leer. volverá a intentarlo en su próxima revisión.

journal.window.settings.granola.response.stopped = la revisión se detuvo antes de terminar. tu diario la retomará en su próxima revisión.

journal.window.settings.granola.response.storage = tu diario no pudo guardar lo que llegó de { $slot1 }. revisa que la computadora de tu diario tenga espacio libre.

journal.window.settings.granola.response.transcript = { $slot1 } no incluyó la transcripción de una reunión. tu diario volverá a intentarlo en su próxima revisión.

journal.window.settings.granola.response.unavailable = no se pudo conectar con { $slot1 }. tu diario volverá a intentarlo en su próxima revisión.

journal.window.settings.granola.state.words.attention.needs.attention = necesita atención

journal.window.settings.granola.state.words.off.off = desactivado

journal.window.settings.granola.state.words.on.on = activado

journal.window.settings.granola.state.words.ready.ready.to.set.up = listo para configurar

journal.window.settings.granola.state.words.setting.up.setting.up = configurando

journal.window.settings.group.label.ai = AI

journal.window.settings.group.label.data = datos

journal.window.settings.group.label.devices = dispositivos

journal.window.settings.group.label.help = ayuda

journal.window.settings.group.label.identity = identidad

journal.window.settings.group.label.overview = resumen

journal.window.settings.group.label.this.computer = computadora del diario

journal.window.settings.http.activity.not.found.activity.not.found.in.facet = Actividad no encontrada en la faceta

journal.window.settings.http.activity.not.found.that.activity.isn.t.in.the = esa actividad no está en la faceta.

journal.window.settings.http.activity.protected.cannot.remove.always.on.activity = No se puede quitar la actividad siempre activa

journal.window.settings.http.activity.protected.that.activity.couldn.t.be.removed = no se pudo quitar esa actividad.

journal.window.settings.http.activity.settings.unavailable.the.saved.settings.were.left.unchanged = la configuración guardada quedó sin cambios

journal.window.settings.http.activity.settings.unavailable.those.activity.settings.couldn.t.be = no se pudo leer esa configuración de actividades.

journal.window.settings.http.config.busy.settings.configuration.is.busy = la configuración está ocupada

journal.window.settings.http.config.busy.those.settings.couldn.t.be.saved = no se pudo guardar esa configuración ahora mismo porque estaba en uso. vuelve a intentarlo en un momento.

journal.window.settings.http.detail.something.went.wrong.try.again.and = algo salió mal. vuelve a intentarlo y, si sigue pasando, revisa el estado.

journal.window.settings.http.facet.not.found.facet.not.found = Faceta no encontrada

journal.window.settings.http.facet.not.found.that.facet.isn.t.in.your = esa faceta no está en tu diario.

journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved = no se pudo guardar esa configuración porque un valor no era válido.

journal.window.settings.http.invalid.request.value.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.settings.http.last.enabled.facet.unmute.or.add.another.facet.first = deja de silenciar o agrega otra faceta primero y luego vuelve a intentarlo

journal.window.settings.http.last.enabled.facet.your.journal.needs.at.least.one = tu diario necesita al menos una faceta que no esté silenciada.

journal.window.settings.http.missing.request.body.no.data.provided = No se proporcionaron datos

journal.window.settings.http.missing.request.body.that.request.had.no.data.in = esa solicitud no tenía datos.

journal.window.settings.http.missing.required.field.a.required.field.is.missing = falta un campo obligatorio.

journal.window.settings.http.owner.voice.consent.required.only.the.journal.s.owner.can = solo el propietario del diario puede activar esto.

journal.window.settings.http.owner.voice.consent.required.turn.on.leave.out.other.voices = activa "dejar fuera otras voces" en configuración, transcripción; pide confirmación.

journal.window.settings.http.retired.facet.names.unreadable.run.solstone.journal.facet.doctor.fix = ejecuta `{ $slot1 }` en la computadora donde está tu diario y luego vuelve a intentarlo

journal.window.settings.http.retired.facet.names.unreadable.your.journal.s.record.of.past = no se pudo leer el registro de nombres anteriores de facetas de tu diario, así que no se agregó ninguna faceta.

journal.window.settings.http.settings.operation.failed.with.detail.those.settings.couldn.t.be.saved = no se pudo guardar esa configuración.

journal.window.settings.importance.labels.high.high.priority = alta

journal.window.settings.importance.labels.ignore.ignored = ignorar

journal.window.settings.importance.labels.low.low.priority = baja

journal.window.settings.importance.labels.normal.normal = normal

journal.window.settings.link.label.confidential.setup = configurar el procesamiento confidencial

journal.window.settings.link.label.facets = facetas

journal.window.settings.link.label.set.up.your.voice.first = configurar tu voz primero

journal.window.settings.link.label.settings = configuración

journal.window.settings.logs.no.deletions = sin eliminaciones

journal.window.settings.logs.preview = vista previa

journal.window.settings.option.label.about = acerca de

journal.window.settings.option.label.all.streams = todos los flujos

journal.window.settings.option.label.auto.detect.best.available.runtime = auto: detectar el mejor entorno de ejecución disponible

journal.window.settings.option.label.auto.use.gpu.if.available.else = auto: usar { $slot1 } si está disponible. si no, usar { $slot2 }

journal.window.settings.option.label.confidential.processing = procesamiento confidencial

journal.window.settings.option.label.cpu.force.processor.runtime = { $slot1 } - solo procesador

journal.window.settings.option.label.cuda.force.nvidia.runtime = { $slot1 }: forzar el entorno de ejecución de { $slot2 }

journal.window.settings.option.label.facets = facetas

journal.window.settings.option.label.guide = guía

journal.window.settings.option.label.high = Alto

journal.window.settings.option.label.journal.default = predeterminado del diario

journal.window.settings.option.label.keep.everything = conservar todo

journal.window.settings.option.label.list.originals.for.removal.after.n = tras N días, poner los originales en la lista para quitarlos

journal.window.settings.option.label.list.originals.for.removal.after.processing = tras el procesamiento, poner los originales en la lista para quitarlos

journal.window.settings.option.label.local.access = acceso local

journal.window.settings.option.label.local.model = modelo local

journal.window.settings.option.label.low = Bajo

journal.window.settings.option.label.normal = Normal

journal.window.settings.option.label.profile = perfil

journal.window.settings.option.label.select.pronouns = elegir pronombres…

journal.window.settings.option.label.storage = almacenamiento

journal.window.settings.option.label.support = soporte

journal.window.settings.option.label.sync = sincronización

journal.window.settings.option.label.transcription = transcripción

journal.window.settings.option.label.trash = papelera

journal.window.settings.option.label.use.global.default = usar el predeterminado global

journal.window.settings.option.label.v3.parakeet.tdt.b = v3 - { $slot1 } 0.6B

journal.window.settings.option.label.vision = visión

journal.window.settings.redaction.many = { $count }{ $slot1 }reglas

journal.window.settings.redaction.one = { $count }{ $slot1 }regla

journal.window.settings.removal.backup.operated.storage.sol.pbc.operates = almacenamiento que opera { $slot1 }

journal.window.settings.removal.backup.own.your.own.storage = tu propio almacenamiento

journal.window.settings.removal.copy.empty.nothing.has.been.removed.since.your = no se ha quitado nada desde que tu diario empezó a conservar este historial. lo que se quitó antes no está en la lista.

journal.window.settings.removal.copy.error.couldn.t.load.your.removal.history = no se pudo cargar tu historial de lo quitado. recarga la página para volver a intentarlo.

journal.window.settings.removal.copy.footall.anything.removed.before.your.journal.started = lo que se quitó antes de que tu diario empezara a conservar este historial no está en la lista.

journal.window.settings.removal.copy.namenotkept.its.name.isn.t.kept = su nombre no se conserva

journal.window.settings.removal.detail.the.selection.couldn.t.be.read = no se pudo leer la selección

journal.window.settings.removal.kind.backup.backup.copies = copias de seguridad

journal.window.settings.removal.kind.detected.entities.detected.entity = entidad detectada

journal.window.settings.removal.kind.entity.entity = entidad

journal.window.settings.removal.kind.facet.facet = faceta

journal.window.settings.removal.kind.facet.file.files.from.a.facet.merge = archivos de una fusión de facetas

journal.window.settings.removal.kind.fallback.label.something.else = otra cosa

journal.window.settings.removal.kind.import.import = importación

journal.window.settings.removal.kind.memory.memory.an.agent.saved = recuerdo que guardó un agente

journal.window.settings.removal.kind.original.original.media = contenido multimedia original

journal.window.settings.removal.kind.originals.original.media = contenido multimedia original

journal.window.settings.removal.kind.originals.document.original.document = documento original

journal.window.settings.removal.kind.segment.segment = segmento

journal.window.settings.removal.kind.speakers.what.your.journal.keeps.about.voices = lo que tu diario guarda sobre las voces

journal.window.settings.removal.kind.workout.workout = entrenamiento

journal.window.settings.removal.response.action.failure = tu diario no pudo terminar. vuelve a cargar la papelera para revisar.

journal.window.settings.removal.response.busy = eso ya se está recuperando o borrando

journal.window.settings.removal.response.finishing = ya está en la papelera y el traslado terminará ahí

journal.window.settings.removal.response.gone = eso ya no está en la papelera

journal.window.settings.removal.response.missing = no hay tal{ $slot1 }{ $kind }{ $slot2 }en tu diario

journal.window.settings.removal.response.unavailable = no se pudo cambiar tu papelera

journal.window.settings.removal.response.unreadable = no se pudo leer tu papelera.

journal.window.settings.removal.source.audio.archive.audio.archive = colección de audio

journal.window.settings.removal.source.audio.audio = audio

journal.window.settings.removal.source.document.document = documento

journal.window.settings.removal.source.ics.calendar = calendario

journal.window.settings.removal.source.image.image = imagen

journal.window.settings.removal.source.journal.archive.journal = diario

journal.window.settings.removal.source.quick.quick.import = importación rápida

journal.window.settings.removal.source.recording.meeting.audio = audio de reunión

journal.window.settings.removal.source.text.text = texto

journal.window.settings.retention.detail.days.must.be.a.positive.integer = el campo "days" debe ser un entero positivo

journal.window.settings.retention.detail.enabled.must.be.a.boolean = el campo "enabled" debe ser booleano

journal.window.settings.retention.detail.invalid.days = Días no válidos para{ $slot1 }{ $name }

journal.window.settings.retention.detail.invalid.mode = Modo no válido:{ $slot1 }{ $mode }

journal.window.settings.retention.detail.invalid.stream.mode = Modo no válido para{ $slot1 }{ $name }:{ $slot2 }{ $mode }

journal.window.settings.retention.detail.journal.logs.must.be.an.object = journal_logs debe ser un objeto

journal.window.settings.retention.detail.mark.failure = no se pudo generar la lista:{ $slot1 }{ $detail }

journal.window.settings.retention.detail.per.stream.must.be.an.object = per_stream debe ser un objeto

journal.window.settings.retention.detail.request.body.must.be.an.object = el cuerpo de la solicitud debe ser un objeto

journal.window.settings.retention.executor.could.not.run = no se pudo ejecutar la herramienta de retención:{ $slot1 }{ $detail }.

journal.window.settings.retention.executor.excess.output = la herramienta de retención generó demasiados datos de salida.

journal.window.settings.retention.executor.join.failed = no se pudo ejecutar la herramienta de retención: falló la espera de la tarea.

journal.window.settings.retention.executor.no.stderr = { $slot1 }sin { $slot2 }{ $slot3 }

journal.window.settings.retention.executor.override = { $variable }{ $slot1 }apunta a{ $slot2 }{ $path }, que no es un archivo ejecutable

journal.window.settings.retention.executor.path.missing = { $binary }{ $slot1 }no está en { $slot2 }. Toda eliminación de contenido multimedia de la persona propietaria del diario pasa por ese programa, así que sin él no se elimina nada. Instala los binarios principales o asigna a{ $slot3 }{ $variable }{ $slot4 }una ruta absoluta.

journal.window.settings.retention.executor.receipt.not.object = el recibo de la herramienta de retención no era un objeto.

journal.window.settings.retention.executor.receipt.rejected = la herramienta de retención terminó con un error (código de salida{ $slot1 }{ $code }):{ $slot2 }{ $receipt }

journal.window.settings.retention.executor.receipt.unreadable = la herramienta de retención no dio un recibo legible (código de salida{ $slot1 }{ $code }):{ $slot2 }{ $detail }.

journal.window.settings.retention.executor.refused.without.entry = la herramienta de retención se negó sin nombrar una entrada.

journal.window.settings.retention.executor.stderr.failed = no se pudo ejecutar la herramienta de retención: no se pudo leer { $slot1 }.

journal.window.settings.retention.executor.stderr.unavailable = no se pudo ejecutar la herramienta de retención: { $slot1 } no está disponible.

journal.window.settings.retention.executor.stdout.failed = no se pudo ejecutar la herramienta de retención: no se pudo leer { $slot1 }.

journal.window.settings.retention.executor.stdout.unavailable = no se pudo ejecutar la herramienta de retención: { $slot1 } no está disponible.

journal.window.settings.retention.executor.timeout = la herramienta de retención no terminó en 60 s.

journal.window.settings.retention.unknown.error = error desconocido

journal.window.settings.save.failed = No se pudo guardar

journal.window.settings.save.not.saved = no se guardó

journal.window.settings.section.heading.about = acerca de

journal.window.settings.section.heading.activities = actividades

journal.window.settings.section.heading.activity.log = registro de actividad

journal.window.settings.section.heading.add.a.facet = agregar una faceta

journal.window.settings.section.heading.add.custom.activity = agregar actividad personalizada

journal.window.settings.section.heading.appearance = apariencia

journal.window.settings.section.heading.build.the.list = listar originales para revisar

journal.window.settings.section.heading.choose.lucide.icon = elegir ícono de lucide

journal.window.settings.section.heading.choose.theme.color = elegir el color del tema

journal.window.settings.section.heading.clean.up.logs = borrar registros antiguos

journal.window.settings.section.heading.devices = dispositivos

journal.window.settings.section.heading.erase.all.face.data = ¿borrar todos los datos faciales?

journal.window.settings.section.heading.facets = facetas

journal.window.settings.section.heading.guide = guía

journal.window.settings.section.heading.local.access = acceso local

journal.window.settings.section.heading.profile = perfil

journal.window.settings.section.heading.removal.history = historial de lo quitado

journal.window.settings.section.heading.sync = sincronización

journal.window.settings.section.heading.transcription = transcripción

journal.window.settings.section.heading.trash = papelera

journal.window.settings.section.heading.turn.on.leave.out.other.voices = ¿activar "dejar fuera otras voces"?

journal.window.settings.section.heading.vision = visión

journal.window.settings.section.heading.your.original.media.audio.video.screen = contenido multimedia original (audio, video y fotogramas de pantalla)

journal.window.settings.settings.action.failure.failed.to.add.facet = no se pudo agregar la faceta

journal.window.settings.settings.action.failure.failed.to.load.facets = no se pudieron cargar las facetas

journal.window.settings.settings.action.failure.speech.processing.was.not.confirmed = no se confirmó el procesamiento del habla

journal.window.settings.settings.content.cleanup.complete = limpieza terminada

journal.window.settings.settings.content.no.description = sin descripción

journal.window.settings.settings.content.no.description.set = sin descripción definida

journal.window.settings.settings.content.no.instructions = sin instrucciones

journal.window.settings.settings.content.save.failed = No se pudo guardar

journal.window.settings.settings.content.unknown.error = error desconocido

journal.window.settings.settings.copy.heading.couldn.t.load.settings = no se pudo cargar la configuración

journal.window.settings.settings.copy.heading.couldn.t.load.storage.settings = no se pudo cargar la configuración de almacenamiento

journal.window.settings.settings.copy.heading.couldn.t.load.sync.settings = No se pudo cargar la configuración de sincronización

journal.window.settings.settings.copy.heading.couldn.t.load.transcription.settings = no se pudo cargar la configuración de transcripción

journal.window.settings.settings.copy.heading.couldn.t.load.vision.settings = no se pudo cargar la configuración de visión

journal.window.settings.settings.copy.message.click.to.update.facet.bar = haz clic para actualizar la barra de facetas

journal.window.settings.settings.copy.statustext.currently.keep.everything = actualmente: conservar todo.

journal.window.settings.settings.copy.statustext.currently.keep.everything.except.audio.with = actualmente: conservar todo excepto el audio sin voz.

journal.window.settings.settings.copy.statustext.currently.list.originals.for.removal.after = actualmente: añadir los originales a la lista para quitarlos tras procesarlos.

journal.window.settings.settings.copy.statustext.currently.list.originals.for.removal.after.variant2 = actualmente: añadir los originales a la lista para quitarlos tras procesarlos, salvo el audio sin voz.

journal.window.settings.settings.copy.text.face.data.couldn.t.be.erased = no se pudieron borrar los datos faciales.

journal.window.settings.settings.copy.text.loading.settings = cargando la configuración…

journal.window.settings.settings.copy.text.profile.pic.suggestions.are.on.so = las sugerencias de foto de perfil están activadas, así que no se borró nada. desactívalas primero.

journal.window.settings.settings.copy.text.your.journal.is.using.face.data = tu diario está usando datos faciales en este momento, así que no se borró nada. vuelve a intentarlo en un minuto.

journal.window.settings.settings.copy.title.reload.to.apply = recarga para aplicar

journal.window.settings.settings.description.face.data.erased = datos faciales borrados.

journal.window.settings.settings.description.just.now = justo ahora

journal.window.settings.settings.description.there.was.no.face.data.to = no había datos faciales para borrar.

journal.window.settings.settings.feedback.add.a.facet = agregar una faceta

journal.window.settings.settings.feedback.add.a.facet.variant2 = + agregar una faceta

journal.window.settings.settings.feedback.add.failed = no se pudo agregar

journal.window.settings.settings.feedback.bringing.in.your.meetings.from.granola = importando tus reuniones de { $slot1 }…

journal.window.settings.settings.feedback.check.now = revisar ahora

journal.window.settings.settings.feedback.checking = revisando…

journal.window.settings.settings.feedback.checking.the.key = revisando la clave…

journal.window.settings.settings.feedback.cleanup.failed = no se pudo limpiar

journal.window.settings.settings.feedback.connect = conectar

journal.window.settings.settings.feedback.couldn.t.confirm.the.change.the = no se pudo confirmar el cambio. se muestra la opción guardada.

journal.window.settings.settings.feedback.couldn.t.load.the.stored.choice = no se pudo cargar la opción guardada. para volver a intentarlo, recarga la configuración.

journal.window.settings.settings.feedback.couldn.t.refresh.storage.settings.showing = no se actualizó la configuración de almacenamiento. ves el último estado conocido.

journal.window.settings.settings.feedback.couldn.t.save.the.key.try = no se pudo guardar la clave. vuelve a intentarlo.

journal.window.settings.settings.feedback.creation.failed = no se pudo crear

journal.window.settings.settings.feedback.enter.a.positive.number.of.days = ingresa un número positivo de días.

journal.window.settings.settings.feedback.error.loading.configuration = Error al cargar la configuración

journal.window.settings.settings.feedback.icon.search.failed = no se pudo buscar íconos

journal.window.settings.settings.feedback.invalid.input = valor no válido

journal.window.settings.settings.feedback.load.failed = No se pudo cargar

journal.window.settings.settings.feedback.loading.icons = cargando íconos…

journal.window.settings.settings.feedback.maximum.of.rules.allowed = se permite un máximo de 50 reglas

journal.window.settings.settings.feedback.name.is.required = el nombre es obligatorio

journal.window.settings.settings.feedback.new.personal.api.key = nueva clave de API personal

journal.window.settings.settings.feedback.no.icons.available = no hay íconos disponibles

journal.window.settings.settings.feedback.no.icons.match = no se encontraron íconos

journal.window.settings.settings.feedback.not.one.emoji = eso no es un solo emoji, así que no se guardó

journal.window.settings.settings.feedback.nothing.in.your.journal.was.changed = no se cambió nada en tu diario.

journal.window.settings.settings.feedback.paste.your.personal.api.key.from = pega primero tu clave de API personal de { $slot1 }.

journal.window.settings.settings.feedback.personal.api.key = clave de API personal

journal.window.settings.settings.feedback.remove.failed = no se pudo quitar

journal.window.settings.settings.feedback.rule.must.be.characters.or.less = la regla debe tener 200 caracteres o menos

journal.window.settings.settings.feedback.save.failed = no se pudo guardar

journal.window.settings.settings.feedback.update.failed = no se pudo actualizar

journal.window.settings.settings.feedback.use.this.key = usar esta clave

journal.window.settings.settings.feedback.validation.error = error de validación

journal.window.settings.settings.feedback.your.journal.will.bring.in.your = tu diario importará tus reuniones de { $slot1 } en el plazo de una hora.

journal.window.settings.state.local.endpoint.disclosure = la inferencia se ejecuta en el endpoint que configuraste. tu diario envía ahí tus solicitudes, incluido el contenido de pantalla para visión.

journal.window.settings.state.stt.detected.memory.template = { $slot1 } { $slot2 } de memoria libre detectada en la computadora de tu diario.

journal.window.settings.state.stt.detected.memory.unknown = no se pudo detectar la memoria libre en la computadora de tu diario.

journal.window.settings.state.stt.explicit.local.low.template = la memoria libre está por debajo de { $slot1 } { $slot2 }. la transcripción local puede seguir ejecutándose, pero la computadora de tu diario podría volverse lenta o inestable mientras lo hace.

journal.window.settings.state.stt.local.requirements.template = la transcripción local requiere unos { $slot1 } { $slot2 } de memoria libre para el modelo que transcribe, etiqueta hablantes y detecta voces simultáneas.

journal.window.settings.state.stt.local.unsupported = la transcripción local no está disponible en esta plataforma.

journal.window.settings.state.stt.no.local.stt.recovery = libera memoria en la computadora de tu diario o usa una plataforma compatible para transcribir localmente. con el procesamiento confidencial activado, la transcripción se ejecuta en el servicio en su lugar.

journal.window.settings.storage.day = día

journal.window.settings.storage.days = días

journal.window.settings.storage.history.read = no se pudo leer el historial de elementos quitados.

journal.window.settings.storage.mark.days = días de crónica no legibles:{ $slot1 }{ $days }.

journal.window.settings.storage.mark.failure = error:{ $slot1 }{ $detail }

journal.window.settings.storage.mark.new = Elementos nuevos:{ $slot1 }{ $count }.

journal.window.settings.storage.mark.total = en la lista para quitar:{ $slot1 }{ $count }.

journal.window.settings.storage.storage.config = no se pudo leer la configuración de almacenamiento.

journal.window.settings.storage.storage.measure = no se pudo medir el uso de almacenamiento. tu configuración de retención sigue disponible.

journal.window.settings.storage.warning.disk = el disco está{ $slot1 }{ $current }% lleno (umbral:{ $slot2 }{ $threshold }%). puedes ajustar tu configuración de retención o elegir "listar originales para revisar" para ver qué contenido multimedia original está listo para quitarse.

journal.window.settings.storage.warning.media = el contenido multimedia sin procesar ocupa{ $slot1 }{ $current }{ $slot2 }{ $slot3 } (umbral:{ $slot4 }{ $threshold }{ $slot5 }{ $slot6 }). puedes ajustar tu configuración de retención o elegir "listar originales para revisar" para ver qué contenido multimedia original está listo para quitarse.

journal.window.settings.stream.override.description = usa un modo de retención distinto para cada flujo que elijas.

journal.window.settings.stream.override.label = excepciones por flujo

journal.window.settings.stream.override.many = { $count }{ $slot1 }excepciones

journal.window.settings.stream.override.one = { $count }{ $slot1 }excepción

journal.window.settings.sync.detail.plaud.enabled.must.be.a.boolean = plaud.enabled debe ser un booleano

journal.window.settings.sync.detail.plaud.must.be.an.object = plaud debe ser un objeto

journal.window.settings.tooltip.double.click.to.edit = selecciona para editar

journal.window.settings.tooltip.double.click.to.edit.instructions = selecciona para editar las instrucciones

journal.window.settings.tooltip.remove = quitar

journal.window.settings.tooltip.show.token = mostrar el token

journal.window.settings.transcribe.backend.description.on.device.speech.recognition.via.parakeet.tdt = reconocimiento de voz en el dispositivo mediante { $slot1 }: un auxiliar { $slot2 } en mac y el auxiliar { $slot3 } incluido en linux y windows.

journal.window.settings.transcribe.backend.description.on.device.speech.recognition.via.the.parakeet = reconocimiento de voz en el dispositivo mediante el auxiliar { $slot1 } (mudler/{ $slot2 }), incluido en linux y windows. `{ $slot3 }` descarga el modelo de habla en linux; en windows el modelo viene con el diario.

journal.window.settings.transcribe.backend.description.parakeet.tdt.runs.on.this.device.with = { $slot1 } se ejecuta en este dispositivo con el modelo de habla incluido en la app.

journal.window.settings.transcribe.backend.label.parakeet.cpp.local.processing = { $slot1 } - procesamiento local

journal.window.settings.transcribe.backend.label.parakeet.cpp.local.processing.linux.and.windows = { $slot1 } - procesamiento local (linux y windows)

journal.window.settings.transcribe.backend.label.parakeet.local.processing = { $slot1 } - procesamiento local

journal.window.settings.transcribe.memory.detected = { $available }{ $slot1 }{ $slot2 } de memoria libre detectada en la computadora de tu diario.

journal.window.settings.transcribe.memory.requirement = memoria libre para transcribir localmente: aprox.{ $slot1 }{ $floor }{ $slot2 }{ $slot3 }.

journal.window.settings.transcribe.memory.unknown = no se pudo detectar la memoria libre en la computadora de tu diario.

journal.window.settings.transcribe.runtime.linux.parakeet.cpp = { $slot1 } { $slot2 }

journal.window.settings.transcribe.runtime.macos.coreml.helper = auxiliar { $slot2 } de { $slot1 }

journal.window.settings.transcribe.runtime.on.device.parakeet.tdt = { $slot1 } en el dispositivo

journal.window.settings.transcribe.runtime.unsupported = no compatible

journal.window.settings.transcribe.runtime.windows.parakeet.cpp = { $slot1 } { $slot2 }

journal.window.settings.trash.copy.empty.the.trash.is.empty = la papelera está vacía.

journal.window.settings.trash.copy.loading.loading = cargando…

journal.window.settings.trash.copy.selectall.select.all = seleccionar todo

journal.window.settings.trash.kind.label.entity.entity = entidad

journal.window.settings.trash.kind.label.facet.facet = faceta

journal.window.settings.trash.kind.label.facet.file.files.a.facet.merge.left.out = archivos que una fusión de facetas dejó fuera

journal.window.settings.trash.kind.label.facet.file.unfinished.files.from.a.facet.merge.that = archivos de una fusión de facetas que no terminó

journal.window.settings.trash.kind.label.import.import = importación

journal.window.settings.trash.kind.label.memory.memory.an.agent.saved = recuerdo que guardó un agente

journal.window.settings.trash.kind.label.originals.audio.original.audio = audio original

journal.window.settings.trash.kind.label.originals.document.original.document = documento original

journal.window.settings.trash.kind.label.originals.original.media = contenido multimedia original

journal.window.settings.trash.kind.label.originals.screen.original.screen.media = contenido multimedia original de pantalla

journal.window.settings.trash.kind.label.segment.segment = segmento

journal.window.settings.trash.kind.label.speakers.what.your.journal.keeps.about.voices = lo que tu diario guarda sobre las voces

journal.window.settings.trash.kind.label.stretch.stretch.of.time = tramo de tiempo

journal.window.settings.trash.kind.label.workout.workout = entrenamiento

journal.window.settings.validation.invalid = no válido

journal.window.settings.visible.text.a.line.when.you.remove.something = se agrega una línea cuando quitas algo, y otra si se recupera de la papelera o se borra. indica qué era, cuándo y dónde. este historial nunca guarda el contenido.

journal.window.settings.visible.text.abort.parakeet.model.work.if.it = interrumpir el trabajo del modelo { $slot1 } si supera este límite de tiempo

journal.window.settings.visible.text.about.this.many.for.each.screen = aprox. esta cantidad por pantalla en cada grabación de 5 minutos. más fotogramas dan más detalle y usan más tokens.

journal.window.settings.visible.text.action.log = registro de acciones

journal.window.settings.visible.text.add.activity = agregar actividad

journal.window.settings.visible.text.agents.you.connect.to.your.journal = los agentes que conectas a tu diario pueden recibir la foto de perfil de una persona, y una foto sugerida llega marcada como sugerida. puedes desactivar las fotos de perfil para cada agente. un agente conectado que solo puede ver algunas facetas solo recibe una foto cuando salió de una reunión de una de ellas.

journal.window.settings.visible.text.ai = IA

journal.window.settings.visible.text.all.default.activities.attached = todas las actividades predeterminadas asociadas

journal.window.settings.visible.text.anyone.using.this.computer.and.any = cualquier persona que use la computadora de tu diario, y cualquier programa que se ejecute en ella, podrá abrir tu diario, leerlo y cambiarlo, sin un enlace de tu parte.

journal.window.settings.visible.text.api.access.comes.with.granola.business = El acceso a la API viene con { $slot1 } y Enterprise. { $slot2 } no lo incluye.

journal.window.settings.visible.text.apps.that.have.their.own.settings = apps que tienen su propia configuración. abre una para configurarla o cambiar cómo funciona.

journal.window.settings.visible.text.attached.activities = actividades asociadas

journal.window.settings.visible.text.audio.is.waiting.set.up.your = el audio está en espera. configura tu voz otra vez, o desactiva este modo para procesarlo.

journal.window.settings.visible.text.automatically.sync.and.import.material.from = sincronizar automáticamente tus grabaciones de { $slot1 } cada hora.

journal.window.settings.visible.text.background.errors.that.weren.t.shown = errores en segundo plano que no se mostraron como notificaciones

journal.window.settings.visible.text.backup = copia de seguridad

journal.window.settings.visible.text.brief.description.of.yourself.used.in = breve descripción de ti que se usa en resúmenes y notas

journal.window.settings.visible.text.build.the.list.of.original.media = muestra el contenido multimedia original listo para quitar, según tu configuración de retención. no se quita nada hasta que lo apruebes en la vista de originales.

journal.window.settings.visible.text.building.the.list = listando originales para revisar…

journal.window.settings.visible.text.by.class = por clase

journal.window.settings.visible.text.by.day = por día

journal.window.settings.visible.text.categories = categorías

journal.window.settings.visible.text.checking = revisando…

journal.window.settings.visible.text.choose.a.lucide.override.or.keep = elige un ícono de { $slot1 } o sigue usando el emoji

journal.window.settings.visible.text.choose.whether.to.keep.your.original = elige si conservar tu audio, tu video y tus fotogramas de pantalla originales, o listarlos para quitarlos después del procesamiento.

journal.window.settings.visible.text.clean.up.operational.logs.older.than = limpia los registros operativos más antiguos que el número de días indicado. esto no afecta tu contenido multimedia original ni tu diario.

journal.window.settings.visible.text.cleans.up.operational.logs.this.does = borra de forma definitiva los registros operativos antiguos y el historial antiguo, sin pasar por la papelera. tus grabaciones, transcripciones, actividades, resúmenes e historial de elementos quitados no cambian.

journal.window.settings.visible.text.click.to.change.emoji = haz clic para cambiar el emoji

journal.window.settings.visible.text.click.to.choose.a.color = haz clic para elegir un color

journal.window.settings.visible.text.closed.only.your.account.on.this = cerrado: solo tu cuenta en la computadora de tu diario puede abrir tu diario. otras cuentas ven una página que no muestra nada de él. los programas que se ejecutan como servicio, con otra cuenta o dentro de WSL no pueden conectarse con él. los agentes que conectaste y los dispositivos que vinculaste conservan su propio acceso. un administrador en esa computadora todavía puede acceder a la carpeta de tu diario.

journal.window.settings.visible.text.closed.to.open.your.journal.in = cerrado: para abrir tu diario en un navegador, usa un enlace de un solo uso desde la app del diario en una mac o desde solstone journal open. otras cuentas en la computadora de tu diario ven una página que no muestra nada de tu diario.

journal.window.settings.visible.text.color = color

journal.window.settings.visible.text.comma.separated.alternative.names.that.may = nombres alternativos separados por comas que pueden aparecer en las transcripciones

journal.window.settings.visible.text.comma.separated.email.addresses.for.participant = direcciones de correo electrónico separadas por comas para detectar participantes

journal.window.settings.visible.text.confidential.processing.needs = para el procesamiento confidencial, hace falta

journal.window.settings.visible.text.configure.automatic.syncing.of.material.from = configura la sincronización automática de material desde dispositivos externos.

journal.window.settings.visible.text.configure.service.tokens.for.imports.tokens = configura tokens de servicio para importar. se guardan en la configuración de tu diario.

journal.window.settings.visible.text.configure.which.activities.are.observed.for = elige qué actividades pertenecen a esta faceta.

journal.window.settings.visible.text.copied = copiado

journal.window.settings.visible.text.copy = copiar

journal.window.settings.visible.text.couldn.t.confirm.which.choice.is = no se pudo confirmar qué opción se guardó. recarga la página para revisar.

journal.window.settings.visible.text.couldn.t.copy.select.the.text = no se pudo copiar. selecciona el texto y cópialo.

journal.window.settings.visible.text.couldn.t.disconnect.granola.try.again = no se pudo desconectar { $slot1 }. vuelve a intentarlo.

journal.window.settings.visible.text.couldn.t.load.devices.try.again = no se pudieron cargar los dispositivos. vuelve a intentarlo.

journal.window.settings.visible.text.couldn.t.load.granola.reopen.sync = no se pudo cargar { $slot1 }. vuelve a abrir la configuración de sincronización.

journal.window.settings.visible.text.couldn.t.load.your.versions.try = no se pudieron cargar tus versiones. vuelve a intentarlo.

journal.window.settings.visible.text.currently.keep.audio.with.no.speech = actualmente: conservar el audio sin voz.

journal.window.settings.visible.text.currently.keep.everything = actualmente: conservar todo.

journal.window.settings.visible.text.currently.keep.operational.logs.days = actualmente: conservar los registros operativos 30 días

journal.window.settings.visible.text.currently.keep.operational.logs.indefinitely = actualmente: conservar los registros operativos indefinidamente.

journal.window.settings.visible.text.currently.list.audio.with.no.speech = actualmente: listar el audio sin voz para quitarlo después del procesamiento.

journal.window.settings.visible.text.currently.list.audio.with.no.speech.variant2 = actualmente: listar el audio sin voz para quitarlo después del procesamiento.

journal.window.settings.visible.text.customize.how.this.facet.appears.in = personaliza cómo se ve esta faceta en la interfaz.

journal.window.settings.visible.text.data = datos

journal.window.settings.visible.text.days = días

journal.window.settings.visible.text.deleting = eliminando…

journal.window.settings.visible.text.derived.content = contenido derivado

journal.window.settings.visible.text.devices = dispositivos

journal.window.settings.visible.text.devices.already.paired.and.agents.already = los dispositivos ya vinculados y los agentes ya conectados conservan su acceso, así que revisa tus dispositivos y tus agentes por si otra cuenta agregó uno.

journal.window.settings.visible.text.disconnecting.stops.new.meetings.from.coming = si desconectas el servicio, dejan de importarse reuniones nuevas. las que ya están en tu diario se quedan.

journal.window.settings.visible.text.double.click.or.press.enter.to = selecciona o presiona enter para editar

journal.window.settings.visible.text.error = Error

journal.window.settings.visible.text.error.loading.activities = error al cargar las actividades

journal.window.settings.visible.text.error.loading.categories = error al cargar las categorías

journal.window.settings.visible.text.error.loading.logs = error al cargar los registros

journal.window.settings.visible.text.error.variant2 = error

journal.window.settings.visible.text.errors = errores

journal.window.settings.visible.text.facet = faceta

journal.window.settings.visible.text.facets.keep.parts.of.your.life = las facetas mantienen separadas partes de tu vida dentro de un solo diario.

journal.window.settings.visible.text.facets.keep.parts.of.your.life.variant2 = las facetas mantienen separadas partes de tu vida dentro de un solo diario, el trabajo y la casa, por ejemplo, sin necesitar dos diarios.

journal.window.settings.visible.text.failed.to.load.facets = no se pudieron cargar las facetas.

journal.window.settings.visible.text.from.now.on.after.each.recording = de ahora en adelante, después de procesar cada grabación, tu diario elimina para siempre su audio original. se conservan tus palabras, cuándo las dijiste y quién hablaba. puede que se pierdan algunas de tus palabras, y esas no se pueden traer de vuelta.

journal.window.settings.visible.text.how.long.things.wait.in.the = cuánto tiempo esperan las cosas en la papelera antes de borrarse. lo que ya está en la papelera conserva su fecha.

journal.window.settings.visible.text.how.much.each.kind.of.screen = cuánto importa cada tipo de pantalla cuando el modelo describe tus pantallas. selecciona uno para ver o cambiar su instrucción.

journal.window.settings.visible.text.iana.timezone.identifier = identificador de zona horaria { $slot1 }

journal.window.settings.visible.text.identity = identidad

journal.window.settings.visible.text.installed.parakeet.model.version.for.local = versión instalada del modelo { $slot1 } para la transcripción local

journal.window.settings.visible.text.instructions.the.model.follows.when.describing = estas reglas no quitan el texto leído de tus pantallas, que todavía puede contener contraseñas y otros secretos. tu diario oculta algunos, pero puede pasar otros por alto. cada regla le dice al modelo qué dejar fuera cuando describe una pantalla. selecciona una regla para editarla.

journal.window.settings.visible.text.it.matches.a.face.to.a = tu diario asocia un rostro con una persona solo cuando el rostro está junto a su nombre o es el único que aparece en su recuadro de video. una foto solo se le asigna cuando la eliges.

journal.window.settings.visible.text.it.runs.on.this.computer.on = se ejecuta en la computadora de tu diario, en fotogramas de tus grabaciones de reuniones.

journal.window.settings.visible.text.keeps.your.words.in.your.journal = conserva tus palabras en tu diario y excluye los tramos en que solo hablan otras personas. pueden quedar otras voces y es posible que no se detecten algunas de tus palabras.

journal.window.settings.visible.text.leave.out.other.voices.is.on = "dejar fuera otras voces" está activado, así que tu diario elimina el audio original de cada grabación una vez procesada, de ahora en adelante, y estas configuraciones no cambian eso.

journal.window.settings.visible.text.list.originals.for.removal.after.processing = listar originales para quitarlos después del procesamiento

journal.window.settings.visible.text.lists.original.media.ready.for.removal = lista el contenido multimedia original listo para quitar, según tu configuración de retención.

journal.window.settings.visible.text.loading = cargando…

journal.window.settings.visible.text.loading.settings = cargando la configuración…

journal.window.settings.visible.text.loading.storage.settings = cargando la configuración de almacenamiento…

journal.window.settings.visible.text.loading.your.facets = cargando tus facetas…

journal.window.settings.visible.text.loading.your.versions = cargando tus versiones...

journal.window.settings.visible.text.local.access.is.closed = el acceso local está cerrado.

journal.window.settings.visible.text.local.access.is.open = el acceso local está abierto.

journal.window.settings.visible.text.local.speech.uses.parakeet = el habla local usa { $slot1 }.

journal.window.settings.visible.text.log.retention.is.off.operational.logs = tu diario guarda todos sus registros. para borrar los anteriores, activa antes "borrar registros anteriores automáticamente".

journal.window.settings.visible.text.make.an.encrypted.copy.only.you = haz una copia cifrada que solo tú puedes leer

journal.window.settings.visible.text.manage.original.media.retention.and.view = administra la retención del contenido multimedia original y consulta el uso de disco.

journal.window.settings.visible.text.manage.what.ai.models.your.journal = administrar qué modelos de IA usa tu diario

journal.window.settings.visible.text.manually.clean.up.operational.logs.older = previsualiza y borra los registros operativos con más días de antigüedad de los que elijas.

journal.window.settings.visible.text.measuring.storage.use.you.can.edit = midiendo el uso de almacenamiento… puedes editar la configuración de retención mientras esto corre.

journal.window.settings.visible.text.muted = silenciada

journal.window.settings.visible.text.network = red

journal.window.settings.visible.text.newest.first = más recientes primero

journal.window.settings.visible.text.no.actions.logged = no hay acciones registradas

journal.window.settings.visible.text.no.activities.attached.yet = todavía no hay actividades asociadas

journal.window.settings.visible.text.no.activities.attached.yet.add.activities = todavía no hay actividades asociadas. agrega actividades abajo.

journal.window.settings.visible.text.no.description = sin descripción

journal.window.settings.visible.text.no.description.set = sin descripción definida

journal.window.settings.visible.text.no.description.set.variant2 = Sin descripción definida

journal.window.settings.visible.text.no.extraction.guidance = todavía sin instrucción

journal.window.settings.visible.text.no.facets.yet = todavía no hay facetas.

journal.window.settings.visible.text.no.instructions = sin instrucciones

journal.window.settings.visible.text.no.operational.logs.to.clean.up = no hay registros operativos para limpiar.

journal.window.settings.visible.text.no.paired.devices = no hay dispositivos vinculados.

journal.window.settings.visible.text.no.redaction.rules.configured = no agregaste nada para dejar fuera.

journal.window.settings.visible.text.no.speech.left.out.today = hoy no se excluyó habla

journal.window.settings.visible.text.nothing.new.to.add.to.the = no hay nada nuevo para agregar a la lista.

journal.window.settings.visible.text.nothing.on.this.computer.has.reached = nada en la computadora de tu diario se conectó con tu diario sin un navegador desde que inició.

journal.window.settings.visible.text.notifications = notificaciones

journal.window.settings.visible.text.open = abrir ›

journal.window.settings.visible.text.open.the.granola.app.on.your = abre la app de { $slot1 } en tu computadora.

journal.window.settings.visible.text.optional = (opcional)

journal.window.settings.visible.text.overview = resumen

journal.window.settings.visible.text.parakeet.cpp.and.its.speech.model = { $slot1 } y su modelo de habla vienen con el diario y se ejecutan en el procesador de la{ $slot2 }{ $slot3 }computadora de tu diario, así que no hay nada que instalar. consulta { $slot4 }.

journal.window.settings.visible.text.parakeet.tdt.runs.on.this.device = { $slot1 } corre en este dispositivo. su modelo de habla viene con la app.

journal.window.settings.visible.text.personal.notes.covers.the.notes.you = Personal notes cubre las notas tuyas y las compartidas contigo. en { $slot1 }, puede que un administrador tenga que permitir el acceso a la API primero.

journal.window.settings.visible.text.platform.default = predeterminado de la plataforma:

journal.window.settings.visible.text.preferred.name.or.nickname.to.be = nombre preferido o apodo para dirigirse a ti

journal.window.settings.visible.text.preview = vista previa

journal.window.settings.visible.text.pronouns.for.use.in.templates.subject = pronombres para resúmenes y notas (sujeto/objeto/posesivo/reflexivo)

journal.window.settings.visible.text.raw.media = contenido multimedia sin procesar

journal.window.settings.visible.text.reach.your.journal.from.your.other = conecta con tu diario desde tus otros dispositivos

journal.window.settings.visible.text.recent.actions.and.changes.to.this = acciones recientes y cambios en esta faceta.

journal.window.settings.visible.text.redaction.rules = qué dejar fuera de las descripciones de pantalla

journal.window.settings.visible.text.results = resultados

journal.window.settings.visible.text.retry = reintentar

journal.window.settings.visible.text.runtime.preference.for.parakeet.on.this = preferencia de entorno de ejecución para { $slot1 } en la computadora de tu diario

journal.window.settings.visible.text.runtime.preference.for.the.parakeet.cpp = preferencia de entorno de ejecución para el auxiliar { $slot1 } en esta computadora

journal.window.settings.visible.text.saved = se guardó

journal.window.settings.visible.text.see.in.health = ver en estado ›

journal.window.settings.visible.text.segments = segmentos

journal.window.settings.visible.text.speech.to.text.backend.and.processing = configuración de habla a texto y procesamiento.

journal.window.settings.visible.text.speech.to.text.engine.to.use = qué motor convierte el habla en texto

journal.window.settings.visible.text.storage.use.couldn.t.be.measured = no se pudo medir el uso de almacenamiento. tu configuración de retención sigue disponible.{ $slot1 }

journal.window.settings.visible.text.sync.and.import.plaud.material.every = sincronizar las grabaciones de { $slot1 } cada hora

journal.window.settings.visible.text.system = { $slot1 }(sistema)

journal.window.settings.visible.text.the.face.details.it.uses.to = los detalles del rostro que usa para distinguir a las personas se quedan en tu diario. nunca se envían a los agentes que conectas; solo se envía una foto de perfil.

journal.window.settings.visible.text.the.words.are.saved.but.the = las palabras están guardadas, pero el audio original todavía no se eliminó. tu diario va a volver a intentarlo.

journal.window.settings.visible.text.these.programs.reached.your.journal.without = estos programas se conectaron a tu diario sin navegador desde que se inició. dejarán de funcionar hasta que se actualicen:

journal.window.settings.visible.text.things.you.delete.wait.here.until = las cosas que eliminas esperan aquí hasta la fecha que está junto a ellas y después se borran. al recuperar una, vuelve a tu diario.

journal.window.settings.visible.text.thinking = razonamiento

journal.window.settings.visible.text.this.computer = computadora del diario

journal.window.settings.visible.text.this.erases.every.face.your.journal = esto borra todos los rostros que tu diario halló en tus grabaciones de reuniones, las fotos de perfil que elegiste para las personas, tus respuestas sobre los rostros y las sugerencias de fusión basadas en ellos. incluye las copias en la papelera. no se puede deshacer.

journal.window.settings.visible.text.this.runs.after.audio.arrives.in = si está activado, tu diario elimina el audio original tras procesar cada grabación que filtra, incluso las partes con tu voz. ocurre después de que el audio llega a tu diario. las grabaciones ya procesadas y las copias de seguridad existentes siguen igual. una copia de seguridad previa al procesamiento todavía puede guardar el audio original.

journal.window.settings.visible.text.this.setting.could.not.be.read = no se pudo leer esta configuración. vuelve a intentarlo en un momento.

journal.window.settings.visible.text.to.erase.the.face.data.your = para borrar los datos faciales de forma definitiva, desactiva esto primero y luego elige "borrar datos faciales".

journal.window.settings.visible.text.try.again = reintentar

journal.window.settings.visible.text.turn.this.on.if.you.want = activa esto si quieres una copia local de los originales en tu diario.

journal.window.settings.visible.text.turning.this.off.stops.new.reading = si lo desactivas, no se inicia ninguna lectura nueva.

journal.window.settings.visible.text.unavailable = no disponible

journal.window.settings.visible.text.unsupported = no compatible

journal.window.settings.visible.text.use.emoji = usar emoji

journal.window.settings.visible.text.valid = { $slot1 }✓ válido

journal.window.settings.visible.text.what.happens.to.the.audio = qué pasa con el audio

journal.window.settings.visible.text.what.the.solstone.app.reads.from = qué lee de tu pantalla la app de solstone, con cuánto detalle y qué llega a tu diario.

journal.window.settings.visible.text.when.no.speech.is.found.in = si no se detecta voz, esta opción decide si el audio se conserva o se lista para quitarlo tras procesarlo. tiene prioridad sobre la retención de contenido multimedia original, incluidas las excepciones por flujo. nada se elimina sin tu aprobación.

journal.window.settings.visible.text.whether.other.accounts.and.programs.on = si otras cuentas y otros programas en la computadora de tu diario pueden abrir tu diario sin un enlace de tu parte.

journal.window.settings.visible.text.whether.other.accounts.and.programs.on.variant2 = si otras cuentas y otros programas en la computadora de tu diario pueden abrir tu diario.

journal.window.settings.visible.text.you.can.change.both.later = puedes cambiar las dos cosas después.

journal.window.settings.visible.text.your.browser.your.programs.and.the = tu navegador, tus programas y los agentes que conectaste siguen funcionando. los programas que corren como servicio, como otra cuenta o dentro de WSL no van a conectar con tu diario.

journal.window.settings.visible.text.your.choice.could.not.be.saved = no se pudo guardar tu elección. vuelve a intentarlo, por favor.

journal.window.settings.visible.text.your.full.legal.or.formal.name = tu nombre legal o formal completo

journal.window.settings.visible.text.your.granola.meetings.come.into.your = tu diario añade tus reuniones de { $slot1 } en la fecha y hora en que ocurrieron, con sus transcripciones y notas. las nuevas y las editadas se añaden en el plazo de una hora.

journal.window.settings.visible.text.your.identity.information.used.in.ai = tu información de identidad que se usa en resúmenes, notas y transcripción.

journal.window.settings.visible.text.your.journal.keeps.the.key.and = tu diario guarda la clave y la usa solo para leer tus notas de { $slot1 }.

journal.window.settings.visible.text.your.journal.looks.for.faces.in = tu diario busca rostros en tus grabaciones de reuniones y sugiere una foto de perfil para las personas que salen en ellas. tú eliges la foto, o ninguna.

journal.window.settings.visible.text.your.meetings.stay.in.your.journal = tus reuniones se quedan en tu diario y no se importa nada dos veces.

journal.window.settings.visible.text.your.past.meeting.recordings.are.read = tus grabaciones de reuniones pasadas se leen poco a poco, en segundo plano, mientras todavía están en tu diario.

journal.window.settings.visible.text.your.people.their.names.and.your = las personas del diario, sus nombres y tus grabaciones se conservan. una copia de seguridad previa aún puede tener datos faciales.

journal.window.settings.vision.category.label.browsing = navegación

journal.window.settings.vision.category.label.calendar = calendario

journal.window.settings.vision.category.label.code = código

journal.window.settings.vision.category.label.gaming = juegos

journal.window.settings.vision.category.label.media = contenido multimedia

journal.window.settings.vision.category.label.meeting = reunión

journal.window.settings.vision.category.label.messaging = mensajería

journal.window.settings.vision.category.label.productivity = productividad

journal.window.settings.vision.category.label.reading = lectura

journal.window.settings.vision.category.label.social = social

journal.window.settings.vision.category.label.system = sistema

journal.window.settings.vision.category.label.terminal = terminal

journal.window.settings.vision.category.many = { $count }{ $slot1 }categorías

journal.window.settings.vision.category.one = { $count }{ $slot1 }categoría

journal.window.settings.vision.category.reset = restablecer{ $slot1 }{ $label }{ $slot2 }al valor predeterminado

journal.window.settings.vision.detail.categories.must.be.an.object = categories debe ser un objeto

journal.window.settings.vision.detail.category.config.must.be.an.object = la configuración de la categoría debe ser un objeto

journal.window.settings.vision.detail.each.redact.rule.must.be.characters = cada regla debe tener 200 caracteres o menos

journal.window.settings.vision.detail.extraction = extraction para{ $slot1 }{ $name }{ $slot2 }debe ser una cadena

journal.window.settings.vision.detail.importance = Importancia no válida para{ $slot1 }{ $name }:{ $slot2 }{ $importance }. Valores válidos: { $slot3 }

journal.window.settings.vision.detail.max.extractions.must.be.an.integer = max_extractions debe ser un entero entre 5 y 100

journal.window.settings.vision.detail.redact.may.contain.at.most.rules = puedes tener como máximo 50 reglas

journal.window.settings.vision.detail.redact.must.be.a.list.of = redact debe ser una lista de cadenas

journal.window.settings.vision.detail.unknown.category = Categoría desconocida:{ $slot1 }{ $name }

journal.window.network.pairing.refusal.same.machine.loopback = mismo equipo: vincular exige una solicitud loopback segura

journal.window.network.pairing.refusal.address.unavailable = no hay una dirección local utilizable para vincular

journal.window.network.pairing.refusal.relay.off.machine = servidor de retransmisión: vincula desde otro dispositivo

journal.window.network.pairing.refusal.role.invalid = el rol no es válido

journal.window.network.pairing.refusal.same.machine.boolean = { $field_name } tiene que ser un booleano

journal.window.network.pairing.refusal.randomness.unavailable = aleatoriedad del sistema no disponible

journal.window.network.pairing.refusal.nonce.encoding = la codificación del nonce no es válida

journal.window.network.notice.pair.body = si no lo vinculaste, desvincúlalo en la vista de red.

journal.window.security.notice.restart.title = reiniciar para terminar una actualización de seguridad

journal.window.security.notice.journal.title = hay una actualización de seguridad lista para tu diario

journal.window.security.notice.device.named.title = hay una actualización de seguridad lista para la app de solstone en "{ $device_name }"

journal.window.security.notice.device.unnamed.title = hay una actualización de seguridad lista para la app de solstone en uno de tus dispositivos

journal.window.security.notice.device.body = a la app de solstone allí le falta una corrección de seguridad. actualízala a { $version } o posterior.

journal.window.automatic.update.notice.paused.title = las actualizaciones automáticas se detuvieron

journal.window.automatic.update.notice.paused.body = no se pudo instalar una actualización dos veces seguidas, así que tu diario dejó de intentarlo. la versión que tienes sigue funcionando.

journal.window.settings.plaud.description = tus grabaciones de { $provider } llegan a tu diario como audio con su fecha y hora originales. si activas la sincronización cada hora, las nuevas llegan en el plazo de una hora.

journal.window.settings.plaud.state.connected = conectado

journal.window.settings.plaud.state.signing.in = iniciando sesión

journal.window.settings.plaud.fact.account = cuenta

journal.window.settings.plaud.fact.recordings = grabaciones

journal.window.settings.plaud.recordings.in.journal = { $count } en tu diario

journal.window.settings.plaud.recordings.none = todavía no hay

journal.window.settings.plaud.action.sign.in = iniciar sesión con { $provider }

journal.window.settings.plaud.action.sign.in.again = iniciar sesión de nuevo

journal.window.settings.plaud.action.open.again = abrir el inicio de sesión de { $provider } de nuevo

journal.window.settings.plaud.action.paste.link = pegar la dirección de inicio de sesión en su lugar

journal.window.settings.plaud.action.finish = terminar el inicio de sesión

journal.window.settings.plaud.signin.waiting = termina de iniciar sesión con { $provider } en tu navegador.

journal.window.settings.plaud.signin.paste.help = después de aprobar en { $provider }, copia la dirección completa de la barra del navegador y pégala aquí.

journal.window.settings.plaud.signin.paste.placeholder = pega la dirección de la barra del navegador

journal.window.settings.plaud.signin.paste.empty = pega la dirección de la barra del navegador primero.

journal.window.settings.plaud.signin.failed = no se pudo terminar de iniciar sesión con { $provider }. vuelve a intentarlo.

journal.window.settings.plaud.signin.cancelled = inicio de sesión cancelado.

journal.window.settings.plaud.disconnect.note = al desconectar se detienen las revisiones futuras y se quita tu acceso de este diario. las grabaciones ya importadas permanecen en tu diario.

journal.window.settings.plaud.disconnect.failed = no se pudo desconectar { $provider }. vuelve a intentarlo.

journal.window.settings.plaud.load.failed = no se pudo cargar { $provider }. abre de nuevo la configuración de sincronización para reintentar.

journal.window.settings.plaud.check.started = revisando { $provider } en busca de grabaciones nuevas...

journal.window.settings.plaud.check.failed = no se pudo iniciar la revisión de { $provider }. vuelve a intentarlo.

journal.window.settings.plaud.disconnected.recordings = { $quantity ->
        [one] la grabación de { $provider } se conserva en tu diario.
        [many] las { $count } grabaciones de { $provider } permanecen en tu diario.
       *[other] las { $count } grabaciones de { $provider } permanecen en tu diario.
    }

journal.window.settings.plaud.disconnected.reconnect = vuelve a iniciar sesión para importar nuevas grabaciones. ninguna se importa dos veces.

journal.window.settings.plaud.attention.recordings = { $quantity ->
        [one] la grabación que ya está en tu diario se conserva.
        [many] las { $count } grabaciones que ya están en tu diario permanecen.
       *[other] las { $count } grabaciones que ya están en tu diario permanecen.
    }

journal.window.settings.plaud.response.auth = { $provider } ya no acepta este acceso. vuelve a iniciar sesión para continuar.

journal.window.settings.plaud.response.audio.not.ready = una grabación en { $provider } todavía no estaba lista para descargar. revisa de nuevo más tarde, o tu diario volverá a intentarlo si la sincronización cada hora está activada.

journal.window.settings.plaud.response.unavailable = no se pudo conectar con { $provider }. revisa de nuevo más tarde, o tu diario volverá a intentarlo si la sincronización cada hora está activada.

journal.window.settings.plaud.response.download = no se pudo descargar una grabación de { $provider }. revisa de nuevo más tarde, o tu diario volverá a intentarlo si la sincronización cada hora está activada.

journal.window.settings.plaud.response.storage = tu diario no pudo guardar lo que llegó de { $provider }. revisa que la computadora de tu diario tenga espacio libre.

journal.window.settings.plaud.response.busy = tu diario ya está revisando { $provider }. vuelve a intentarlo cuando termine.

journal.window.settings.plaud.response.not.connected = inicia sesión con { $provider } antes de revisar si hay grabaciones.

journal.window.settings.plaud.response.callback.invalid = esa no era la dirección de inicio de sesión de { $provider }. copia la dirección completa de la barra del navegador y vuelve a intentarlo.

journal.window.settings.plaud.response.attempt.expired = se agotó el tiempo de ese intento de inicio de sesión. inicia sesión de nuevo.

journal.window.settings.plaud.response.signin.unavailable = no se pudo abrir el inicio de sesión de { $provider }. revisa tu conexión a internet y vuelve a intentarlo.

journal.window.settings.plaud.response.signin.denied = { $provider } no aprobó el inicio de sesión. vuelve a intentarlo.

journal.window.host.disk.back.title = el disco de tu diario tiene espacio de nuevo

journal.window.host.disk.low.message = libera un poco de espacio en el disco.

journal.window.host.disk.low.title = el disco de tu diario se está quedando sin espacio

journal.window.mcp.owner.diagnostic.activity.path = no se pudo leer el registro de actividad: { $error }

journal.window.mcp.owner.diagnostic.facet.id = la faceta { $name } no tiene un id estable; ejecuta { $command_solstone_journal_backfill_facet_ids }

journal.window.mcp.owner.diagnostic.facet.read = no se pudo leer la faceta { $name }: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = faceta desconocida { $name }

journal.window.mcp.owner.diagnostic.facets.list = no se pudieron listar las facetas declaradas: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = no se permiten bytes de control { $literal_ascii }

journal.window.mcp.owner.diagnostic.label.boundary = la etiqueta debe empezar y terminar con un carácter alfanumérico

journal.window.mcp.owner.diagnostic.label.disallowed.byte = solo se permiten letras, dígitos y espacios { $literal_ascii }, y los caracteres '.', '_' y '-'

journal.window.mcp.owner.diagnostic.label.empty = la etiqueta no debe estar vacía

journal.window.mcp.owner.diagnostic.label.too.long = la etiqueta debe tener como máximo 64 bytes

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = la solicitud { $literal_oauth } no coincide con la transacción asociada

journal.window.mcp.owner.diagnostic.oauth.client.not.found = no se encontró el cliente { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.code.expired = el código de autorización { $literal_oauth } está vencido

journal.window.mcp.owner.diagnostic.oauth.directory = no se pudo preparar el directorio de { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = la entrada del almacén { $literal_oauth } supera su límite de tamaño

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = la concesión { $literal_oauth } no es válida

journal.window.mcp.owner.diagnostic.oauth.invalid.token = el token { $literal_oauth } no es válido

journal.window.mcp.owner.diagnostic.oauth.lock = no se pudo bloquear el almacén de { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.malformed = el almacén de { $literal_mcp } { $literal_oauth } tiene un formato no válido

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = no hay un código de vinculación activo

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = el código de vinculación está bloqueado

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = el código de vinculación no es válido

journal.window.mcp.owner.diagnostic.oauth.permission = no se pudo almacenar el permiso elegido

journal.window.mcp.owner.diagnostic.oauth.quota = se alcanzó la cuota del almacén { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.randomness = no se pudieron obtener todos los datos aleatorios para { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.read = no se pudo leer el almacén de { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = se reutilizó el token de actualización { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.state.too.large = el almacén { $literal_oauth } supera su límite de tamaño

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = la transacción de autorización { $literal_oauth } está agotada

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = la transacción de autorización { $literal_oauth } está vencida

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = no se encontró la transacción de autorización { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = el almacén de { $literal_mcp } { $literal_oauth } tiene un esquema no compatible

journal.window.mcp.owner.diagnostic.oauth.write = no se pudo escribir en el almacén de { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = no se pudo determinar el estado de pausa del agente

journal.window.mcp.owner.diagnostic.permission.connection.not.found = no se encontró la conexión: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = no se pudo preparar el directorio de permisos: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = formato de clave de conexión no válido: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = no se pudo bloquear el almacén de permisos: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = permisos mal formados en { $path }: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = no se pudieron leer los permisos en { $path }: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = versión de esquema no compatible { $schema } en { $path }

journal.window.mcp.owner.diagnostic.permission.write = no se pudieron escribir los permisos: { $error }

journal.window.mcp.owner.diagnostic.token.directory = no se pudo preparar el directorio de tokens de { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = ya existe un token bearer para la etiqueta { $label }

journal.window.mcp.owner.diagnostic.token.invalid.label = etiqueta de token no válida: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = el token bearer no es válido

journal.window.mcp.owner.diagnostic.token.lock = no se pudo bloquear el almacén de tokens de { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = el almacén de tokens de { $literal_mcp } tiene un formato no válido: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = no existe un token bearer para la etiqueta { $label }

journal.window.mcp.owner.diagnostic.token.randomness = no se pudieron obtener todos los datos aleatorios para el token bearer

journal.window.mcp.owner.diagnostic.token.read = no se pudo leer { $path }: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = el almacén de tokens de { $literal_mcp } tiene un esquema no compatible { $schema }: { $path }

journal.window.mcp.owner.diagnostic.token.write = no se pudo escribir en el almacén de tokens de { $literal_mcp }: { $error }

journal.window.settings.config.detail.processing.not.object = processing debe ser un objeto

journal.window.settings.config.detail.processing.history.confirmed.boolean = processing.history_confirmed debe ser un booleano

journal.window.settings.config.detail.processing.mode.invalid = el modo de procesamiento debe ser realtime o deferred

journal.window.settings.config.detail.processing.gate.not.object = el gate de procesamiento debe ser un objeto

journal.window.settings.config.detail.processing.condition.not.object = { $name } debe ser un objeto

journal.window.settings.config.detail.processing.condition.enabled.boolean = { $name }.enabled debe ser un booleano

journal.window.settings.config.detail.processing.time.window.format = time_window.{ $key } debe ser HH:MM

journal.window.sources.switcher.aria.label = fuentes e importaciones

journal.window.sources.switcher.tab.imports = importaciones

journal.window.sources.switcher.lede = cuándo agregaron algo a tu diario por última vez tus dispositivos y tus sincronizaciones.

journal.window.sources.syncs.heading = sincronizaciones

journal.window.sources.syncs.manage = administrar sincronizaciones en la configuración

journal.window.sources.syncs.empty.hint = { $plaud } y { $granola } aparecen aquí cuando los conectas en la configuración.

journal.window.sources.syncs.provider.plaud = { $provider }

journal.window.sources.syncs.provider.granola = { $provider }

journal.window.sources.syncs.last.added = último aporte: { $when }

journal.window.sources.syncs.last.checked = última revisión: { $when }

journal.window.sources.syncs.state.syncing = sincronizando

journal.window.sources.syncs.state.paused = sincronización cada hora desactivada

journal.window.sources.syncs.unavailable = no se pudo cargar el estado

journal.window.settings.garmin.response.invalidkey = esa no es una clave completa de Personal API de { $slot1 }. empieza con { $slot2 }.

journal.window.settings.garmin.response.invalidexpiry = ingresa una fecha de vencimiento como { $slot1 } o déjala en blanco.

journal.window.settings.garmin.response.invalidrange = ingresa un período válido que termine hoy o antes.

journal.window.settings.garmin.response.key = { $slot1 } ya no acepta esta clave. puede haber vencido, haberse revocado o haberse reemplazado por una más reciente. agrega una nueva para continuar.

journal.window.settings.garmin.response.keyexpiring = tu clave de { $slot1 } está por vencer. crea una nueva en { $slot2 } y agrégala aquí para seguir sincronizando sin interrupción.

journal.window.settings.garmin.response.access = { $slot1 } rechazó esta clave. revisa tu clave en { $slot2 } o agrega una nueva para continuar.

journal.window.settings.garmin.response.limited = { $slot1 } le pidió a tu diario que reduzca el ritmo. volverá a intentarlo en su próxima revisión.

journal.window.settings.garmin.response.unavailable = no se pudo conectar con { $slot1 }. tu diario volverá a intentarlo en su próxima revisión.

journal.window.settings.garmin.response.response = { $slot1 } envió algo que tu diario no pudo leer. volverá a intentarlo en su próxima revisión.

journal.window.settings.garmin.response.storage = tu diario no pudo guardar lo que llegó de { $slot1 }. revisa que la computadora de tu diario tenga espacio libre.

journal.window.settings.garmin.response.busy = tu diario ya está revisando { $slot1 }. vuelve a intentarlo cuando termine.

journal.window.settings.garmin.response.stopped = la revisión se detuvo antes de terminar. tu diario la retomará en su próxima revisión.

journal.window.settings.garmin.response.notconnected = { $slot1 } no está conectado.

journal.window.settings.garmin.response.mobileunavailable = la sincronización de { $slot1 } se hace en una computadora, no en un teléfono.

journal.window.settings.garmin.paste.key = { $slot1 } no aceptó esa clave. cópiala de nuevo desde { $slot2 } o crea una nueva.

journal.window.settings.garmin.paste.access = { $slot1 } rechazó esa clave. revisa tu clave de Personal API en { $slot2 } o crea una nueva.

journal.window.settings.garmin.run.notfound = esa sincronización de { $slot1 } no está en tu diario.

journal.window.settings.garmin.run.deletefailed = tu diario no pudo mover esa sincronización a la papelera.

journal.window.settings.garmin.run.deleteheld = en este momento no se pudo mover esa sincronización a la papelera. vuelve a intentarlo cuando termine cualquier revisión o eliminación.

journal.window.settings.garmin.run.invalidrequest = no se pudo mover esa sincronización a la papelera. vuelve a cargar la página e inténtalo de nuevo.

journal.window.settings.garmin.description = tus entrenamientos, sueño, variabilidad de la frecuencia cardiaca, frecuencia cardiaca, { $body_battery }, estrés, SpO2, peso, pasos, hidratación, ciclo y registros de nutrición de { $garmin_connect } se agregan automáticamente a tu diario con tu propia clave de Personal API.

journal.window.settings.garmin.guide.intro = { $garmin } te permite crear una sola clave activa de Personal API por cuenta. si creas una clave nueva en otro lugar, la de aquí deja de funcionar. { $garmin } muestra la clave una sola vez. las claves vencen a los 30, 90 o 180 días, o al año.

journal.window.settings.garmin.guide.link.label = configuración de Personal API de { $garmin_connect }

journal.window.settings.garmin.guide.step.open = abre { $link } e inicia sesión en tu cuenta de { $garmin_connect }.

journal.window.settings.garmin.guide.step.create = acepta los términos de Personal API de { $garmin }, elige un plazo de vencimiento (hasta 1 año) y crea tu clave.

journal.window.settings.garmin.guide.step.paste = copia enseguida la clave que empieza con { $key_prefix } y pégala abajo.

journal.window.settings.garmin.guide.scope.note = la Personal API de { $garmin } no incluye preparación para entrenar, estado de entrenamiento ni temperatura de la piel. tu diario tampoco descarga los archivos FIT originales, así que estos datos no se agregan a tu diario.

journal.window.settings.garmin.key.note = tu diario guarda la clave y se comunica directamente con { $garmin_connect }.

journal.window.settings.garmin.expires.label = vence el

journal.window.settings.garmin.expires.note = si ingresas la fecha que elegiste en { $garmin_connect }, tu diario te avisa aquí y en fuentes una semana antes. si no, te avisa en las últimas 24 horas.

journal.window.settings.garmin.key.empty = pega primero tu clave de Personal API de { $garmin_connect }.

journal.window.settings.garmin.key.save.failed = no se pudo guardar la clave. vuelve a intentarlo.

journal.window.settings.garmin.replace.note = tus datos de { $garmin } se quedan en tu diario mientras cambias de clave.

journal.window.settings.garmin.disconnect.note = al desconectar { $garmin }, dejan de llegar sus datos nuevos. lo que ya está en tu diario se queda.

journal.window.settings.garmin.load.failed = no se pudo cargar { $garmin }. vuelve a abrir la sincronización para intentarlo de nuevo.

journal.window.settings.garmin.disconnect.failed = no se pudo desconectar { $garmin }. vuelve a intentarlo.

journal.window.settings.garmin.progress.starting = agregando tus datos de { $garmin }, empezando por las semanas más recientes.

journal.window.settings.garmin.progress.queued = tu diario empezará a agregar tus datos de { $garmin } en breve.

journal.window.settings.garmin.progress.days = { $quantity ->
    [one] agregando tus datos de { $garmin }. por ahora hay { $days } día en tu diario.
    [many] agregando tus datos de { $garmin }. por ahora hay { $days } días en tu diario.
   *[other] agregando tus datos de { $garmin }. por ahora hay { $days } días en tu diario.
}

journal.window.settings.garmin.progress.reached = agregando el historial anterior de { $garmin }, hasta el { $day }.

journal.window.settings.garmin.progress.earlier = agregando el historial anterior de { $garmin }.

journal.window.settings.garmin.facts.data.label = en tu diario

journal.window.settings.garmin.facts.data.none = todavía no hay nada

journal.window.settings.garmin.facts.days = { $quantity ->
    [one] { $days } día
    [many] { $days } días
   *[other] { $days } días
}

journal.window.settings.garmin.facts.workouts = { $quantity ->
    [one] { $workouts } entrenamiento
    [many] { $workouts } entrenamientos
   *[other] { $workouts } entrenamientos
}

journal.window.settings.garmin.facts.days.and.workouts = { $days_text }, { $workouts_text }

journal.window.settings.garmin.facts.expires.label = vencimiento de la clave

journal.window.settings.garmin.expiring.soon = tu clave de Personal API de { $garmin } vence pronto. crea una nueva en { $link } y elige "usar una clave nueva" abajo antes de que se pause la sincronización.

journal.window.settings.garmin.expiring.on = tu clave de Personal API de { $garmin } vence el { $date }. crea una nueva en { $link } y elige "usar una clave nueva" abajo antes de que se pause la sincronización.

journal.window.settings.garmin.attention.kept.days = { $quantity ->
    [one] { $days } día de datos de { $garmin } sigue en tu diario.
    [many] { $days } días de datos de { $garmin } siguen en tu diario.
   *[other] { $days } días de datos de { $garmin } siguen en tu diario.
}

journal.window.settings.garmin.attention.kept.none = no se cambió nada en tu diario.

journal.window.settings.garmin.attention.key.hint = las claves de { $garmin } vencen a los 30, 90 o 180 días, o al año. también dejan de funcionar si creas otra en otro lugar, porque { $garmin } permite una sola clave activa por cuenta.

journal.window.settings.garmin.disconnected.days = { $quantity ->
    [one] sin conexión. { $days } día de datos de { $garmin } se queda en tu diario. vuelve a conectar para seguir sincronizando. no se agrega nada dos veces.
    [many] sin conexión. { $days } días de datos de { $garmin } se quedan en tu diario. vuelve a conectar para seguir sincronizando. no se agrega nada dos veces.
   *[other] sin conexión. { $days } días de datos de { $garmin } se quedan en tu diario. vuelve a conectar para seguir sincronizando. no se agrega nada dos veces.
}

journal.window.settings.garmin.runs.summary = { $quantity ->
    [one] sincronizaciones ({ $count })
    [many] sincronizaciones ({ $count })
   *[other] sincronizaciones ({ $count })
}

journal.window.settings.garmin.runs.note = cada fila es una sincronización que agregó o actualizó datos de { $garmin }. si mueves una sincronización a la papelera, solo se quita lo que se agregó con esa sincronización y con ninguna otra.

journal.window.settings.garmin.runs.synced.on = sincronizado: { $day }

journal.window.settings.garmin.runs.rows = { $quantity ->
    [one] { $count } registro
    [many] { $count } registros
   *[other] { $count } registros
}

journal.window.settings.garmin.runs.move.to.trash = mover a la papelera

journal.window.settings.garmin.runs.modal.title = ¿mover esta sincronización a la papelera?

journal.window.settings.garmin.runs.modal.scope = esto mueve a la papelera solo lo que se agregó con esta sincronización y con ninguna otra. lo que se agregó desde otra sincronización u otra fuente queda en tu diario.

journal.window.settings.garmin.runs.modal.shared = { $quantity ->
    [one] { $count } día de este período también tiene datos de otra sincronización de { $garmin }. esos datos se quedan.
    [many] { $count } días de este período también tienen datos de otra sincronización de { $garmin }. esos datos se quedan.
   *[other] { $count } días de este período también tienen datos de otra sincronización de { $garmin }. esos datos se quedan.
}

journal.window.settings.garmin.runs.modal.recovery = puedes recuperarla de la papelera en la configuración hasta que se borre. las revisiones de cada hora no volverán a agregar esos elementos por sí solas.

journal.window.settings.garmin.runs.receipt.moved = se movió esa sincronización de { $garmin } a la papelera.

journal.window.settings.garmin.runs.receipt.recovered = se recuperó esa sincronización de { $garmin }.

journal.window.settings.garmin.runs.receipt.recover.failed = no se pudo recuperar esa sincronización desde aquí. abre la papelera para intentarlo de nuevo.

journal.window.settings.garmin.runs.receipt.failed = no se pudo mover esa sincronización a la papelera. vuelve a intentarlo.

journal.window.settings.garmin.runs.open.trash = abrir la papelera

journal.window.sources.syncs.provider.garmin = { $provider }

journal.window.sources.syncs.empty.hint.with.garmin = { $plaud }, { $granola } y { $garmin } aparecen aquí cuando los conectas en la configuración.

journal.window.sources.syncs.garmin.expiring = la clave vence pronto

journal.window.settings.http.detail.status = algo salió mal. vuelve a intentarlo y, si sigue ocurriendo, revisa el estado del diario.

journal.window.settings.visible.text.see.in.status = ver en la página de estado ›

journal.window.settings.storage.originals.summary = { $quantity ->
    [one] { $raw } con originales · { $purged_quantity ->
        [one] { $purged } sin sus originales
        [many] { $purged } sin sus originales
       *[other] { $purged } sin sus originales
    }
    [many] { $raw } con originales · { $purged_quantity ->
        [one] { $purged } sin sus originales
        [many] { $purged } sin sus originales
       *[other] { $purged } sin sus originales
    }
   *[other] { $raw } con originales · { $purged_quantity ->
        [one] { $purged } sin sus originales
        [many] { $purged } sin sus originales
       *[other] { $purged } sin sus originales
    }
}

journal.window.settings.storage.originals.zero.byte.note =
    { $quantity ->
    [one] 1 segmento tiene un archivo original vacío. este conteo cubre todo tu diario. es posible que la revisión de integridad más reciente cubra menos días. si el archivo no aparece ahí, abre soporte para hacer un reporte.
    [many] { $count } de segmentos tienen archivos originales vacíos. este conteo cubre todo tu diario. es posible que la revisión de integridad más reciente cubra menos días. si los archivos no aparecen ahí, abre soporte para hacer un reporte.
   *[other] { $count } segmentos tienen archivos originales vacíos. este conteo cubre todo tu diario. es posible que la revisión de integridad más reciente cubra menos días. si los archivos no aparecen ahí, abre soporte para hacer un reporte.
    }

journal.window.settings.storage.originals.zero.byte.link = abrir integridad del diario en la página de estado

journal.window.settings.trash.kind.label.quarantined.ingest = archivo recibido apartado

journal.window.settings.removal.kind.quarantined.ingest = archivo recibido apartado

journal.window.settings.removal.history.group.quarantined.ingest.count = { $quantity ->
    [one] { $count } archivo recibido y apartado
    [many] { $count } archivos recibidos y apartados
   *[other] { $count } archivos recibidos y apartados
}

journal.window.settings.removal.kind.email = correo

journal.window.settings.removal.kind.email.attachment = archivo adjunto

journal.window.settings.removal.history.group.email.count = { $quantity ->
    [one] { $count } correo
    [many] { $count } correos
   *[other] { $count } correos
}

journal.window.settings.removal.history.group.email.attachment.count = { $quantity ->
    [one] { $count } archivo adjunto
    [many] { $count } archivos adjuntos
   *[other] { $count } archivos adjuntos
}

journal.window.settings.removal.history.group.email.with.attachments.count = { $quantity ->
    [one] { $files_quantity ->
        [one] { $count } correo y { $files } archivo adjunto
        [many] { $count } correo y { $files } archivos adjuntos
       *[other] { $count } correo y { $files } archivos adjuntos
    }
    [many] { $files_quantity ->
        [one] { $count } correos y { $files } archivo adjunto
        [many] { $count } correos y { $files } archivos adjuntos
       *[other] { $count } correos y { $files } archivos adjuntos
    }
   *[other] { $files_quantity ->
        [one] { $count } correos y { $files } archivo adjunto
        [many] { $count } correos y { $files } archivos adjuntos
       *[other] { $count } correos y { $files } archivos adjuntos
    }
}

journal.window.settings.removal.history.action.mailbox.delete = { $quantity ->
    [one] se quitó porque se eliminó en tu buzón
    [many] se quitaron porque se eliminaron en tu buzón
   *[other] se quitaron porque se eliminaron en tu buzón
}

journal.window.settings.field.label.suggest.profile.pics.from.meetings.and.photos = fotos de perfil a partir de reuniones y fotos

journal.window.settings.visible.text.faces.photos.description = tu diario busca rostros en las grabaciones de tus reuniones y en tus fotos, relaciona con esas fotos a las personas que reconoce de las reuniones y sugiere fotos de perfil para ellas. tú eliges la imagen o dejas el perfil sin foto.

journal.window.settings.visible.text.faces.photos.how.runs = funciona donde está tu diario, con fotogramas de las grabaciones de tus reuniones y con las fotos que tu diario revisa o guarda.

journal.window.settings.visible.text.faces.photos.how.pace = las grabaciones de reuniones anteriores se leen poco a poco en segundo plano mientras sigan en tu diario. las fotos se revisan cuando llegan.

journal.window.settings.visible.text.faces.photos.how.agents = los agentes que conectas a tu diario pueden recibir la foto de perfil de una persona. si es una sugerencia, llega marcada como tal. puedes desactivar las fotos de perfil para cada agente. un agente conectado que solo puede ver algunas facetas recibe la foto solo si proviene de una reunión o foto en una de esas facetas.

journal.window.settings.visible.text.faces.photos.how.matching = en las reuniones, tu diario solo asocia un rostro a una persona si aparece junto a su nombre o está solo en su recuadro de video. en las fotos, solo busca coincidencias con personas que tu diario ya conoce de reuniones. cuando fotos está activada, también revisa fotos guardadas o compartidas que otras personas tomaron cerca de tus momentos para decidir si las agrega. una foto solo se asigna a la persona cuando la eliges.

journal.window.settings.visible.text.faces.photos.clear.body = esto borra todos los datos de rostros que tu diario encontró en las grabaciones de tus reuniones y en tus fotos, las fotos de perfil que elegiste para las personas, tus respuestas sobre rostros y las sugerencias de fusión que surgieron de rostros, incluidas las copias que estén en la papelera. no se puede deshacer.

journal.window.settings.visible.text.faces.photos.clear.stays = tus personas, sus nombres, tus grabaciones y tus fotos se quedan. una copia de seguridad anterior todavía podría contener datos de rostros.

journal.window.settings.sync.email.title = correo

journal.window.settings.sync.email.description = conecta y administra el correo en fuentes.

journal.window.settings.sync.email.open = abrir en fuentes

journal.window.sources.selective.state.ready = lista para configurar

journal.window.sources.selective.state.setting.up = configurando

journal.window.sources.selective.state.on = activada

journal.window.sources.selective.state.needs.attention = necesita atención

journal.window.sources.selective.state.off = desactivada

journal.window.sources.selective.state.paused = en pausa

journal.window.sources.selective.state.unavailable = no disponible

journal.window.sources.selective.back.sources = fuentes

journal.window.sources.selective.range.heading = de antes de hoy

journal.window.sources.selective.range.thirty.days = los últimos 30 días

journal.window.sources.selective.range.six.months = los últimos 6 meses

journal.window.sources.selective.range.one.year = el último año

journal.window.sources.selective.range.all = todo

journal.window.sources.selective.range.all.since = desde { $month }

journal.window.sources.selective.range.none = nada de antes de hoy

journal.window.sources.selective.range.already.brought.in = ya se agregó

journal.window.sources.selective.estimate.heading = qué se procesará con esta opción

journal.window.sources.selective.estimate.delta.heading = qué más se procesará con esta opción

journal.window.sources.selective.estimate.segments = { $quantity ->
    [one] ~1 segmento
    [many] ~{ $count } segmentos
   *[other] ~{ $count } segmentos
}

journal.window.sources.selective.estimate.new.segments = { $quantity ->
    [one] ~1 segmento nuevo
    [many] ~{ $count } segmentos nuevos
   *[other] ~{ $count } segmentos nuevos
}

journal.window.sources.selective.estimate.days = { $quantity ->
    [one] 1 día
    [many] { $count } días
   *[other] { $count } días
}

journal.window.sources.selective.estimate.more.days = { $quantity ->
    [one] 1 día más
    [many] { $count } días más
   *[other] { $count } días más
}

journal.window.sources.selective.estimate.thoughts = { $quantity ->
    [one] ~1 pensamiento
    [many] ~{ $count } pensamientos
   *[other] ~{ $count } pensamientos
}

journal.window.sources.selective.action.start.from.today = empezar desde hoy

journal.window.sources.selective.action.save.choice = guardar selección

journal.window.sources.selective.action.cancel = cancelar

journal.window.sources.selective.action.disconnect = desconectar

journal.window.sources.selective.action.try.again = reintentar

journal.window.sources.selective.action.show = mostrar

journal.window.sources.selective.action.hide = ocultar

journal.window.sources.email.title = correo

journal.window.sources.email.provider.gmail = Gmail

journal.window.sources.email.gmail.sign.in = iniciar sesión con Google

journal.window.sources.email.provider.auth.kind.offer = inicio de sesión con Google o contraseña de aplicación

journal.window.sources.email.connect.help.body.offer = Google requiere que actives la verificación en dos pasos antes de crear una contraseña de aplicación. Google también desactiva estas contraseñas para las cuentas que solo usan llaves de seguridad, las cuentas inscritas en Protección Avanzada y algunas cuentas de trabajo o escolares administradas por Google Workspace. para conectarte por IMAP necesitas una contraseña de aplicación. prueba iniciar sesión con Google arriba (Protección Avanzada y algunas cuentas de Google Workspace todavía pueden bloquear apps de terceros).

journal.window.sources.email.gmail.signin.starting = abriendo la página de inicio de sesión de Google…

journal.window.sources.email.gmail.reassure = abre Google en tu navegador. no se sincroniza nada hasta que revises lo que se encontró y elijas qué agregar.


journal.window.sources.email.gmail.trust.surface = tu diario solo le pide a Google permiso para ver tus mensajes y tu configuración de correo. nunca envía, cambia ni elimina nada en Gmail. tu diario se conecta directamente con Google. sol pbc no interviene en el inicio de sesión ni en la sincronización.

journal.window.sources.email.gmail.fold.scan = tu diario revisa tu buzón mediante la interfaz de correo de Google. primero indexa los encabezados y guarda solo los mensajes que elijas. no se agrega nada a tu diario hasta que elijas.

journal.window.sources.email.gmail.fold.index = tu diario guarda un índice local de encabezados para que las revisiones sean rápidas. cuando eliminas un correo en Gmail, se quita de tu diario al sincronizar el buzón. si desconectas el correo o el acceso deja de funcionar, los mensajes que ya están en tu diario se quedan. al desconectar, también se quita el índice de encabezados.

journal.window.sources.email.gmail.fold.storage.hardware = tu acceso a Google se sella con una clave integrada en la computadora donde funciona tu diario. solo se puede abrir ahí y queda fuera de las copias de seguridad. si mueves o restauras tu diario, volverás a iniciar sesión sin perder el correo que ya está en tu diario.

journal.window.sources.email.gmail.fold.storage.osstore = tu acceso a Google se guarda con la protección que tu sistema operativo ofrece para tu cuenta y queda fuera de las copias de seguridad. si mueves o restauras tu diario, tal vez tengas que volver a iniciar sesión. el correo que ya está en tu diario se queda.

journal.window.sources.email.gmail.fold.storage.memory = Google exige un almacenamiento protegido. tu diario conserva este acceso en la memoria hasta que pueda guardarlo de forma segura o hasta que tu diario se reinicie.

journal.window.sources.email.gmail.fold.provider = si elegiste un proveedor de modelos externo para tu diario, sus términos se aplican a lo que tu diario le envía.

journal.window.sources.email.gmail.fold.revoke = al desconectar, se detiene la sincronización de correo y se quita tu acceso guardado a Google. cuando puede, tu diario le pide a Google que quite el acceso a tu correo. también puedes quitar el acceso de solstone desde tu cuenta de Google.

journal.window.sources.email.gmail.paste.placeholder = http://127.0.0.1:...

journal.window.sources.email.gmail.error.denied = no se pudo terminar de iniciar sesión con Google.

journal.window.sources.email.gmail.error.expired = venció ese intento de iniciar sesión con Google. vuelve a intentar iniciar sesión.

journal.window.sources.email.gmail.error.scope = Google devolvió un permiso distinto al de solo lectura del correo, así que tu diario no guardó el acceso. vuelve a intentarlo y permite solo la lectura del correo, o usa una contraseña de aplicación de Google abajo.

journal.window.sources.email.gmail.error.exchange = no se pudo terminar de iniciar sesión con Google. vuelve a intentarlo.

journal.window.sources.email.gmail.error.network = tu diario no pudo terminar de consultar con Google. vuelve a intentarlo más tarde.

journal.window.sources.email.gmail.error.unavailable = el inicio de sesión con Google no está disponible aquí. en su lugar, puedes usar una contraseña de aplicación de Google.

journal.window.sources.email.gmail.password.route = usar una contraseña de aplicación de Google

journal.window.sources.email.gmail.password.fold.summary = cómo funciona una contraseña de aplicación y cómo revocarla

journal.window.sources.email.gmail.password.fold.scan = tu diario usa comandos IMAP de solo lectura para revisar primero los encabezados. después lee solo los mensajes que elijas.

journal.window.sources.email.gmail.password.fold.index = tu diario guarda un índice local de encabezados para que las revisiones sean rápidas. cuando eliminas un correo en Gmail, se quita de tu diario al sincronizar el buzón. si desconectas el correo o la contraseña de aplicación deja de funcionar, los mensajes que ya están en tu diario se quedan. al desconectar, también se quita el índice de encabezados.

journal.window.sources.email.gmail.password.fold.revoke = al desconectar, se quita tu contraseña de aplicación y se detiene la sincronización. también puedes revocar esta contraseña de aplicación cuando quieras desde tu cuenta de Google. al cambiar la contraseña de Google se revocan automáticamente todas las contraseñas de aplicación.

journal.window.sources.email.steady.fact.connected = conexión mediante

journal.window.sources.email.steady.fact.connected.password = contraseña de aplicación

journal.window.sources.email.steady.fact.connected.password.sub = tu diario solo lee, aunque la contraseña de aplicación también permite enviar y eliminar correo

journal.window.sources.email.steady.fact.connected.google = inicio de sesión con Google

journal.window.sources.email.steady.fact.connected.google.sub = permiso de correo de solo lectura

journal.window.sources.email.gmail.switch.heading = cambiar al inicio de sesión con Google

journal.window.sources.email.gmail.switch.body = cambia { $account } de una contraseña de aplicación al inicio de sesión con Google de solo lectura. tu diario quita la contraseña de aplicación guardada. los mensajes que ya están en tu diario y tu selección se quedan como están.

journal.window.sources.email.gmail.switch.action = cambiar al inicio de sesión con Google

journal.window.sources.email.gmail.switch.error.account = iniciaste sesión con { $actual }. inicia sesión con { $expected } para cambiar este buzón.

journal.window.sources.email.gmail.switch.error.denied = no se pudo terminar de iniciar sesión con Google.

journal.window.sources.email.gmail.switch.error.scope = tu diario necesita acceso de solo lectura al correo. vuelve a intentarlo y permite solo ese permiso.

journal.window.sources.email.gmail.switch.error.failed = no se pudo completar el cambio. revisa cómo está conectado tu buzón antes de volver a intentarlo.

journal.window.sources.email.gmail.switch.receipt = se cambió al inicio de sesión con Google. se quitó la contraseña de aplicación de tu diario y tu correo y tu selección quedaron como estaban. puedes eliminar la contraseña de aplicación anterior en Google si ya no la necesitas.

journal.window.sources.email.gmail.disconnect.modal.body = los mensajes que ya están en tu diario se quedan. al desconectar, se detiene la sincronización de correo aquí y se quita tu acceso guardado a Google. tu diario también quita su índice de encabezados y tu selección guardada, así que volver a conectar más adelante implica revisar de nuevo el buzón y elegir qué agregar.

journal.window.sources.email.gmail.stopped.row = este inicio de sesión de Google dejó de funcionar. no se recibe nada nuevo. los mensajes que ya están en tu diario se quedan. vuelve a iniciar sesión o usa una contraseña de aplicación.

journal.window.sources.email.gmail.stopped.row.nooffer = este inicio de sesión de Google dejó de funcionar. no se recibe nada nuevo. los mensajes que ya están en tu diario se quedan. conéctate con una contraseña de aplicación.

journal.window.sources.email.gmail.stopped.alert = este inicio de sesión de Google dejó de funcionar. los mensajes que ya están en tu diario se quedan. vuelve a iniciar sesión para reanudar la sincronización.

journal.window.sources.email.gmail.stopped.alert.nooffer = este inicio de sesión de Google dejó de funcionar, así que no se recibe nada nuevo. los mensajes que ya están en tu diario se quedan. conéctate con una contraseña de aplicación de Google abajo para reanudar la sincronización.

journal.window.sources.email.gmail.stopped.signin = volver a iniciar sesión con Google

journal.window.sources.email.gmail.reconnect.error.account = iniciaste sesión con { $actual } en lugar de { $expected }. inicia sesión con { $expected } para reanudar la sincronización de este buzón o desconéctalo primero para conectar uno distinto.

journal.window.sources.email.gmail.recover.heading = o conectarte con una contraseña de aplicación de Google

journal.window.sources.email.gmail.recover.heading.nooffer = conectarte con una contraseña de aplicación de Google

journal.window.sources.email.gmail.recover.intro = si Google no te permite iniciar sesión, puedes reanudar la sincronización con una contraseña de aplicación. tus mensajes y tu selección se quedan como están.

journal.window.sources.email.gmail.recover.intro.nooffer = tus mensajes y tu selección se quedan como están.

journal.window.sources.email.gmail.recover.scope = una contraseña de aplicación de Google también puede permitir que una app envíe y elimine correo. tu diario solo lee.

journal.window.sources.email.gmail.recover.submit = conectar con contraseña de aplicación

journal.window.sources.email.gmail.recover.saved = se conectó con una contraseña de aplicación.

journal.window.sources.email.gmail.needed.row = vuelve a iniciar sesión con Google para reanudar la sincronización.

journal.window.sources.email.gmail.needed.row.nooffer = conéctate con una contraseña de aplicación de Google para reanudar la sincronización.

journal.window.sources.email.gmail.needed.alert = vuelve a iniciar sesión con Google para reanudar la sincronización. el correo que ya está en tu diario se queda.

journal.window.sources.email.gmail.needed.alert.nooffer = conéctate con una contraseña de aplicación de Google para reanudar la sincronización. el correo que ya está en tu diario se queda.





journal.window.sources.email.gmail.needed.memory.password.intro = la contraseña de aplicación se guarda en la configuración de tu diario y sigue funcionando después de un reinicio. tus mensajes y tu selección se quedan como están.

journal.window.sources.email.imap.row.attention.needed = vuelve a iniciar sesión para reanudar la sincronización.


journal.window.sources.email.oauth.needed.alert = vuelve a iniciar sesión para reanudar la sincronización. el correo que ya está en tu diario se queda.


journal.window.sources.email.provider.auth.kind = contraseña de aplicación

journal.window.sources.email.row.ready = conecta un buzón para agregar los mensajes que enviaste.

journal.window.sources.email.row.connect = conectar correo

journal.window.sources.email.row.scanning = revisando encabezados: { $checked } de { $total } mensajes. todavía no se leyó el contenido de ningún mensaje.

journal.window.sources.email.row.scanning.empty = revisando encabezados. todavía no se leyó el contenido de ningún mensaje.

journal.window.sources.email.row.open = abrir correo

journal.window.sources.email.row.scan.done = { $quantity ->
    [one] revisión completa. puedes elegir 1 mensaje enviado.
    [many] revisión completa. puedes elegir entre { $count } mensajes enviados.
   *[other] revisión completa. puedes elegir entre { $count } mensajes enviados.
}

journal.window.sources.email.row.choose = elegir qué mensajes agregar

journal.window.sources.email.row.bringing.in = agregando { $done } de { $total } mensajes

journal.window.sources.email.row.follow.status = seguir el correo anterior en la página de estado

journal.window.sources.email.row.in.journal = { $count } en tu diario

journal.window.sources.email.row.left.out.summary = { $count } sin agregar

journal.window.sources.email.row.left.out.note = no se guarda el contenido de los mensajes que quedaron fuera.

journal.window.sources.email.row.manage = administrar correo

journal.window.sources.email.row.attention.password = Gmail dejó de aceptar esta contraseña de aplicación. no se recibe nada nuevo.

journal.window.sources.email.row.attention.imap = Gmail no permite que tu diario lea Todos por IMAP. no se recibe nada nuevo.

journal.window.sources.email.row.attention.unreachable = no se pudo conectar con Gmail en este momento. no se recibe nada nuevo.

journal.window.sources.email.row.attention.incomplete = las últimas sincronizaciones de correo no terminaron. tu diario sigue intentando.

journal.window.sources.email.row.fix = resolver en correo

journal.window.sources.email.row.disconnected = { $quantity ->
    [one] desconectado. 1 mensaje que ya está en tu diario se queda.
    [many] desconectado. los { $count } mensajes que ya están en tu diario se quedan.
   *[other] desconectado. los { $count } mensajes que ya están en tu diario se quedan.
}

journal.window.sources.email.row.disconnected.none = desconectado.

journal.window.sources.email.row.reconnect = volver a conectar el correo

journal.window.sources.email.connect.lede = agrega el correo que escribiste y el mensaje al que responde cada respuesta. tu diario revisa el buzón primero y luego te deja elegir qué agregar antes de que se sincronice nada.

journal.window.sources.email.connect.provider.label = proveedor de correo

journal.window.sources.email.connect.provider.note = elige Gmail para configurar Google paso a paso o IMAP para cualquier proveedor que admita IMAP con una contraseña o contraseña de aplicación.

journal.window.sources.email.connect.trust.surface = una contraseña de aplicación de Google también puede permitir que una app envíe y elimine correo. tu diario solo lee el correo. nunca lo envía ni lo marca como leído, etiqueta, mueve o elimina. tu diario se conecta directamente con Google. sol pbc no interviene en el inicio de sesión ni en la sincronización.

journal.window.sources.email.connect.use.surface = tu diario usa el correo que agregas para la búsqueda, y lo organiza y resume con el modelo que elegiste. los agentes solo pueden leerlo donde les des acceso. los servicios opcionales que activas para todo tu diario tratan el correo como todo lo demás que contiene.

journal.window.sources.email.connect.trust.summary = cómo funciona y cómo revocarla

journal.window.sources.email.connect.trust.bullet1 = tu diario usa comandos IMAP de solo lectura para revisar primero los encabezados y luego leer solo los mensajes que elijas.

journal.window.sources.email.connect.trust.bullet2 = guarda lo que escribiste, el mensaje al que respondiste, el texto de los mensajes que reenviaste (cada uno hasta un límite de tamaño) y los nombres de los adjuntos. también guarda lo que lee de los adjuntos que elijas agregar (y los archivos originales solo si activas esa opción). no guarda los mensajes sin procesar, los encabezados completos ni el HTML.

journal.window.sources.email.connect.trust.bullet3 = tu diario guarda un índice local de encabezados para que las revisiones sean rápidas. al desconectar, se detiene la sincronización y se quitan la contraseña de aplicación y el índice de encabezados. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.connect.trust.bullet4 = puedes revocar esta contraseña de aplicación cuando quieras desde tu cuenta de Google. al cambiar tu contraseña de Google se revocan automáticamente todas las contraseñas de aplicación.

journal.window.sources.email.connect.guide.heading = crear una contraseña de aplicación de Google

journal.window.sources.email.connect.guide.step1.link = abre las contraseñas de aplicación de Google

journal.window.sources.email.connect.guide.step2 = escribe un nombre como "solstone" y selecciona crear.

journal.window.sources.email.connect.guide.step3 = copia la contraseña de 16 caracteres y pégala abajo. puedes dejar los espacios.

journal.window.sources.email.connect.help.summary = ¿no ves las contraseñas de aplicación en Google?

journal.window.sources.email.connect.help.body = Google requiere que actives la verificación en dos pasos antes de crear una contraseña de aplicación. Google también desactiva estas contraseñas para las cuentas que solo usan llaves de seguridad, las cuentas inscritas en Protección Avanzada y algunas cuentas de trabajo o escolares administradas por Google Workspace. para conectar Gmail por IMAP necesitas una contraseña de aplicación.

journal.window.sources.email.connect.field.email = dirección de Gmail

journal.window.sources.email.connect.placeholder.email = you@gmail.com

journal.window.sources.email.connect.field.password = contraseña de aplicación

journal.window.sources.email.connect.placeholder.password = xxxx xxxx xxxx xxxx

journal.window.sources.email.connect.submit = conectar y revisar encabezados

journal.window.sources.email.connect.submitting = conectando…

journal.window.sources.email.connect.reassurance = no se sincroniza nada durante la revisión. podrás revisar lo que se encontró antes de que se agregue un mensaje.

journal.window.sources.email.error.auth = Gmail no aceptó este correo y contraseña de aplicación. revisa que hayas usado una contraseña de aplicación de 16 caracteres en lugar de tu contraseña habitual de Google y vuelve a intentarlo.

journal.window.sources.email.error.imap = no se pudo leer Todos por IMAP. en la configuración de Gmail, ve a Etiquetas y activa "Mostrar en IMAP" para Todos. si IMAP está desactivado, consulta con quien administra tu Google Workspace. luego vuelve a intentarlo.

journal.window.sources.email.error.unreachable = no se pudo conectar con Gmail en este momento. revisa la conexión a internet de tu diario y vuelve a intentarlo.

journal.window.sources.email.error.missing.email = ingresa tu dirección de Gmail.

journal.window.sources.email.error.missing.password = ingresa tu contraseña de aplicación de Google de 16 caracteres.

journal.window.sources.email.error.load = no se pudo cargar el estado del correo. vuelve a intentarlo.

journal.window.sources.email.error.preview = no se pudieron actualizar los recuentos de mensajes. vuelve a intentarlo.

journal.window.sources.email.error.action = no se pudo completar esa acción en este momento. vuelve a intentarlo.

journal.window.sources.email.error.busy = ya hay una revisión o sincronización de correo en curso. espera un momento y vuelve a intentarlo.

journal.window.sources.email.scan.heading = revisando los encabezados de tu buzón

journal.window.sources.email.scan.progress = { $checked } de { $total } mensajes revisados

journal.window.sources.email.scan.stat.sent = mensajes enviados encontrados hasta ahora

journal.window.sources.email.scan.stat.earliest = mensaje enviado más antiguo encontrado hasta ahora

journal.window.sources.email.scan.stat.bodies = contenidos de mensajes leídos

journal.window.sources.email.scan.reassurance = puedes salir de esta página mientras se hace la revisión. no se sincroniza nada hasta que vuelvas y elijas.

journal.window.sources.email.scan.cancel = cancelar revisión

journal.window.sources.email.scan.paused.notice = la revisión se pausó en { $checked } de { $total } mensajes. se guardó lo que ya se revisó.

journal.window.sources.email.scan.resume = reanudar revisión

journal.window.sources.email.choose.heading = elegir qué mensajes agregar

journal.window.sources.email.choose.summary = se revisaron { $scanned } mensajes de tu buzón. se pueden agregar { $eligible } mensajes enviados desde { $earliest } hasta hoy. { $left_out } quedaron fuera.

journal.window.sources.email.choose.summary.no.leftout = se revisaron { $scanned } mensajes de tu buzón. se pueden agregar { $eligible } mensajes enviados desde { $earliest } hasta hoy.

journal.window.sources.email.choose.summary.no.sent = se revisaron { $scanned } mensajes de tu buzón. no hay mensajes enviados listos para agregar.

journal.window.sources.email.choose.folder.cap = Gmail devolvió una cifra redonda exacta que podría deberse a un límite de carpetas de IMAP. revisa Reenvío y correo POP/IMAP en la configuración de Gmail si parece que faltan mensajes enviados anteriores.

journal.window.sources.email.choose.left.out.summary = { $count } quedaron fuera automáticamente

journal.window.sources.email.choose.left.out.note = se omiten automáticamente y no se guarda el contenido de estos mensajes.

journal.window.sources.email.reason.calendar = respuestas a invitaciones del calendario

journal.window.sources.email.reason.auto = respuestas automáticas

journal.window.sources.email.reason.drafts = borradores

journal.window.sources.email.reason.bounces = informes de entrega

journal.window.sources.email.choose.range.count = { $quantity ->
    [one] 1 mensaje
    [many] { $count } mensajes
   *[other] { $count } mensajes
}

journal.window.sources.email.choose.range.none.count = 0 mensajes anteriores

journal.window.sources.email.choose.range.delta = { $quantity ->
    [one] +1 mensaje más
    [many] +{ $count } mensajes más
   *[other] +{ $count } mensajes más
}

journal.window.sources.email.choose.range.helper = los mensajes nuevos que envíes de los tipos elegidos se agregan por sí solos después de empezar. puedes cambiar esto más adelante.

journal.window.sources.email.choose.types.heading = tipos de mensajes

journal.window.sources.email.type.replies = respuestas

journal.window.sources.email.type.replies.desc = mensajes que enviaste como respuesta, con el mensaje al que respondiste junto al tuyo.

journal.window.sources.email.type.new = mensajes nuevos

journal.window.sources.email.type.new.desc = mensajes que iniciaste, con su asunto.

journal.window.sources.email.type.forwards = reenvíos

journal.window.sources.email.type.forwards.desc = mensajes que reenviaste, con tu nota y el texto reenviado.

journal.window.sources.email.choose.types.validation = elige al menos un tipo de mensaje.

journal.window.sources.email.choose.estimate.zero = 0 segmentos anteriores · 0 días pasados · 0 pensamientos para ponerse al día

journal.window.sources.email.choose.estimate.gloss1 = los mensajes enviados en momentos cercanos comparten un segmento.

journal.window.sources.email.choose.confirm = { $quantity ->
    [one] agregar 1 mensaje
    [many] agregar { $count } mensajes
   *[other] agregar { $count } mensajes
}

journal.window.sources.email.widen.heading = cambiar qué se agrega

journal.window.sources.email.widen.intro = puedes retroceder más en el tiempo o cambiar qué tipos se agregan. los mensajes que ya están en tu diario no se vuelven a agregar.

journal.window.sources.email.widen.untick.note = si desmarcas un tipo, se dejan de agregar los mensajes futuros de ese tipo. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.widen.confirm = { $quantity ->
    [one] agregar 1 mensaje más
    [many] agregar { $count } mensajes más
   *[other] agregar { $count } mensajes más
}

journal.window.sources.email.files.heading = archivos adjuntos

journal.window.sources.email.files.option.names = solo nombres

journal.window.sources.email.files.option.names.desc = el nombre de cada archivo se queda con su mensaje. no se lee nada de su contenido.

journal.window.sources.email.files.option.sent = archivos del correo que enviaste

journal.window.sources.email.files.option.sent.desc = archivos PDF, archivos de texto e imágenes que adjuntaste.

journal.window.sources.email.files.option.both = archivos de ambos lados

journal.window.sources.email.files.option.both.desc = también los archivos de los mensajes a los que respondiste.

journal.window.sources.email.files.option.count = { $quantity ->
    [one] 1 archivo
    [many] { $count } archivos
   *[other] { $count } archivos
}

journal.window.sources.email.files.found = { $quantity ->
    [one] 1 archivo adjunto, hasta { $size }
    [many] { $count } archivos adjuntos, hasta { $size }
   *[other] { $count } archivos adjuntos, hasta { $size }
}

journal.window.sources.email.files.names.too.large = solo el nombre: demasiado grande para agregarlo automáticamente

journal.window.sources.email.files.names.uncertain = archivos en el mensaje mismo, algunos podrían ser decorativos

journal.window.sources.email.files.names.unsupported = solo el nombre: tipos de archivo que tu diario no lee

journal.window.sources.email.files.already.synced = de todos estos archivos, los del correo que ya está en tu diario

journal.window.sources.email.files.found.note = puedes agregar desde su mensaje un archivo incluido en el propio mensaje o demasiado grande para agregarse automáticamente. si es demasiado grande para que tu diario lo lea, solo se guarda el nombre. el recuento usa encabezados, así que lo que se agrega puede variar.

journal.window.sources.email.files.originals.label = conservar también los archivos originales

journal.window.sources.email.files.originals.desc = tu diario siempre guarda lo que leyó de cada archivo. esta opción también conserva el archivo mismo, en lugar de quitar cada copia guardada cuando tu diario termina con él.

journal.window.sources.email.files.originals.later = de los archivos que ya están en tu diario solo se conserva lo que se leyó.

journal.window.sources.email.files.narrow.note = los archivos que ya están en tu diario se quedan. los que todavía no se agregaron siguen tu nueva elección.

journal.window.sources.email.files.estimate.heading = qué se agregará con los archivos

journal.window.sources.email.files.estimate.files = { $quantity ->
    [one] ~1 archivo
    [many] ~{ $count } archivos
   *[other] ~{ $count } archivos
}

journal.window.sources.email.files.estimate.zero = no hay archivos nuevos para leer

journal.window.sources.email.files.estimate.gloss = los archivos se guardan durante la sincronización y se leen en segundo plano. las fotos y otras imágenes pueden usar un pensamiento cada una, aparte de los mensajes de arriba. tu diario habilita la búsqueda del texto de las capturas de pantalla y de las páginas escaneadas de archivos PDF, sin pensamientos.

journal.window.sources.email.files.confirm = agregar los archivos

journal.window.sources.email.steady.fact.files = archivos adjuntos

journal.window.sources.email.steady.fact.files.originals.kept = se guardan los archivos originales

journal.window.sources.email.steady.fact.files.originals.not.kept = no se guardan los archivos originales

journal.window.sources.email.steady.fact.files.history = archivos del correo anterior

journal.window.sources.email.steady.fact.files.history.value = { $done } de { $total } mensajes revisados

journal.window.sources.email.steady.fact.files.history.sub = primero los más recientes

journal.window.sources.email.file.state.ambiguous = en el mensaje mismo, se conserva solo el nombre

journal.window.sources.email.file.state.too.large = demasiado grande para agregarlo automáticamente

journal.window.sources.email.file.state.over.limit = demasiado grande para que tu diario lo lea

journal.window.sources.email.file.state.unsupported = un tipo de archivo que tu diario no lee

journal.window.sources.email.file.state.unavailable = ya no está en tu buzón

journal.window.sources.email.file.state.pending = en espera de lectura

journal.window.sources.email.file.state.pending.pdf = guardado, en espera hasta que tu diario pueda leer archivos PDF

journal.window.sources.email.file.state.pending.reader = guardado, en espera hasta que tu diario pueda leer este tipo de archivo

journal.window.sources.email.file.state.pending.thinking = guardado, en espera hasta que se active el razonamiento

journal.window.sources.email.file.state.failed = tu diario no pudo leer este archivo

journal.window.sources.email.file.state.removed = se quitó de tu diario

journal.window.sources.email.file.state.decorative = parte de una firma o de un correo anterior, se conserva solo el nombre

journal.window.sources.email.file.state.names.only = solo el nombre

journal.window.sources.email.file.state.partial = solo se pudo leer parte de este archivo

journal.window.sources.email.file.state.encrypted = está cifrado, así que no se puede leer

journal.window.sources.email.file.state.reader.unavailable = se conserva solo el nombre hasta que tu diario pueda leer archivos PDF

journal.window.sources.email.file.action.bring.in = agregar al diario

journal.window.sources.email.file.action.download = descargar original

journal.window.sources.email.fetch.heading = agregando los mensajes que elegiste

journal.window.sources.email.fetch.progress = { $done } de { $total } mensajes en tu diario

journal.window.sources.email.fetch.explanation = tu diario obtiene los mensajes elegidos del más nuevo al más antiguo. después procesa los días anteriores, luego de la actividad de hoy.

journal.window.sources.email.fetch.status.link = seguir y pausar el historial anterior en la página de estado

journal.window.sources.email.steady.fact.sent = mensajes enviados encontrados

journal.window.sources.email.steady.fact.sent.span = desde { $earliest } hasta hoy

journal.window.sources.email.steady.fact.in.journal = en tu diario

journal.window.sources.email.steady.fact.deleted = mensajes que eliminaste

journal.window.sources.email.steady.fact.outside = fuera de tu selección

journal.window.sources.email.steady.fact.outside.thirty.days = de hace más de 30 días

journal.window.sources.email.steady.fact.outside.six.months = de hace más de 6 meses

journal.window.sources.email.steady.fact.outside.one.year = de hace más de un año

journal.window.sources.email.steady.fact.outside.none = de antes de que empezaras

journal.window.sources.email.steady.fact.left.out = sin agregar

journal.window.sources.email.steady.fact.choice = selección

journal.window.sources.email.steady.fact.last.added = última incorporación

journal.window.sources.email.steady.fact.last.checked = última revisión

journal.window.sources.email.steady.boundary1 = si eliminas en Gmail un correo que ya está en tu diario, se quita al sincronizar el buzón sin pasar por la papelera del diario. para recuperarlo, restáuralo en Gmail mientras siga ahí.

journal.window.sources.email.steady.boundary2 = los mensajes que eliminas dentro de tu diario van a su papelera y no vuelven en una sincronización posterior.

journal.window.sources.email.steady.boundary3 = para mover un correo a la papelera, ábrelo en la vista recuerdos y elimínalo.

journal.window.sources.email.steady.action.change = cambiar qué se agrega

journal.window.sources.email.steady.action.check = revisar ahora

journal.window.sources.email.steady.action.password = usar una contraseña nueva

journal.window.sources.email.steady.check.started = revisando si hay mensajes nuevos en Gmail.

journal.window.sources.email.runs.summary = sincronizaciones anteriores

journal.window.sources.email.runs.move.to.trash = mover a la papelera

journal.window.sources.email.runs.modal.title = ¿mover a la papelera los mensajes de esta sincronización?

journal.window.sources.email.runs.modal.body = { $quantity ->
    [one] esto mueve 1 mensaje de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en Gmail. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
    [many] esto mueve { $count } mensajes de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en Gmail. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
   *[other] esto mueve { $count } mensajes de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en Gmail. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
}

journal.window.sources.email.runs.modal.confirm = { $quantity ->
    [one] mover 1 mensaje a la papelera
    [many] mover { $count } mensajes a la papelera
   *[other] mover { $count } mensajes a la papelera
}

journal.window.sources.email.runs.receipt.moved = { $quantity ->
    [one] se movió 1 mensaje a la papelera.
    [many] se movieron { $count } mensajes a la papelera.
   *[other] se movieron { $count } mensajes a la papelera.
}

journal.window.sources.email.runs.receipt.recover = recuperar

journal.window.sources.email.runs.receipt.open.trash = abrir la papelera

journal.window.sources.email.runs.receipt.recovered = se recuperaron los mensajes de la papelera.

journal.window.sources.email.runs.receipt.recover.failed = no se pudieron recuperar esos mensajes desde aquí. abre la papelera para intentarlo de nuevo.

journal.window.sources.email.attention.password.alert = Gmail dejó de aceptar esta contraseña de aplicación. si cambias tu contraseña de Google, se revocan automáticamente las contraseñas de aplicación. crea una nueva en Google y guárdala aquí para reanudar la sincronización. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.attention.password.field = nueva contraseña de aplicación

journal.window.sources.email.attention.password.save = guardar contraseña nueva

journal.window.sources.email.attention.password.saved = se guardó la nueva contraseña de aplicación.

journal.window.sources.email.disconnect.modal.title = ¿desconectar Gmail?

journal.window.sources.email.disconnect.modal.body = esto quita tu contraseña de aplicación y deja de sincronizar correo nuevo. los mensajes que ya están en tu diario se quedan. tu diario también quita su índice de encabezados y tu selección guardada, así que volver a conectar más adelante implica revisar de nuevo el buzón y elegir qué agregar.

journal.window.sources.email.disconnected.note = { $quantity ->
    [one] Gmail está desconectado. 1 mensaje que ya está en tu diario se queda.
    [many] Gmail está desconectado. los { $count } mensajes que ya están en tu diario se quedan.
   *[other] Gmail está desconectado. los { $count } mensajes que ya están en tu diario se quedan.
}

journal.window.sources.email.disconnected.note.none = Gmail está desconectado.

journal.window.sources.email.disconnected.rescan = cuando vuelvas a conectar, tu diario revisa tu buzón de nuevo y tú eliges qué agregar.

journal.window.sources.email.disconnected.reconnect = volver a conectar Gmail

journal.window.sources.email.provider.imap = IMAP

journal.window.sources.email.provider.imap.kind = cualquier servidor IMAP

journal.window.sources.email.connect.imap.trust.surface = una contraseña de IMAP o de aplicación suele dar acceso completo a tu buzón, incluso para enviar y eliminar correo. tu diario solo lee el correo. nunca lo envía ni lo marca como leído, mueve o elimina. tu diario se conecta directamente con tu servidor de correo. sol pbc no interviene en el inicio de sesión ni en la sincronización.

journal.window.sources.email.connect.imap.trust.bullet1 = tu diario usa comandos IMAP de solo lectura para revisar primero los encabezados en tus carpetas de correo. después lee solo los mensajes que elijas.

journal.window.sources.email.connect.imap.trust.bullet2 = omite automáticamente las carpetas de borradores, papelera y correo no deseado. guarda lo que escribiste, el mensaje al que respondiste, el texto de un mensaje que reenviaste (cada uno hasta un límite de tamaño) y los nombres de los adjuntos. también guarda lo que lee de los archivos adjuntos que elijas agregar (y los originales solo si activas esa opción).

journal.window.sources.email.connect.imap.trust.bullet3 = tu diario guarda un índice local de encabezados para que las revisiones sean rápidas. al desconectar, se detiene la sincronización y se quitan la contraseña guardada y el índice de encabezados. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.connect.imap.trust.bullet4 = si tu proveedor admite contraseñas de aplicación, crea una exclusiva para tu diario. podrás revocarla cuando quieras en la configuración de la cuenta de tu proveedor de correo.

journal.window.sources.email.connect.imap.field.email = dirección de correo electrónico

journal.window.sources.email.connect.imap.placeholder.email = you@example.com

journal.window.sources.email.connect.imap.field.password = contraseña o contraseña de aplicación

journal.window.sources.email.connect.imap.placeholder.password = ingresa tu contraseña de IMAP

journal.window.sources.email.connect.imap.field.host = servidor IMAP

journal.window.sources.email.connect.imap.placeholder.host = imap.example.com

journal.window.sources.email.connect.imap.field.port = puerto

journal.window.sources.email.connect.imap.field.tls = seguridad de la conexión

journal.window.sources.email.connect.imap.tls.implicit = TLS (puerto 993)

journal.window.sources.email.connect.imap.tls.starttls = STARTTLS (puerto 143)

journal.window.sources.email.connect.imap.advanced.summary = configuración opcional del servidor

journal.window.sources.email.connect.imap.field.username = nombre de inicio de sesión de IMAP (si es distinto del correo)

journal.window.sources.email.connect.imap.placeholder.username = déjalo en blanco para usar tu dirección de correo electrónico

journal.window.sources.email.connect.imap.field.sent = nombre de la carpeta de enviados (si no se detecta)

journal.window.sources.email.connect.imap.placeholder.sent = déjalo en blanco para detectarla automáticamente

journal.window.sources.email.connect.imap.field.aliases = otras direcciones desde las que envías correo

journal.window.sources.email.connect.imap.placeholder.aliases = direcciones de correo separadas por comas

journal.window.sources.email.connect.imap.cert.notice = este servidor IMAP local presentó un certificado en el que no se confía de forma predeterminada. compara la huella digital SHA-256 de abajo con la de tu puente local o servidor de correo antes de confiar en el certificado.

journal.window.sources.email.connect.imap.cert.fingerprint = SHA-256 del certificado: { $fingerprint }

journal.window.sources.email.connect.imap.cert.trust = confiar en este certificado local y conectar

journal.window.sources.email.error.imap.missing.email = ingresa tu dirección de correo electrónico.

journal.window.sources.email.error.imap.missing.password = ingresa tu contraseña de IMAP o de aplicación.

journal.window.sources.email.error.imap.missing.host = ingresa la dirección de tu servidor IMAP.

journal.window.sources.email.error.imap.auth = tu servidor de correo no aceptó este inicio de sesión. revisa tu dirección, tu nombre de inicio de sesión y tu contraseña o contraseña de aplicación, y vuelve a intentarlo.

journal.window.sources.email.error.app.password.required = este proveedor requiere una contraseña de aplicación para IMAP en lugar de la contraseña habitual de tu cuenta. crea una en la configuración de tu proveedor de correo y vuelve a intentarlo.

journal.window.sources.email.error.web.login.required = tu proveedor de correo te pide que inicies sesión en la web antes de permitir el acceso por IMAP. inicia sesión allí y vuelve a intentarlo.

journal.window.sources.email.error.password.expired = venció tu contraseña de correo. actualízala con tu proveedor de correo y luego ingresa la nueva contraseña aquí.

journal.window.sources.email.error.oauth.required = este servidor de correo solo acepta el inicio de sesión con OAuth y no permite contraseñas de IMAP.

journal.window.sources.email.error.imap.disabled = parece que el acceso por IMAP está desactivado para este buzón. activa IMAP en la configuración de tu proveedor de correo y vuelve a intentarlo.

journal.window.sources.email.error.rate.limited = tu servidor de correo le pidió a tu diario que reduzca el ritmo. espera unos minutos y vuelve a intentarlo.

journal.window.sources.email.error.tls.untrusted = tu servidor de correo local presentó un certificado distinto de aquel en el que confiaste. desconecta y vuelve a conectar para revisar la nueva huella digital y confirmar si confías en ella.

journal.window.sources.email.error.tls.failed = no se pudo establecer una conexión TLS segura con este servidor de correo. revisa la dirección del servidor, el puerto y la seguridad de la conexión, y vuelve a intentarlo.

journal.window.sources.email.error.imap.unreachable = no se pudo conectar con tu servidor de correo en este momento. revisa la dirección del servidor, el puerto y la conexión a internet, y vuelve a intentarlo.

journal.window.sources.email.error.sync.incomplete = las últimas sincronizaciones de correo se detuvieron antes de terminar. tu diario sigue intentando por su cuenta o puedes volver a intentarlo ahora. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.error.invalid.input = revisa lo que ingresaste y vuelve a intentarlo.

journal.window.sources.email.imap.steady.boundary1 = cuando eliminas un correo electrónico en tu servidor de correo, tu diario lo quita mientras se sincroniza tu buzón, sin pasar por la papelera de tu diario. los correos que tu diario guardó antes de la versión 2.0.120 se quedan en tu diario. para recuperar un correo quitado, restáuralo en tu servidor mientras siga ahí.
journal.window.sources.email.imap.steady.boundary.fold.body = cuando tu diario quita un correo electrónico al que respondiste, tu respuesta se queda sin el mensaje original. los archivos adjuntos que pertenecían solo al correo quitado se van con él. tu diario no puede obtener ni reintentar archivos adjuntos de los correos que guardó antes de la versión 2.0.120.

journal.window.sources.email.imap.steady.check.started = revisando si hay mensajes nuevos en tu buzón.

journal.window.sources.email.imap.runs.modal.body = { $quantity ->
    [one] esto mueve 1 mensaje de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en tu servidor de correo. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
    [many] esto mueve { $count } mensajes de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en tu servidor de correo. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
   *[other] esto mueve { $count } mensajes de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en tu servidor de correo. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
}

journal.window.sources.email.imap.attention.password.alert = tu servidor de correo dejó de aceptar esta contraseña. actualiza o crea una nueva en la configuración de tu proveedor de correo y guárdala aquí para reanudar la sincronización. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.imap.attention.password.field = contraseña nueva

journal.window.sources.email.imap.attention.password.saved = se guardó la contraseña nueva.

journal.window.sources.email.imap.disconnect.modal.title = ¿desconectar el correo?

journal.window.sources.email.imap.disconnect.modal.body = esto quita tu contraseña guardada y deja de sincronizar correo nuevo. los mensajes que ya están en tu diario se quedan. tu diario también quita su índice de encabezados y tu selección guardada, así que volver a conectar más adelante implica revisar de nuevo el buzón y elegir qué agregar.

journal.window.sources.email.imap.disconnected.note = { $quantity ->
    [one] el correo está desconectado. 1 mensaje que ya está en tu diario se queda.
    [many] el correo está desconectado. los { $count } mensajes que ya están en tu diario se quedan.
   *[other] el correo está desconectado. los { $count } mensajes que ya están en tu diario se quedan.
}

journal.window.sources.email.imap.disconnected.note.none = el correo está desconectado.

journal.window.sources.email.imap.disconnected.reconnect = volver a conectar el correo

journal.window.sources.email.row.attention.general = Gmail necesita atención para reanudar la sincronización. no se recibe nada nuevo.

journal.window.sources.email.imap.row.attention.password = tu servidor de correo dejó de aceptar esta contraseña. no se recibe nada nuevo.

journal.window.sources.email.imap.row.attention.imap = tu servidor de correo no permite el acceso mediante IMAP en este momento. no se recibe nada nuevo.

journal.window.sources.email.imap.row.attention.unreachable = no se pudo conectar con tu servidor de correo en este momento. no se recibe nada nuevo.

journal.window.sources.email.imap.row.attention.general = el correo necesita atención para reanudar la sincronización. no se recibe nada nuevo.

journal.window.sources.email.discover.action = buscar configuración

journal.window.sources.email.discover.checking = revisando…

journal.window.sources.email.discover.error = no se pudo buscar la configuración de esa dirección en este momento. puedes ingresar los datos de tu servidor IMAP abajo.

journal.window.sources.email.discover.detected = { $provider } ({ $host }:{ $port })

journal.window.sources.email.discover.manual = no se encontró una configuración automática de IMAP para { $domain }. ingresa los datos de tu servidor de correo abajo.

journal.window.sources.email.discover.gmail.notice = { $provider } usa la configuración guiada de Gmail.

journal.window.sources.email.discover.gmail.switch = usar la configuración de Gmail

journal.window.sources.email.discover.help.link = abrir la ayuda de configuración de { $provider }

journal.window.sources.email.discover.help.bridge = abrir la página de Proton Mail Bridge

journal.window.sources.email.discover.help.generic = abrir la ayuda de configuración del proveedor

journal.window.sources.email.discover.primary.username.note = en el campo de nombre de inicio de sesión de IMAP de abajo, ingresa tu dirección principal @icloud.com. evita usar la dirección de tu dominio personalizado.

journal.window.sources.email.discover.hint.icloud.app.password = crea una contraseña específica para apps en la configuración de tu cuenta de Apple, en Inicio de sesión y seguridad. luego pégala abajo.

journal.window.sources.email.discover.hint.icloud.custom.domain = los dominios personalizados de iCloud+ inician sesión en IMAP con tu dirección principal @icloud.com y una contraseña específica para apps de Apple. ingresa tu dirección principal @icloud.com en el campo de nombre de inicio de sesión de IMAP de abajo.

journal.window.sources.email.discover.hint.yahoo.app.password = crea una contraseña de aplicación en la sección de seguridad de tu cuenta de Yahoo. si Yahoo dice que las contraseñas de aplicación no están disponibles, inicia sesión en un navegador que uses habitualmente para Yahoo y vuelve a intentarlo.

journal.window.sources.email.discover.hint.aol.app.password = crea una contraseña de aplicación en la sección de seguridad de tu cuenta de AOL. si AOL dice que las contraseñas de aplicación no están disponibles, inicia sesión en un navegador que uses habitualmente para AOL y vuelve a intentarlo.

journal.window.sources.email.discover.hint.att.secure.mail.key = AT&T Mail requiere una Secure Mail Key en lugar de tu contraseña habitual. crea una en la configuración de tu perfil de AT&T y pégala abajo.

journal.window.sources.email.discover.hint.comcast.split = algunos buzones de comcast.net se quedaron en Xfinity Mail y otros pasaron a Yahoo Mail. elige el servicio en el que inicias sesión.

journal.window.sources.email.discover.hint.comcast.xfinity = activa el acceso de terceros en la configuración de Xfinity Email y luego inicia sesión con tu dirección de comcast.net completa y tu contraseña de Xfinity.

journal.window.sources.email.discover.hint.fastmail.plan = inicia sesión directamente con Fastmail abajo o usa una contraseña de aplicación de Fastmail. Fastmail Basic no incluye IMAP para terceros.

journal.window.sources.email.discover.hint.fastmail.custom = inicia sesión directamente con Fastmail abajo. si usas una contraseña de aplicación, ingresa el correo principal de tu cuenta de Fastmail en el nombre de inicio de sesión de IMAP, dentro de la configuración opcional del servidor.

journal.window.sources.email.discover.hint.zoho = para usar IMAP con Zoho Mail necesitas Mail Lite u otro buzón de pago de Zoho con IMAP activado en la configuración de Zoho. si quieres correo archivado anterior, activa "Include Archived emails" ahí. si tienes activada la autenticación en dos pasos, usa una contraseña de aplicación de Zoho.

journal.window.sources.email.discover.hint.gmx.webde = activa primero el acceso por POP3 e IMAP en la configuración de correo de tu proveedor. si usas la autenticación en dos pasos, usa una contraseña específica para aplicaciones.

journal.window.sources.email.discover.hint.mail.com = el acceso por IMAP en mail.com requiere un plan de pago de mail.com con POP3 e IMAP activados en la configuración.

journal.window.sources.email.discover.hint.proton.bridge = Proton Mail se conecta mediante Proton Mail Bridge en la computadora de tu diario (127.0.0.1:1143 con STARTTLS), lo que requiere Proton Mail de pago. pega abajo la contraseña IMAP de Bridge y confía en su certificado local. las cuentas gratuitas de Proton pueden exportar mensajes con Proton Mail Export Tool.

journal.window.sources.email.discover.hint.yandex = activa ambas opciones de IMAP en la configuración de Yandex Mail y luego crea una contraseña de aplicación. una contraseña de aplicación nueva puede tardar de 2 a 3 horas en funcionar en Yandex.

journal.window.sources.email.discover.hint.open.oauth = inicia sesión directamente abajo o escribe una contraseña de IMAP de forma manual.

journal.window.sources.email.discover.hint.optional.twofa = usa tu contraseña de correo. si está activada la autenticación en dos pasos, crea una contraseña de aplicación en la configuración de tu proveedor.

journal.window.sources.email.discover.hint.per.device = crea una contraseña de IMAP para este dispositivo en la configuración de seguridad de tu proveedor y pégala abajo.

journal.window.sources.email.discover.hint.paid.imap = el acceso mediante IMAP con este proveedor requiere un buzón de pago.

journal.window.sources.email.discover.hint.infomaniak = crea una contraseña de aplicación en la configuración de seguridad de Infomaniak y pégala abajo.

journal.window.sources.email.discover.hint.imap.toggle.app.pw = activa IMAP en la configuración de tu correo web y usa una contraseña de aplicación o un código de autorización en lugar de tu contraseña habitual.

journal.window.sources.email.discover.hint.generic.app.pw = crea una contraseña de aplicación para IMAP en la configuración de seguridad de tu proveedor de correo y pégala abajo.

journal.window.sources.email.discover.hint.titan = si se rechaza el inicio de sesión, activa las apps de correo de terceros en la configuración del correo web de Titan.

journal.window.sources.email.discover.hint.forwardemail.split = ForwardEmail ofrece reenvío de correo gratis y buzones IMAP de pago. elige el que usas.

journal.window.sources.email.discover.hint.forwardemail.paid = usa la contraseña de IMAP que se generó en la configuración de tu alias de ForwardEmail.

journal.window.sources.email.discover.forwarder = { $provider } reenvía el correo a otro buzón y no guarda mensajes por IMAP. ingresa la dirección donde recibes tu correo.

journal.window.sources.email.discover.unsupported.microsoft = Microsoft retiró las contraseñas de IMAP para los buzones de Outlook, Hotmail, Live y Microsoft 365. el inicio de sesión con Microsoft todavía no está disponible aquí.

journal.window.sources.email.discover.unsupported.spectrum = el servidor IMAP de Spectrum usa una configuración TLS anterior que tu diario rechaza por seguridad. este buzón no se puede conectar directamente.

journal.window.sources.email.discover.unsupported.rogers = Rogers dejó de ofrecer contraseñas de aplicación a apps IMAP de terceros. este buzón no se puede conectar por IMAP.

journal.window.sources.email.discover.unsupported.tuta = Tuta no ofrece acceso por IMAP. puedes exportar mensajes desde la app de escritorio de Tuta.

journal.window.sources.email.discover.unsupported.hey = HEY no ofrece acceso por IMAP, así que este buzón no se puede conectar directamente.

journal.window.sources.email.discover.unsupported.rediffmail = los buzones gratuitos de Rediffmail no incluyen acceso por IMAP. si tienes Rediffmail Pro, ingresa la configuración de tu servidor abajo.

journal.window.sources.email.oauth.scope.disclosure = el permiso de inicio de sesión de { $provider } abarca leer, enviar y administrar correo. tu diario solo lee el correo. nunca lo envía ni lo marca como leído, mueve o elimina. tu diario se conecta directamente con { $provider }. ni el correo ni los tokens de inicio de sesión pasan por sol pbc.

journal.window.sources.email.oauth.signin = iniciar sesión con { $provider }

journal.window.sources.email.oauth.signin.starting = abriendo inicio de sesión…

journal.window.sources.email.oauth.or.password = o conéctate abajo con una contraseña de aplicación o una contraseña.

journal.window.sources.email.oauth.waiting = termina de iniciar sesión con { $provider } en tu navegador y vuelve aquí.

journal.window.sources.email.oauth.open.again = volver a abrir la página de inicio de sesión

journal.window.sources.email.oauth.cancel = cancelar inicio de sesión

journal.window.sources.email.oauth.paste.summary = ¿no volviste a esta página? pega la dirección del inicio de sesión

journal.window.sources.email.oauth.paste.label = dirección del inicio de sesión de tu navegador

journal.window.sources.email.oauth.paste.placeholder = http://127.0.0.1:... o app.solstone:/callback?...

journal.window.sources.email.oauth.paste.submit = terminar el inicio de sesión

journal.window.sources.email.oauth.error.denied = se canceló el inicio de sesión en tu proveedor de correo.

journal.window.sources.email.oauth.error.expired = venció ese intento de iniciar sesión. vuelve a intentar iniciar sesión.

journal.window.sources.email.oauth.error.callback = esa dirección no coincide con este intento de iniciar sesión. copia la dirección completa de tu navegador y vuelve a intentarlo.

journal.window.sources.email.oauth.error.exchange = no se pudo terminar de iniciar sesión con tu proveedor de correo. vuelve a intentarlo.

journal.window.sources.email.oauth.error.unavailable = no se pudo iniciar la sesión con este proveedor de correo en este momento. vuelve a intentarlo.

journal.window.sources.email.oauth.error.imap = se inició sesión, pero tu diario no pudo conectarse por IMAP. revisa que IMAP esté activado en tu proveedor de correo y vuelve a intentarlo.

journal.window.sources.email.oauth.attention.alert = necesitas renovar tu acceso al correo. vuelve a iniciar sesión para reanudar la sincronización. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.oauth.attention.signin = volver a iniciar sesión

journal.window.sources.email.oauth.disconnect.modal.body = esto quita tu acceso guardado y deja de sincronizar correo nuevo. los mensajes que ya están en tu diario se quedan. tu diario también quita su índice de encabezados y tu selección guardada, así que volver a conectar más adelante implica revisar de nuevo el buzón y elegir qué agregar.

journal.window.sources.email.imap.row.attention.oauth = necesitas renovar tu acceso al correo. no se recibe nada nuevo.

journal.window.sources.source.or.date.unit.label.photos = fotos

journal.window.sources.photos.title = fotos

journal.window.sources.photos.devices.multi = { $devices }

journal.window.sources.photos.row.ready = activa fotos en la app de solstone en un iphone, ipad o mac para examinar tu fototeca.

journal.window.sources.photos.row.ready.device = activa fotos en la app de solstone en tu { $device_kind } para examinar tu fototeca.

journal.window.sources.photos.row.scanning = examinando tu fototeca: { $checked } de { $total } elementos revisados. todavía no se trajo ninguna foto de tu fototeca.

journal.window.sources.photos.row.scanning.empty = examinando tu fototeca. todavía no se trajo ninguna foto de tu fototeca.

journal.window.sources.photos.row.scan.paused = la revisión se pausó en { $checked } de { $total } elementos. vuelve a abrir la app de solstone en { $device } para examinar tu fototeca de nuevo.

journal.window.sources.photos.row.scan.paused.nodevice = la revisión se pausó en { $checked } de { $total } elementos. vuelve a abrir la app de solstone para examinar tu fototeca de nuevo.

journal.window.sources.photos.row.scan.done = { $quantity ->
    [one] revisión completa. hay 1 foto del último año disponible. elige qué fotos agregar.
    [many] revisión completa. hay { $count } fotos del último año disponibles. elige qué fotos agregar.
   *[other] revisión completa. hay { $count } fotos del último año disponibles. elige qué fotos agregar.
}

journal.window.sources.photos.row.scan.done.generic = revisión completa. elige qué fotos agregar.

journal.window.sources.photos.row.bringing.in = { $quantity ->
    [one] { $done } de 1 foto revisada
    [many] { $done } de { $total } fotos revisadas
   *[other] { $done } de { $total } fotos revisadas
}

journal.window.sources.photos.row.follow.status = seguir los días anteriores en la página de estado

journal.window.sources.photos.row.paused.backfill = { $quantity ->
    [one] en pausa. { $done } de 1 foto revisada. no se están recibiendo más fotos.
    [many] en pausa. { $done } de { $total } fotos revisadas. no se están recibiendo más fotos.
   *[other] en pausa. { $done } de { $total } fotos revisadas. no se están recibiendo más fotos.
}

journal.window.sources.photos.row.paused.steady = en pausa. no entran fotos de tu fototeca.

journal.window.sources.photos.row.in.journal = { $quantity ->
    [one] 1 foto en tu diario
    [many] { $count } fotos en tu diario
   *[other] { $count } fotos en tu diario
}

journal.window.sources.photos.row.last.scan = última revisión: { $when }

journal.window.sources.photos.row.left.out.summary = { $count } sin agregar

journal.window.sources.photos.row.left.out.note = no se guarda el contenido de las fotos que quedaron fuera.

journal.window.sources.photos.row.attention.access = el acceso a fotos en { $device } está limitado o desactivado. no entra nada nuevo desde ahí.

journal.window.sources.photos.row.attention.access.nodevice = el acceso a fotos está limitado o desactivado en uno de tus dispositivos. no entra nada nuevo desde ahí.

journal.window.sources.photos.row.attention.album = tu diario no pudo confirmar qué fotos tomaste, así que se detuvo la sincronización de fotos. busca una actualización de solstone.

journal.window.sources.photos.row.off.stay = { $quantity ->
    [one] desactivada. 1 foto que ya está en tu diario se queda.
    [many] desactivada. las { $count } fotos que ya están en tu diario se quedan.
   *[other] desactivada. las { $count } fotos que ya están en tu diario se quedan.
}

journal.window.sources.photos.row.off.none = desactivada.

journal.window.sources.photos.row.open = abrir fotos

journal.window.sources.photos.row.choose = elegir qué fotos agregar

journal.window.sources.photos.row.manage = administrar fotos

journal.window.sources.photos.ready.lede = activa fotos en la app de solstone en un iphone, ipad o mac para examinar tu fototeca. no se reciben fotos de tu fototeca hasta que vuelvas aquí y elijas hasta qué fecha retroceder.

journal.window.sources.photos.ready.lede.device = activa fotos en la app de solstone en tu { $device_kind } para examinar tu fototeca. no se reciben fotos de tu fototeca hasta que vuelvas aquí y elijas hasta qué fecha retroceder.

journal.window.sources.photos.ready.note = los originales se quedan en tu fototeca y las fotos ocultas nunca se leen.

journal.window.sources.photos.unavailable.lede = fotos no está activada en este diario.

journal.window.sources.photos.scan.heading = examinando tu fototeca

journal.window.sources.photos.scan.progress = { $checked } de { $total } elementos revisados en { $device }

journal.window.sources.photos.scan.progress.nodevice = { $checked } de { $total } elementos revisados

journal.window.sources.photos.scan.progress.empty = examinando tu fototeca en { $device }

journal.window.sources.photos.scan.progress.empty.nodevice = examinando tu fototeca

journal.window.sources.photos.scan.stat.checked = elementos revisados

journal.window.sources.photos.scan.stat.brought = fotos agregadas hasta ahora

journal.window.sources.photos.scan.stat.brought.zero = 0 (solo detalles)

journal.window.sources.photos.scan.stat.earliest = elemento más antiguo revisado hasta ahora

journal.window.sources.photos.scan.note = las fotos ocultas nunca se leen. puedes salir de esta página mientras se hace la revisión. no entra ninguna foto de tu fototeca hasta que vuelvas y elijas.

journal.window.sources.photos.scan.paused = la revisión se pausó en { $checked } de { $total } elementos. vuelve a abrir la app de solstone en { $device } para examinar tu fototeca de nuevo.

journal.window.sources.photos.scan.paused.nodevice = la revisión se pausó en { $checked } de { $total } elementos. vuelve a abrir la app de solstone para examinar tu fototeca de nuevo.

journal.window.sources.photos.choose.heading = elegir qué fotos agregar

journal.window.sources.photos.choose.summary = se revisaron { $total } elementos de { $device } hasta { $earliest }. no se reciben fotos hasta que elijas.

journal.window.sources.photos.choose.summary.noearliest = se revisaron { $total } elementos de { $device }. no se reciben fotos hasta que elijas.

journal.window.sources.photos.choose.summary.nodevice = se revisaron { $total } elementos hasta { $earliest }. no se reciben fotos hasta que elijas.

journal.window.sources.photos.choose.summary.bare = revisión completa. no se reciben fotos hasta que elijas.

journal.window.sources.photos.choose.rules = tu diario elige las fotos que tomaste, las que marcaste (por ejemplo, como favoritas o al editarlas o agregarlas a tus propios álbumes) y, si activaste las sugerencias de fotos de perfil, las que otras personas tomaron cerca de tus momentos y donde aparecen personas que tu diario reconoce de reuniones. los originales se quedan en tu fototeca. tu diario solo pide copias pequeñas del período que elijas.

journal.window.sources.photos.choose.range.count = { $quantity ->
    [one] 1 foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

journal.window.sources.photos.choose.range.none.count = 0 fotos anteriores

journal.window.sources.photos.choose.range.helper = una vez que empieces, las fotos nuevas que coincidan se agregan al abrir la app de solstone. puedes ampliar el período más adelante.

journal.window.sources.photos.estimate.photos = { $quantity ->
    [one] 1 foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

journal.window.sources.photos.estimate.more.photos = { $quantity ->
    [one] 1 foto más
    [many] { $count } fotos más
   *[other] { $count } fotos más
}

journal.window.sources.photos.estimate.zero.photos = 0 fotos anteriores

journal.window.sources.photos.estimate.zero.days = 0 días pasados

journal.window.sources.photos.estimate.zero.thoughts = 0 pensamientos para ponerse al día

journal.window.sources.photos.estimate.gloss1 = cada foto se describe una vez para que puedas buscarla.

journal.window.sources.photos.estimate.gloss2.before = los días anteriores se procesan del más reciente al más antiguo, después de los días recientes. puedes pausar o reanudar el historial anterior cuando quieras en

journal.window.sources.photos.estimate.gloss2.link = estado

journal.window.sources.photos.estimate.gloss2.after = .

journal.window.sources.photos.estimate.no.thinking = todavía no se configuró el razonamiento. puedes agregar tus fotos ahora y quedarán en espera de una descripción.

journal.window.sources.photos.leftout.choose.summary = { $quantity ->
    [one] 1 elemento quedó fuera en { $range }
    [many] { $count } elementos quedaron fuera en { $range }
   *[other] { $count } elementos quedaron fuera en { $range }
}

journal.window.sources.photos.leftout.choose.summary.all = { $quantity ->
    [one] 1 elemento quedó fuera en toda tu fototeca
    [many] { $count } elementos quedaron fuera en toda tu fototeca
   *[other] { $count } elementos quedaron fuera en toda tu fototeca
}

journal.window.sources.photos.leftout.none.summary = qué queda fuera automáticamente

journal.window.sources.photos.leftout.none.body.faces = se omiten automáticamente los videos, las capturas de pantalla, las fotos casi duplicadas, las tomas adicionales en momentos con muchas fotos y las imágenes guardadas o compartidas que no marcaste y en las que no aparecen personas que tu diario reconoce de reuniones cerca de tus momentos.

journal.window.sources.photos.leftout.none.body.nofaces = se omiten automáticamente los videos, las capturas de pantalla, las fotos casi duplicadas, las tomas adicionales en momentos con muchas fotos y las imágenes guardadas o compartidas que no marcaste.

journal.window.sources.photos.leftout.none.footer = las fotos ocultas nunca se leen. no se guarda el contenido de las fotos que quedaron fuera.

journal.window.sources.photos.leftout.note.choose.faces = imágenes guardadas y compartidas: imágenes que guardaste o que alguien compartió y que no marcaste (una vez que empieces, se revisan las tomadas cerca de tus momentos. solo se guardan si muestran a personas que tu diario reconoce de reuniones). capturas de pantalla: tienen su propia fuente. las fotos ocultas nunca se leen. no se guarda el contenido de las fotos que quedaron fuera.

journal.window.sources.photos.leftout.note.choose.nofaces = imágenes guardadas y compartidas: imágenes que guardaste o que alguien compartió y que no marcaste. capturas de pantalla: tienen su propia fuente. las fotos ocultas nunca se leen. no se guarda el contenido de las fotos que quedaron fuera.

journal.window.sources.photos.leftout.steady.summary = { $quantity ->
    [one] 1 elemento quedó fuera
    [many] { $count } elementos quedaron fuera
   *[other] { $count } elementos quedaron fuera
}

journal.window.sources.photos.leftout.note.steady.faces = imágenes guardadas y compartidas: imágenes que guardaste o que alguien compartió, que no marcaste y que no muestran a personas que tu diario reconoce de reuniones cerca de tus momentos. capturas de pantalla: tienen su propia fuente. descartadas como ruido: tomas borrosas, accidentales o en blanco que quedaron fuera al describirlas. no se guarda el contenido de las fotos que quedaron fuera. las fotos ocultas nunca se leen.

journal.window.sources.photos.leftout.note.steady.nofaces = imágenes guardadas y compartidas: imágenes que guardaste o que alguien compartió y que no marcaste. capturas de pantalla: tienen su propia fuente. descartadas como ruido: tomas borrosas, accidentales o en blanco que quedaron fuera al describirlas. no se guarda el contenido de las fotos que quedaron fuera. las fotos ocultas nunca se leen.

journal.window.sources.photos.reason.near.duplicates = fotos casi duplicadas

journal.window.sources.photos.reason.videos = videos

journal.window.sources.photos.reason.saved.shared = imágenes guardadas y compartidas

journal.window.sources.photos.reason.busy.moments = tomas adicionales en momentos con muchas fotos

journal.window.sources.photos.reason.screenshots = capturas de pantalla

journal.window.sources.photos.reason.noise = descartadas como ruido

journal.window.sources.photos.choose.confirm = { $quantity ->
    [one] agregar 1 foto
    [many] agregar { $count } fotos
   *[other] agregar { $count } fotos
}

journal.window.sources.photos.action.turn.off = desactivar fotos

journal.window.sources.photos.action.pause = pausar

journal.window.sources.photos.action.resume = reanudar

journal.window.sources.photos.action.widen = ampliar período

journal.window.sources.photos.bringing.heading = agregando las fotos que elegiste

journal.window.sources.photos.bringing.progress = { $quantity ->
    [one] { $done } de 1 foto revisada de { $device }.
    [many] { $done } de { $total } fotos revisadas de { $device }.
   *[other] { $done } de { $total } fotos revisadas de { $device }.
}

journal.window.sources.photos.bringing.progress.nodevice = { $quantity ->
    [one] { $done } de 1 foto revisada.
    [many] { $done } de { $total } fotos revisadas.
   *[other] { $done } de { $total } fotos revisadas.
}

journal.window.sources.photos.bringing.honesty = las fotos llegan a tu diario mientras la app de solstone está abierta, así que los grupos grandes llegan a medida que abres la app.

journal.window.sources.photos.bringing.offline = { $quantity ->
    [one] en espera de que { $device } se vuelva a conectar. 1 foto sigue en espera ahí.
    [many] en espera de que { $device } se vuelva a conectar. { $waiting } fotos siguen en espera ahí.
   *[other] en espera de que { $device } se vuelva a conectar. { $waiting } fotos siguen en espera ahí.
}

journal.window.sources.photos.bringing.offline.nodevice = { $quantity ->
    [one] en espera de que tu dispositivo se vuelva a conectar. 1 foto sigue en espera ahí.
    [many] en espera de que tu dispositivo se vuelva a conectar. { $waiting } fotos siguen en espera ahí.
   *[other] en espera de que tu dispositivo se vuelva a conectar. { $waiting } fotos siguen en espera ahí.
}

journal.window.sources.photos.bringing.icloud = { $quantity ->
    [one] 1 foto en espera de descargarse de iCloud en { $device }.
    [many] { $count } fotos en espera de descargarse de iCloud en { $device }.
   *[other] { $count } fotos en espera de descargarse de iCloud en { $device }.
}

journal.window.sources.photos.bringing.icloud.nodevice = { $quantity ->
    [one] 1 foto en espera de descargarse de iCloud.
    [many] { $count } fotos en espera de descargarse de iCloud.
   *[other] { $count } fotos en espera de descargarse de iCloud.
}

journal.window.sources.photos.bringing.pause.caption = al pausar, el diario deja de pedirle fotos a { $device } hasta que reanudes. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.bringing.pause.caption.nodevice = al pausar, tu diario deja de pedir fotos a tus dispositivos hasta que reanudes. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.bringing.status.active = los días anteriores se procesan después de los días recientes.

journal.window.sources.photos.bringing.status.active.link = seguir o pausar el historial anterior en la página de estado

journal.window.sources.photos.bringing.status.paused = el procesamiento del historial anterior está en pausa en la página de estado. las fotos de { $device } tomadas hoy se siguen describiendo; las fotos anteriores esperan hasta que se reanude.

journal.window.sources.photos.bringing.status.paused.nodevice = el procesamiento del historial anterior está en pausa en la página de estado. las fotos tomadas hoy se siguen describiendo; las fotos anteriores esperan hasta que se reanude.

journal.window.sources.photos.bringing.status.paused.link = abrir estado

journal.window.sources.photos.paused.heading = sincronización de fotos en pausa

journal.window.sources.photos.paused.backfill = { $quantity ->
    [one] en pausa. { $done } de 1 foto revisada. no se reciben más fotos hasta que reanudes.
    [many] en pausa. { $done } de { $total } fotos revisadas. no se reciben más fotos hasta que reanudes.
   *[other] en pausa. { $done } de { $total } fotos revisadas. no se reciben más fotos hasta que reanudes.
}

journal.window.sources.photos.paused.steady = no entran fotos de tu fototeca mientras está en pausa. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.fact.in.journal = en tu diario

journal.window.sources.photos.fact.in.journal.value = { $quantity ->
    [one] 1 foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

journal.window.sources.photos.fact.range = período

journal.window.sources.photos.fact.range.since = desde el { $start } hasta hoy

journal.window.sources.photos.fact.range.today = desde que empezaste

journal.window.sources.photos.fact.device = dispositivo

journal.window.sources.photos.fact.devices = dispositivos

journal.window.sources.photos.fact.last.added = última foto agregada

journal.window.sources.photos.fact.last.scan = última revisión de la fototeca

journal.window.sources.photos.fact.trashed = fotos que moviste a la papelera

journal.window.sources.photos.widen.heading = ampliar el período hacia atrás

journal.window.sources.photos.widen.intro = retrocede más en el tiempo en tu fototeca. las fotos que ya están en tu diario no se vuelven a agregar.

journal.window.sources.photos.widen.delta = { $quantity ->
    [one] +1 foto más
    [many] +{ $count } fotos más
   *[other] +{ $count } fotos más
}

journal.window.sources.photos.widen.total = { $count } en total

journal.window.sources.photos.widen.estimate.heading = qué se procesará con el período adicional

journal.window.sources.photos.widen.estimate.gloss = cada foto se describe una vez para que puedas buscarla. los días anteriores se procesan del más reciente al más antiguo, después de los días recientes.

journal.window.sources.photos.widen.confirm = { $quantity ->
    [one] agregar 1 foto más
    [many] agregar { $count } fotos más
   *[other] agregar { $count } fotos más
}

journal.window.sources.photos.picker.heading = fotos en tu diario

journal.window.sources.photos.picker.intro = selecciona una o más fotos para moverlas a la papelera de tu diario. también puedes eliminar cualquier foto desde su día en la vista recuerdos.

journal.window.sources.photos.picker.month.label = mes

journal.window.sources.photos.picker.month.all = todos los meses

journal.window.sources.photos.picker.bar.empty = selecciona las fotos que quieres mover a la papelera.

journal.window.sources.photos.picker.bar.selected = seleccionadas: { $count }

journal.window.sources.photos.picker.bar.clear = limpiar

journal.window.sources.photos.picker.bar.move = { $quantity ->
    [one] mover 1 foto a la papelera
    [many] mover { $count } fotos a la papelera
   *[other] mover { $count } fotos a la papelera
}

journal.window.sources.photos.picker.open.day = abrir día

journal.window.sources.photos.picker.select.aria = seleccionar foto del { $when }

journal.window.sources.photos.picker.empty = no hay fotos en este mes.

journal.window.sources.photos.picker.load.more = cargar más

journal.window.sources.photos.trash.modal.title = { $quantity ->
    [one] ¿mover 1 foto a la papelera?
    [many] ¿mover { $count } fotos a la papelera?
   *[other] ¿mover { $count } fotos a la papelera?
}

journal.window.sources.photos.trash.modal.body = { $quantity ->
        [one] sale de tu diario ahora y queda en la papelera hasta que se borre. puedes recuperarla hasta entonces. nada cambia en tu fototeca.
        [many] salen de tu diario ahora y quedan en la papelera hasta que se borren. puedes recuperarlas hasta entonces. nada cambia en tu fototeca.
        *[other] salen de tu diario ahora y quedan en la papelera hasta que se borren. puedes recuperarlas hasta entonces. nada cambia en tu fototeca.
    }

journal.window.sources.photos.trash.modal.confirm = mover a la papelera

journal.window.sources.photos.trash.receipt = { $quantity ->
    [one] se movió 1 foto a la papelera.
    [many] se movieron { $count } fotos a la papelera.
   *[other] se movieron { $count } fotos a la papelera.
}

journal.window.sources.photos.trash.receipt.open = abrir la papelera

journal.window.sources.photos.turnoff.modal.title = ¿desactivar fotos?

journal.window.sources.photos.turnoff.modal.body = esto detiene la sincronización desde { $device } y quita los detalles examinados de la fototeca (horas, lugares y recuentos de las fotos que quedaron fuera). las fotos que ya están en tu diario se quedan y nada cambia en tu fototeca.

journal.window.sources.photos.turnoff.modal.body.nodevice = esto detiene la sincronización de fotos y quita los detalles examinados de la fototeca (horas, lugares y recuentos de las fotos que quedaron fuera). las fotos que ya están en tu diario se quedan y nada cambia en tu fototeca.

journal.window.sources.photos.off.note.stay = { $quantity ->
    [one] fotos está desactivada y se quitaron los detalles examinados de la fototeca. 1 foto que ya está en tu diario se queda.
    [many] fotos está desactivada y se quitaron los detalles examinados de la fototeca. las { $count } fotos que ya están en tu diario se quedan.
   *[other] fotos está desactivada y se quitaron los detalles examinados de la fototeca. las { $count } fotos que ya están en tu diario se quedan.
}

journal.window.sources.photos.off.note.none = fotos está desactivada y se quitaron los detalles examinados de la fototeca.

journal.window.sources.photos.off.reentry = para volver a activarla, abre fotos en la app de solstone en { $device }.

journal.window.sources.photos.off.reentry.nodevice = para volver a activarla, abre fotos en la app de solstone en un iphone, ipad o mac.

journal.window.sources.photos.attention.access = el acceso a fotos en { $device } está limitado o desactivado, así que no entran fotos nuevas desde ahí. permite el acceso completo en Configuración en { $device }. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.attention.access.nodevice = el acceso a fotos está limitado o desactivado en uno de tus dispositivos, así que no entran fotos nuevas desde ahí. permite el acceso a fotos para la app de solstone en la configuración de ese dispositivo. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.attention.restricted = el acceso a fotos en { $device } está desactivado por una restricción del dispositivo, así que no entran fotos nuevas desde ahí. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.attention.restricted.nodevice = el acceso a fotos en uno de tus dispositivos está desactivado por una restricción del dispositivo, así que no entran fotos nuevas desde ahí. las fotos que ya están en tu diario se quedan.

journal.window.sources.photos.attention.album = tu diario no pudo confirmar qué fotos tomaste en { $device }, así que se detuvo la sincronización para evitar que falten fotos. busca una actualización de solstone.

journal.window.sources.photos.attention.album.nodevice = tu diario no pudo confirmar qué fotos tomaste, así que se detuvo la sincronización para evitar que falten fotos. busca una actualización de solstone.

journal.window.sources.photos.error.load = esto no se cargó.

journal.window.sources.photos.error.action = no se completó la acción. vuelve a intentarlo.

journal.window.sources.photos.row.scanning.rescan = examinando tu fototeca: { $checked } de { $total } elementos revisados.

journal.window.sources.photos.row.scanning.rescan.empty = examinando tu fototeca.

journal.window.sources.photos.scan.note.rescan = las fotos ocultas nunca se leen. puedes salir de esta página mientras se hace la revisión.

journal.window.sources.photos.scan.paused.empty = la revisión se pausó. vuelve a abrir la app de solstone en { $device } para examinar tu fototeca de nuevo.

journal.window.sources.photos.scan.paused.empty.nodevice = la revisión se pausó. vuelve a abrir la app de solstone para examinar tu fototeca de nuevo.

journal.window.settings.visible.text.export = exportación

journal.window.settings.visible.text.take.a.portable.copy.of.your.journal = llévate una copia portátil de tu diario o muévelo a otra computadora

journal.window.settings.visible.text.want.a.copy.before.trimming.original.media = ¿quieres una copia antes de quitar contenido multimedia original?

journal.window.settings.link.label.open.export = abrir exportación

journal.window.settings.maintenance.time.label = hora del mantenimiento diario

journal.window.settings.maintenance.time.zone = usa la zona horaria de tu diario.

journal.window.settings.maintenance.time.invalid = elige una hora y un minuto.

journal.window.sources.source.or.date.unit.label.folders = carpetas

journal.window.sources.folders.heading = carpetas

journal.window.sources.folders.lede = cada carpeta se configura en la app de solstone de su dispositivo.

journal.window.sources.folders.items = { $quantity ->
    [one] 1 elemento
    [many] { $count } elementos
   *[other] { $count } elementos
}

journal.window.sources.folders.segments = { $quantity ->
    [one] 1 segmento
    [many] { $count } segmentos
   *[other] { $count } segmentos
}

journal.window.sources.folders.backfill.link = agregando archivos anteriores · seguir en la página de estado

journal.window.sources.folders.attention = abre la app de solstone en { $device } para solucionar el problema con esta carpeta.

journal.window.sources.folders.kind.notes = notas

journal.window.sources.folders.kind.documents = documentos

journal.window.sources.folders.kind.transcripts = transcripciones

journal.window.sources.folders.kind.screenshots = capturas de pantalla

journal.window.sources.folders.kind.photos = fotos

journal.window.sources.folders.kind.other = otros archivos

journal.window.settings.clues.section.desc = las facetas mantienen separadas las distintas partes de tu vida. tu diario coloca los momentos de cada día en tus facetas activas con la descripción de cada faceta y hasta 20 nombres como pistas.

journal.window.settings.clues.tab.your.facets = tus facetas

journal.window.settings.clues.tab.telling.apart = distinguir facetas

journal.window.settings.clues.tab.clues = pistas

journal.window.settings.clues.overview.heading = cómo distingue tu diario tus facetas

journal.window.settings.clues.overview.intro = al colocar momentos en las facetas, tu diario lee la descripción de cada faceta activa y hasta 20 nombres que pertenecen principalmente a esa faceta. los nombres repartidos entre facetas sin una principal quedan fuera, para que las herramientas y personas compartidas no lleven momentos a la faceta equivocada.

journal.window.settings.clues.rules.trigger = cómo elige tu diario estas 20 pistas

journal.window.settings.clues.rules.single = solo en una faceta activa: siempre puede servir de pista, incluso si todavía no tiene notas.

journal.window.settings.clues.rules.multi = en más de una faceta activa: solo aparece en la faceta que tiene más de la mitad de sus notas guardadas en todas tus facetas activas. los empates y los nombres compartidos que todavía no tienen notas quedan fuera de las pistas de todas las facetas.

journal.window.settings.clues.rules.order = orden: primero la mayor cantidad de notas guardadas en esa faceta, luego la nota más reciente y después el nombre. solo se muestran los primeros 20. el resto solo se cuenta.

journal.window.settings.clues.rules.excluded = nunca aparecen tu propio nombre, los nombres ocultos, los nombres que dejaste fuera de una faceta ni las facetas silenciadas. las facetas silenciadas tampoco cuentan para los totales de notas compartidas.

journal.window.settings.clues.rules.actions = mover un nombre o dejarlo fuera: moverlo lleva sus notas de esta faceta a la que elijas y lo deja fuera de esta. dejarlo fuera lo quita de esta faceta y de sus pistas sin eliminar su historial e impide que tu diario vuelva a agregarlo aquí por sí solo.

journal.window.settings.clues.rules.mute = ¿ya no quieres usar una faceta para días nuevos? silenciarla conserva su historial, impide que se le agreguen momentos nuevos y evita que sus notas dejen fuera nombres compartidos en tus otras facetas activas.

journal.window.settings.clues.card.meta.listed.waiting = { $listed } de { $cap } pistas en uso · { $waiting } fuera del límite

journal.window.settings.clues.card.meta.listed = { $quantity ->
    [one] 1 de { $cap } pistas
    [many] { $listed } de { $cap } pistas
   *[other] { $listed } de { $cap } pistas
}

journal.window.settings.clues.card.meta.none.shared = 0 de { $cap } pistas · compartidos: { $shared }

journal.window.settings.clues.card.meta.empty = todavía no hay nombres

journal.window.settings.clues.card.shift.added = ahora aparecen { $count } más

journal.window.settings.clues.card.edit.desc = editar descripción

journal.window.settings.clues.card.add.desc = agregar descripción

journal.window.settings.clues.card.manage = revisar pistas

journal.window.settings.clues.appearance.bridge.listed = { $quantity ->
    [one] tu diario lee esta descripción y 1 nombre de esta faceta como pista al colocar momentos.
    [many] tu diario lee esta descripción y { $count } nombres de esta faceta como pistas al colocar momentos.
   *[other] tu diario lee esta descripción y { $count } nombres de esta faceta como pistas al colocar momentos.
}

journal.window.settings.clues.appearance.bridge.review = revisar pistas

journal.window.settings.clues.appearance.bridge.shared = { $quantity ->
    [one] todavía no se usa ningún nombre de esta faceta como pista porque su nombre compartido no tiene aquí más de la mitad de sus notas entre las facetas activas.
    [many] todavía no se usa ningún nombre de esta faceta como pista porque sus nombres compartidos no tienen aquí más de la mitad de sus notas entre las facetas activas.
   *[other] todavía no se usa ningún nombre de esta faceta como pista porque sus nombres compartidos no tienen aquí más de la mitad de sus notas entre las facetas activas.
}

journal.window.settings.clues.appearance.bridge.why = ver por qué

journal.window.settings.clues.appearance.bridge.empty = todavía no hay nombres asociados a esta faceta.

journal.window.settings.clues.appearance.bridge.add = agregar pistas

journal.window.settings.clues.detail.heading = pistas

journal.window.settings.clues.detail.intro = al colocar momentos en facetas, tu diario lee la descripción de esta faceta y hasta 20 nombres de abajo. agrega los nombres que correspondan a { $facet_name }, mueve los que estén mal ubicados a su faceta o deja fuera lo que no pertenezca aquí.

journal.window.settings.clues.detail.desc.label = descripción que se lee con estas pistas

journal.window.settings.clues.detail.desc.edit = editar

journal.window.settings.clues.detail.desc.empty = no hay descripción. agrega una para ayudar a tu diario a distinguir "{ $facet_name }" de tus otras facetas.

journal.window.settings.clues.list.heading = nombres que sirven de pistas

journal.window.settings.clues.list.sub = cuando aparecen en tu día, ayudan a colocar momentos en { $facet_name }.

journal.window.settings.clues.list.count = { $listed } de { $cap }

journal.window.settings.clues.filter.placeholder = filtrar nombres en { $facet_name }

journal.window.settings.clues.add.button = + agregar nombre

journal.window.settings.clues.select.button = seleccionar

journal.window.settings.clues.add.placeholder = busca nombres existentes o escribe uno nuevo

journal.window.settings.clues.add.create = agregar "{ $name }" a { $facet_name }

journal.window.settings.clues.add.in.other.notes = { $quantity ->
    [one] { $name } está actualmente en { $other_facet } (1 nota).
    [many] { $name } está actualmente en { $other_facet } ({ $count } notas).
   *[other] { $name } está actualmente en { $other_facet } ({ $count } notas).
}

journal.window.settings.clues.add.in.other.plain = { $name } está actualmente en { $other_facet }.

journal.window.settings.clues.add.move.here = mover aquí

journal.window.settings.clues.add.also.add = agregar también a { $facet_name }

journal.window.settings.clues.add.already.here = ya está en { $facet_name }

journal.window.settings.clues.add.kept.out.here = está fuera de { $facet_name }

journal.window.settings.clues.add.add.back = volver a agregar

journal.window.settings.clues.add.hint = un nombre que solo pertenece a { $facet_name } puede servir de pista de inmediato, incluso si todavía no tiene notas.

journal.window.settings.clues.add.type.label = tipo

journal.window.settings.clues.row.only.here.notes = { $quantity ->
    [one] solo aquí · 1 nota
    [many] solo aquí · { $count } notas
   *[other] solo aquí · { $count } notas
}

journal.window.settings.clues.row.only.here.none = solo aquí · todavía no hay notas

journal.window.settings.clues.row.majority.notes = { $quantity ->
    [one] { $here } de 1 nota aquí
    [many] { $here } de { $total } notas aquí
   *[other] { $here } de { $total } notas aquí
}

journal.window.settings.clues.row.see.split = ver distribución

journal.window.settings.clues.row.hide.split = ocultar distribución

journal.window.settings.clues.row.move = mover

journal.window.settings.clues.row.keep.out = dejar fuera

journal.window.settings.clues.waiting.summary = { $quantity ->
    [one] y 1 nombre más en espera después del n.º { $cap }
    [many] y { $count } nombres más en espera después del n.º { $cap }
   *[other] y { $count } nombres más en espera después del n.º { $cap }
}

journal.window.settings.clues.waiting.next = siguientes si liberas espacio arriba: { $names }

journal.window.settings.clues.waiting.note = tu diario solo lee como pistas los primeros { $cap } nombres. si mueves o dejas fuera los que no correspondan aquí, evitas que suban a los primeros { $cap } cuando ordenes la lista.

journal.window.settings.clues.shared.summary = { $quantity ->
    [one] 1 nombre en { $facet_name } que no se usa como pista aquí
    [many] { $count } nombres en { $facet_name } que no se usan como pistas aquí
   *[other] { $count } nombres en { $facet_name } que no se usan como pistas aquí
}

journal.window.settings.clues.shared.listed.in = { $quantity ->
    [one] pista para { $other_facet } ({ $other_notes } de 1 nota allá · { $here } aquí)
    [many] pista para { $other_facet } ({ $other_notes } de { $total } notas allá · { $here } aquí)
   *[other] pista para { $other_facet } ({ $other_notes } de { $total } notas allá · { $here } aquí)
}

journal.window.settings.clues.shared.waiting.in = { $quantity ->
    [one] en espera después del n.º { $cap } en { $other_facet } ({ $other_notes } de 1 nota allá · { $here } aquí)
    [many] en espera después del n.º { $cap } en { $other_facet } ({ $other_notes } de { $total } notas allá · { $here } aquí)
   *[other] en espera después del n.º { $cap } en { $other_facet } ({ $other_notes } de { $total } notas allá · { $here } aquí)
}

journal.window.settings.clues.shared.tied = compartido entre { $facets } · no se usa como pista en ninguna

journal.window.settings.clues.shared.none = compartido con { $facets } · todavía no hay notas

journal.window.settings.clues.shared.open = abrir { $other_facet }

journal.window.settings.clues.owner.footnote = tu nombre nunca aparece aquí porque no ayuda a distinguir una faceta de otra.

journal.window.settings.clues.select.all = seleccionar todo lo visible

journal.window.settings.clues.select.count = { $quantity ->
    [one] 1 nombre seleccionado
    [many] { $count } nombres seleccionados
   *[other] { $count } nombres seleccionados
}

journal.window.settings.clues.select.move = mover a…

journal.window.settings.clues.select.keep.out = dejar fuera

journal.window.settings.clues.select.done = listo

journal.window.settings.clues.move.heading.one = mover { $entity_name } a otra faceta

journal.window.settings.clues.move.heading.many = mover { $count } nombres a otra faceta

journal.window.settings.clues.move.dest.label = mover de { $from_facet } a

journal.window.settings.clues.move.effect.one.notes = { $quantity ->
        [one] mueve { $entity_name }, con 1 nota de { $from_facet }, a { $to_facet }, y deja el nombre fuera de { $from_facet } de ahora en adelante.
        [many] mueve { $entity_name }, con { $count } de notas de { $from_facet }, a { $to_facet }, y deja el nombre fuera de { $from_facet } de ahora en adelante.
        *[other] mueve { $entity_name }, con { $count } notas de { $from_facet }, a { $to_facet }, y deja el nombre fuera de { $from_facet } de ahora en adelante.
    }

journal.window.settings.clues.move.effect.one.none = mueve { $entity_name } a { $to_facet } y deja el nombre fuera de { $from_facet } de ahora en adelante.

journal.window.settings.clues.move.effect.many.notes = { $quantity ->
    [one] mueve { $entities } nombres y su nota de { $from_facet } a { $to_facet } y los deja fuera de { $from_facet } de ahora en adelante.
    [many] mueve { $entities } nombres y sus { $notes } notas de { $from_facet } a { $to_facet } y los deja fuera de { $from_facet } de ahora en adelante.
   *[other] mueve { $entities } nombres y sus { $notes } notas de { $from_facet } a { $to_facet } y los deja fuera de { $from_facet } de ahora en adelante.
}

journal.window.settings.clues.move.effect.many.none = mueve { $entities } nombres a { $to_facet } y los deja fuera de { $from_facet } de ahora en adelante.

journal.window.settings.clues.move.submit = mover a { $to_facet }

journal.window.settings.clues.keepout.heading.one = ¿dejar a { $entity_name } fuera de { $facet_name }?

journal.window.settings.clues.keepout.heading.many = ¿dejar { $count } nombres fuera de { $facet_name }?

journal.window.settings.clues.keepout.body.one.notes = { $quantity ->
        [one] { $entity_name } se queda en tu diario, y tu diario no volverá a agregar el nombre a { $facet_name } por sí solo. 1 nota de { $facet_name } sobre este nombre no aparecerá en { $facet_name } ni en sus pistas, y seguirá guardada si vuelves a agregar el nombre más adelante.
        [many] { $entity_name } se queda en tu diario, y tu diario no volverá a agregar el nombre a { $facet_name } por sí solo. { $count } de notas de { $facet_name } sobre este nombre no aparecerán en { $facet_name } ni en sus pistas, y seguirán guardadas si vuelves a agregar el nombre más adelante.
        *[other] { $entity_name } se queda en tu diario, y tu diario no volverá a agregar el nombre a { $facet_name } por sí solo. { $count } notas de { $facet_name } sobre este nombre no aparecerán en { $facet_name } ni en sus pistas, y seguirán guardadas si vuelves a agregar el nombre más adelante.
    }

journal.window.settings.clues.keepout.body.one.none = { $entity_name } se queda en tu diario, y tu diario no volverá a agregar el nombre a { $facet_name } por sí solo. puedes volver a agregar el nombre cuando quieras desde la página de la entidad.

journal.window.settings.clues.keepout.body.many.notes = { $quantity ->
    [one] los nombres se quedan en tu diario, que no los volverá a agregar a { $facet_name } por sí solo. su nota de { $facet_name } no aparecerá en { $facet_name } ni en sus pistas. seguirá guardada si vuelves a agregar los nombres más adelante.
    [many] los nombres se quedan en tu diario, que no los volverá a agregar a { $facet_name } por sí solo. sus { $notes } notas de { $facet_name } no aparecerán en { $facet_name } ni en sus pistas. seguirán guardadas si vuelves a agregar los nombres más adelante.
   *[other] los nombres se quedan en tu diario, que no los volverá a agregar a { $facet_name } por sí solo. sus { $notes } notas de { $facet_name } no aparecerán en { $facet_name } ni en sus pistas. seguirán guardadas si vuelves a agregar los nombres más adelante.
}

journal.window.settings.clues.keepout.body.many.none = los nombres se quedan en tu diario, que no los volverá a agregar a { $facet_name } por sí solo. puedes volver a agregar cualquier nombre más adelante desde su página de entidad.

journal.window.settings.clues.keepout.rescue.prompt = ¿quieres guardar esas notas en otra faceta?

journal.window.settings.clues.keepout.rescue.button = mover notas a otra faceta

journal.window.settings.clues.keepout.submit = dejar fuera de { $facet_name }

journal.window.settings.clues.ripple.heading = qué cambia en tus pistas

journal.window.settings.clues.ripple.leaves = fuera de las primeras { $cap } pistas de { $facet_name }: { $names }

journal.window.settings.clues.ripple.moves.up = ahora entre las primeras { $cap } pistas de { $facet_name }: { $names }

journal.window.settings.clues.ripple.enters.one = entra entre las primeras { $cap } pistas de { $other_facet }: { $name } ({ $reason })

journal.window.settings.clues.ripple.enters.many = entran entre las primeras { $cap } pistas de { $other_facet }: { $names }

journal.window.settings.clues.ripple.waiting = en la lista de espera de { $other_facet } (después del n.º { $cap }): { $names }

journal.window.settings.clues.ripple.reason.majority = { $other_facet } tendrá { $other_notes } de las { $remaining_total } notas de este nombre en las facetas activas restantes

journal.window.settings.clues.ripple.reason.only.note = { $other_facet } tendrá la única nota de este nombre entre las facetas activas restantes

journal.window.settings.clues.ripple.reason.only.facet = { $other_facet } será la única faceta activa restante de este nombre

journal.window.settings.clues.ripple.hint.one = si el nombre no pertenece a { $other_facet }, puedes revisar { $other_facet } justo después.

journal.window.settings.clues.ripple.hint.many = si alguno de estos nombres no pertenece a { $other_facet }, puedes revisar { $other_facet } justo después.

journal.window.settings.clues.ripple.none = las primeras { $cap } pistas de cada faceta se quedan como están.

journal.window.settings.clues.banner.moved.one = se movió { $entity_name } a { $to_facet } y el nombre quedó fuera de { $from_facet }.

journal.window.settings.clues.banner.moved.many = se movieron { $count } nombres a { $to_facet } y quedaron fuera de { $from_facet }.

journal.window.settings.clues.banner.kept.out.one = { $entity_name } quedó fuera de { $facet_name }.

journal.window.settings.clues.banner.kept.out.many = { $count } nombres quedaron fuera de { $facet_name }.

journal.window.settings.clues.banner.moved.up = { $quantity ->
    [one] 1 nombre subió a los primeros { $cap }.
    [many] { $count } nombres subieron a los primeros { $cap }.
   *[other] { $count } nombres subieron a los primeros { $cap }.
}

journal.window.settings.clues.banner.neighbor = { $quantity ->
    [one] 1 nombre aparece ahora entre las pistas de { $other_facet }.
    [many] { $count } nombres aparecen ahora entre las pistas de { $other_facet }.
   *[other] { $count } nombres aparecen ahora entre las pistas de { $other_facet }.
}

journal.window.settings.clues.banner.review = revisar { $facet_name }

journal.window.settings.clues.banner.partial = actualizados: { $done } de { $total } en { $facet_name }. sin cambiar: { $failed }. lo que no se pudo cambiar sigue seleccionado para que puedas volver a intentarlo.

journal.window.settings.clues.banner.added = se agregó { $entity_name } a { $facet_name }.

journal.window.settings.clues.banner.dismiss = descartar

journal.window.settings.clues.state.single.facet = ahora solo tienes una faceta activa. si agregas otra, tu diario leerá la descripción de cada una y hasta 20 nombres como pistas para distinguirlas.

journal.window.settings.clues.state.shared.only = todavía no se usan nombres como pistas aquí. los nombres compartidos en { $facet_name } no tienen aquí más de la mitad de sus notas entre las facetas activas. agrega un nombre exclusivo de { $facet_name } o trae de otras facetas los que correspondan aquí.

journal.window.settings.clues.state.empty = todavía no hay nombres en { $facet_name }. agrega arriba personas, proyectos o herramientas clave para orientar esta faceta desde ahora, o deja que tu diario los agregue a medida que aparezcan en tus días.

journal.window.settings.clues.state.muted = { $facet_name } está silenciada. tu diario no coloca momentos nuevos en las facetas silenciadas ni cuenta sus notas al elegir pistas para otras facetas. deja de silenciarla arriba para volver a activarla.

journal.window.settings.clues.state.loading = leyendo los nombres que tu diario usa como pistas…

journal.window.settings.clues.state.error.heading = no se pudieron cargar las pistas

journal.window.settings.clues.state.error.body = no se pudo cargar la lista de pistas de tu diario. vuelve a intentarlo.

journal.window.settings.clues.state.retry = reintentar

journal.window.settings.clues.state.no.match = ningún nombre coincide con "{ $query }".

journal.window.settings.config.detail.processing.unload.when.idle.boolean = unload_when_idle de procesamiento debe tener un valor booleano

journal.window.settings.config.detail.processing.pause.on.battery.boolean = pause_on_battery de procesamiento debe tener un valor booleano

journal.window.network.local.network.paired.change.note = puedes cambiar el acceso a la red local en la computadora donde funciona tu diario.

journal.window.network.local.network.paired.closed.note = los dispositivos pueden vincularse por tu red privada cuando está activada. para vincular directamente, abre el acceso a la red local en la computadora donde funciona tu diario.

journal.window.network.pair.local.network.closed.paired.body = tu diario está cerrado a los dispositivos de tu red. abre el acceso a la red local en la computadora donde funciona tu diario para vincular dispositivos en el mismo wifi o VPN, o configura el servidor de retransmisión que { $company } opera para vincular desde cualquier lugar.

journal.window.settings.visible.text.parakeet.cpp.fetches.speech.model = { $slot1 } viene con el diario. antes de poder ejecutarse, tu diario descarga el modelo de habla ({ $slot2 }) desde { $slot3 } en la caché de proveedores de este diario. consulta { $slot4 }. instálalo con

journal.window.sources.photos.transfer.received = copias que tu diario recibió para las fechas elegidas

journal.window.sources.photos.transfer.pending = en espera de la decisión de tu diario

journal.window.sources.photos.transfer.kept = total de fotos conservadas de esta fuente

journal.window.settings.pin.boundary = este bloqueo no agrega cifrado. lo que compartes sigue entrando en tu diario. los dispositivos vinculados siguen sincronizándose y los agentes conectados siguen funcionando.

journal.window.settings.pin.change = cambiar PIN

journal.window.settings.pin.changetitle = cambiar el PIN del diario

journal.window.settings.pin.choose = elige un PIN usando solo dígitos.

journal.window.settings.pin.confirm = vuelve a ingresar el nuevo PIN

journal.window.settings.pin.conflict = tu configuración de bloqueo cambió. revísala y vuelve a intentarlo.

journal.window.settings.pin.current = PIN actual

journal.window.settings.pin.deviceon = el PIN está activado. en esta app, tu panel usa el desbloqueo del dispositivo en su lugar.

journal.window.settings.pin.deviceonly = el PIN está desactivado. tu panel usa el desbloqueo del dispositivo en esta app. en navegadores y otras apps, se abre sin PIN.

journal.window.settings.pin.devicesettings = abrir configuración de desbloqueo del dispositivo

journal.window.settings.pin.digits = ingresa un PIN usando solo dígitos.

journal.window.settings.pin.disable = desactivar PIN

journal.window.settings.pin.disableinfo = tus recuerdos se quedan en tu diario. el panel se abrirá sin PIN en todos los dispositivos.

journal.window.settings.pin.disabletitle = ¿desactivar el PIN del diario?

journal.window.settings.pin.failed = no se pudo guardar este cambio. vuelve a intentarlo.

journal.window.settings.pin.fifteen = después de 15 minutos

journal.window.settings.pin.five = después de 5 minutos

journal.window.settings.pin.group = acceso

journal.window.settings.pin.loaderror = no se pudo leer la configuración de bloqueo del panel. vuelve a intentarlo.

journal.window.settings.pin.mismatch = esos dos PIN no coinciden. vuelve a intentarlo.

journal.window.settings.pin.new = PIN nuevo

journal.window.settings.pin.off = el PIN está desactivado. tu panel se abre sin PIN.

journal.window.settings.pin.oldtab = si un panel estaba abierto antes de la actualización que agregó los PIN, recárgalo una vez en ese dispositivo.

journal.window.settings.pin.on = el PIN está activado. tu panel pide un PIN en navegadores y apps.

journal.window.settings.pin.one = después de 1 minuto

journal.window.settings.pin.purpose = un PIN dificulta que alguien que use tu dispositivo desbloqueado abra tu panel.

journal.window.settings.pin.save = guardar PIN nuevo

journal.window.settings.pin.savetime = guardar tiempo de bloqueo

journal.window.settings.pin.set = configurar un PIN

journal.window.settings.pin.settitle = configurar un PIN del diario

journal.window.settings.pin.time = volver a bloquear

journal.window.settings.pin.timedesc = ingresa tu PIN actual para mantener el panel abierto más tiempo.

journal.window.settings.pin.timetitle = cambiar tiempo de bloqueo

journal.window.settings.pin.timing = el temporizador corre cuando sales del panel o dejas de usarlo. con "de inmediato", se bloquea al salir o después de un minuto sin actividad aquí.

journal.window.settings.pin.title = bloqueo del panel

journal.window.settings.pin.turnon = activar PIN

journal.window.settings.pin.wait = { $seconds ->
        [one] demasiados intentos incorrectos. espera 1 segundo y vuelve a intentarlo.
        [many] demasiados intentos incorrectos. espera { $seconds } de segundos y vuelve a intentarlo.
       *[other] demasiados intentos incorrectos. espera { $seconds } segundos y vuelve a intentarlo.
    }

journal.window.settings.pin.wrong = ese no era tu PIN actual.

journal.window.settings.pin.zero = de inmediato

journal.window.sources.folders.browse.link = explorar elementos

journal.window.sources.devices.heading = dispositivos

journal.window.sources.devices.kind.label = { $kind ->
        [mac] mac
        [iphone] iphone
        [ipad] ipad
        [phone] teléfono
        [tablet] tableta
        [computer] computadora
        [watch] reloj
       *[other] dispositivo
    }

journal.window.sources.devices.lede = cada dispositivo muestra solo las fuentes que compartió. cambia lo que comparte en la app de solstone de ese dispositivo.

journal.window.sources.devices.scope.by.kind = { $kind ->
        [mac] cambia lo que se comparte en la app de solstone en tu mac.
        [iphone] cambia lo que se comparte en la app de solstone en tu iphone.
        [ipad] cambia lo que se comparte en la app de solstone en tu ipad.
        [phone] cambia lo que se comparte en la app de solstone en tu teléfono.
        [tablet] cambia lo que se comparte en la app de solstone en tu tableta.
        [computer] cambia lo que se comparte en la app de solstone en tu computadora.
        [watch] cambia lo que se comparte en la app de solstone en tu reloj.
       *[other] cambia lo que se comparte en la app de solstone en ese dispositivo.
    }

journal.window.sources.devices.scope.generic = cambia lo que se comparte en la app de solstone en ese dispositivo.

journal.window.sources.waiting.heading = en espera de tu acción

journal.window.sources.waiting.heading.active = en curso

journal.window.sources.waiting.heading.check = importaciones

journal.window.sources.waiting.lede = sincronizaciones que necesitan atención, importaciones en espera de revisión y subidas en curso.

journal.window.sources.waiting.count = {
        $quantity ->
            [one] 1 elemento
            [many] { $count } de elementos
           *[other] { $count } elementos
    }

journal.window.sources.waiting.load.failed = no se pudieron revisar las importaciones pendientes en este momento.

journal.window.sources.waiting.retry = reintentar

journal.window.sources.waiting.repair.title = { $source } necesita atención

journal.window.sources.waiting.repair.expiring = la clave de { $source } vence pronto

journal.window.sources.waiting.staged.title = importación de { $source } en espera de revisión

journal.window.sources.waiting.staged.title.generic = importación en espera de revisión

journal.window.sources.waiting.staged.action = revisar importación

journal.window.sources.waiting.upload.sending = subiendo { $name }

journal.window.sources.waiting.upload.paused = subida en pausa: { $name }

journal.window.sources.waiting.upload.checking = revisando { $name }

journal.window.sources.waiting.upload.progress = { $sent } de { $total }

journal.window.sources.waiting.upload.from = desde tu { $device }

journal.window.sources.waiting.upload.from.browser = desde un navegador

journal.window.sources.waiting.upload.leave = puedes salir de esta página

journal.window.sources.waiting.upload.action = abrir importaciones

journal.window.sources.syncs.lede = conexiones que traen elementos a tu diario.

journal.window.sources.syncs.action.connect = conectar

journal.window.sources.syncs.action.manage = administrar

journal.window.sources.syncs.action.reconnect = reconectar

journal.window.sources.syncs.action.fix = corregir

journal.window.sources.syncs.action.new.key = usar una clave nueva

journal.window.sources.syncs.action.sign.in.again = volver a iniciar sesión

journal.window.sources.syncs.action.open = abrir { $source }

journal.window.sources.granola.row.ready = conéctate con una clave de API personal de { $granola } para traer reuniones a tu diario.

journal.window.sources.granola.row.off = {
        $quantity ->
            [one] desconectado. 1 reunión que ya está en tu diario se conserva.
            [many] desconectado. { $count } de reuniones que ya están en tu diario se conservan.
           *[other] desconectado. { $count } reuniones que ya están en tu diario se conservan.
    }

journal.window.sources.granola.load.failed = no se pudo cargar el estado de { $granola }. vuelve a intentarlo.

journal.window.sources.granola.disconnect.modal.title = ¿desconectar { $granola }?

journal.window.sources.granola.disconnect.modal.body = esto quita tu clave de API de { $granola } y detiene las revisiones futuras. las reuniones que ya están en tu diario se conservan.

journal.window.sources.plaud.row.ready = inicia sesión con { $plaud } para traer grabaciones a tu diario.

journal.window.sources.plaud.row.off = {
        $quantity ->
            [one] desconectado. 1 grabación que ya está en tu diario se conserva.
            [many] desconectado. { $count } de grabaciones que ya están en tu diario se conservan.
           *[other] desconectado. { $count } grabaciones que ya están en tu diario se conservan.
    }

journal.window.sources.plaud.load.failed = no se pudo cargar el estado de { $plaud }. vuelve a intentarlo.

journal.window.sources.plaud.settings.load.failed = no se pudieron cargar las preferencias de sincronización. vuelve a intentarlo antes de cambiar estas opciones.

journal.window.sources.plaud.toggle.saved = guardado.

journal.window.sources.plaud.toggle.failed = no se pudo guardar ese cambio. vuelve a intentarlo.

journal.window.sources.plaud.disconnect.modal.title = ¿desconectar { $plaud }?

journal.window.sources.plaud.disconnect.modal.body = esto borra de tu diario tu acceso a { $plaud } y detiene las revisiones futuras. las grabaciones que ya están en tu diario se conservan.

journal.window.sources.garmin.row.ready = conéctate con una clave de API personal de { $garmin } para traer entrenamientos, sueño y datos del cuerpo a tu diario.

journal.window.sources.garmin.row.off = {
        $quantity ->
            [one] desconectado. 1 día de datos de { $garmin } que ya está en tu diario se conserva.
            [many] desconectado. { $count } de días de datos de { $garmin } que ya están en tu diario se conservan.
           *[other] desconectado. { $count } días de datos de { $garmin } que ya están en tu diario se conservan.
    }

journal.window.sources.garmin.row.off.none = desconectado.

journal.window.sources.garmin.load.failed = no se pudo cargar el estado de { $garmin }. vuelve a intentarlo.

journal.window.sources.garmin.expires.note = si ingresas la fecha que elegiste en { $garmin_connect }, tu diario muestra un aviso aquí una semana antes. si no, igual muestra uno en las 24 horas previas.

journal.window.sources.garmin.runs.preview.failed = no se pudo cargar lo que agregó esta ejecución de sincronización. vuelve a intentarlo.

journal.window.sources.garmin.disconnect.modal.title = ¿desconectar { $garmin }?

journal.window.sources.garmin.disconnect.modal.body = esto quita tu clave de { $garmin } y detiene la llegada de datos nuevos. todo lo que ya está en tu diario se conserva.

journal.window.sources.catalog.category.popular = populares

journal.window.sources.catalog.category.journals = diarios

journal.window.sources.catalog.category.ai.chats = chats de IA

journal.window.sources.catalog.category.notes = notas

journal.window.sources.catalog.category.fitness = entrenamientos y cuerpo

journal.window.sources.catalog.category.blogs = blogs

journal.window.sources.catalog.category.calendar.audio = calendario y audio

journal.window.sources.catalog.category.all = todo

journal.window.sources.catalog.sync.email.desc = mensajes enviados que eliges de tu buzón

journal.window.sources.catalog.sync.photos.desc = fotos que tu diario elige de tu fototeca

journal.window.sources.catalog.sync.granola.desc = notas de reuniones y transcripciones de Granola

journal.window.sources.catalog.sync.plaud.desc = grabaciones de voz de Plaud

journal.window.sources.catalog.sync.garmin.desc = entrenamientos, sueño y mediciones corporales de Garmin

journal.window.sources.catalog.sync.status.connected = conectado

journal.window.sources.catalog.sync.status.setting.up = configurando

journal.window.sources.catalog.sync.status.paused = en pausa

journal.window.sources.catalog.sync.status.attention = necesita reconectar

journal.window.sources.catalog.sync.status.attention.check = necesita atención

journal.window.sources.catalog.sync.status.attention.expiring = la clave vence pronto

journal.window.sources.catalog.sync.status.disconnected = desconectado

journal.window.sources.catalog.sync.status.off = desactivado

journal.window.sources.catalog.sync.status.available = sin conectar

journal.window.sources.catalog.device.safari.name = Safari

journal.window.sources.catalog.device.audio.desc = audio del micrófono, más sonido de computadora en windows (incluido con pantalla en linux)

journal.window.sources.catalog.device.screen.desc = fotogramas de pantalla y apps activas en computadora (sonido de computadora en mac; sonido en linux); compartir pantalla en móvil

journal.window.sources.catalog.device.location.desc = lugares que visitas

journal.window.sources.catalog.device.calendar.desc = eventos de calendario de tu dispositivo

journal.window.sources.catalog.device.camera.desc = fotos periódicas de tu cámara trasera

journal.window.sources.catalog.device.safari.desc = páginas de sitios que eliges en Safari

journal.window.sources.catalog.device.watch.desc = grabaciones de voz de tu reloj

journal.window.sources.catalog.device.terminal.desc = sesiones de tmux

journal.window.sources.catalog.device.browsers.desc = páginas de sitios que eliges con la extensión de solstone

journal.window.sources.catalog.device.obsidian.desc = notas de tu bóveda de Obsidian

journal.window.sources.catalog.device.screenshots.desc = capturas de pantalla de tu dispositivo

journal.window.sources.catalog.device.folders.desc = archivos de carpetas que eliges

journal.window.sources.catalog.scope.all.apps = la app de solstone en todos los dispositivos

journal.window.sources.catalog.scope.mobile = la app de solstone en iphone, ipad y android

journal.window.sources.catalog.scope.android = la app de solstone en android

journal.window.sources.catalog.scope.ios = la app de solstone en iphone y ipad

journal.window.sources.catalog.scope.iphone.android = la app de solstone en iphone y android

journal.window.sources.catalog.scope.mac.linux = la app de solstone en mac y linux

journal.window.sources.catalog.scope.desktop = la app de solstone en mac, windows y linux

journal.window.sources.discovery.heading = agregar a tu diario

journal.window.sources.discovery.lede = conecta una sincronización del diario, suelta un archivo o explora importadores de una sola vez.

journal.window.sources.discovery.search.aria = buscar fuentes para agregar

journal.window.sources.discovery.drop.title = suelta un archivo o pega texto

journal.window.sources.discovery.drop.desc = Day One, Google Takeout, ChatGPT, PDF, audio o imágenes.

journal.window.sources.discovery.drop.action = soltar un archivo

journal.window.sources.discovery.group.syncs = sincronizaciones del diario

journal.window.sources.discovery.group.importers = importadores de una sola vez

journal.window.sources.discovery.group.devices = en tus dispositivos

journal.window.sources.discovery.group.devices.note = actívalas en la app de solstone de cada dispositivo o en la extensión de solstone para navegadores de escritorio.

journal.window.sources.discovery.importers.show.all = ver todos los importadores ({ $count })

journal.window.sources.discovery.importers.show.fewer = mostrar importadores populares

journal.window.sources.discovery.device.active = usado en { $devices }

journal.window.sources.discovery.empty = nada coincide con "{ $query }".

journal.window.sources.discovery.reset = mostrar todo

journal.window.sources.discovery.fallback.import = importar archivos de otras apps

journal.window.sources.discovery.load.failed = no se pudo cargar todo el catálogo de fuentes en este momento.

journal.window.sources.oura.name = Oura

journal.window.sources.oura.description = conecta tu cuenta de Oura a tu diario.

journal.window.sources.oura.register = registra tu propia app en Oura. agrega ambas direcciones de abajo como URI de redirección.

journal.window.sources.oura.manual = usar la dirección del navegador en su lugar

journal.window.sources.oura.portal = abrir el portal para desarrolladores de Oura

journal.window.sources.oura.client = ID de cliente

journal.window.sources.oura.secret = secreto de cliente

journal.window.sources.oura.connect = iniciar sesión con Oura

journal.window.sources.oura.waiting = termina de iniciar sesión con Oura en tu navegador.

journal.window.sources.oura.paste = después de conceder acceso, copia toda la dirección del navegador y pégala aquí. puede que la página diga que no se puede abrir.

journal.window.sources.oura.open = abrir Oura en tu navegador

journal.window.sources.oura.invalid = esa dirección no coincide con este inicio de sesión. copia toda la dirección de tu navegador y vuelve a intentarlo.

journal.window.sources.oura.busy = hay otro inicio de sesión de Oura abierto. termínalo o vuelve a intentarlo en cinco minutos.

journal.window.sources.oura.port = la app no pudo abrir el puerto 8765 para iniciar sesión en Oura. vuelve a intentarlo.

journal.window.sources.oura.expired = este inicio de sesión terminó. vuelve a iniciar sesión para empezar de nuevo.

journal.window.sources.oura.declined = Oura no completó el inicio de sesión. vuelve a intentarlo.

journal.window.sources.oura.failed = tu diario no pudo conectar con Oura. revisa los detalles de tu app y vuelve a intentarlo.

journal.window.sources.oura.load = tu diario no pudo leer tu conexión con Oura.

journal.window.sources.oura.disconnect = ¿desconectar Oura? tu diario olvidará su inicio de sesión y los detalles de la app. los datos que ya están en tu diario se conservan.


journal.window.settings.transcribe.language.name.te = telugu

journal.window.settings.transcribe.language.name.zh.hans = mandarín (chino simplificado)

journal.window.settings.transcribe.language.name.hi = hindi

journal.window.settings.transcribe.language.name.th = tailandés

journal.window.settings.transcribe.language.name.my = birmano

journal.window.settings.transcribe.language.name.id = indonesio
journal.window.settings.transcribe.language.name.ja = japonés

journal.window.settings.transcribe.language.name.mr = maratí

journal.window.settings.transcribe.language.name.vi = vietnamita
journal.window.settings.transcribe.language.name.ko = coreano

journal.window.settings.transcribe.backend.description.local.multilingual = se ejecuta en la computadora de tu diario. un idioma que tiene un paquete de habla lo usa. Parakeet transcribe los demás idiomas europeos y puede encargarse cuando el paquete de un idioma europeo no está listo.

journal.window.settings.field.label.spoken.language = idioma hablado

journal.window.settings.spoken.language.option.follow = { $language } (seguir el idioma de tu diario)

journal.window.settings.spoken.language.option.saved.unavailable = { $language } (no disponible)

journal.window.settings.spoken.language.help = se aplica a las grabaciones conforme llegan a tu diario, incluidas las grabaciones de otros dispositivos o importaciones. las transcripciones terminadas conservan su idioma actual, al igual que la mayoría de las grabaciones en espera de un paquete de habla. esto le indica a la transcripción qué idioma esperar y mantiene las palabras tal como se escuchan, sin traducirlas. si mezclas inglés con un idioma europeo que no tiene paquete de habla, como el sueco, elige ese idioma: el modelo de habla Parakeet transcribe ambos. la tarjeta de abajo indica si el idioma que elegiste usa un paquete de habla.

journal.window.settings.spoken.language.profile.link = los textos y resúmenes usan { $link_start }el idioma de tu diario en perfil{ $link_end }.

journal.window.settings.spoken.language.saved = guardado. las grabaciones nuevas que lleguen a tu diario usarán este idioma.

journal.window.settings.spoken.language.saved.follow = guardado. las grabaciones nuevas que lleguen a tu diario seguirán el idioma de tu diario.

journal.window.settings.spoken.readiness.ready = listo en la computadora de tu diario.

journal.window.settings.spoken.readiness.ready.shared = listo en la computadora de tu diario. se usan los archivos de habla que ya están instalados ahí, sin descarga adicional.

journal.window.settings.spoken.readiness.ready.update.failed = listo en la computadora de tu diario (usando los archivos de habla en { $language } instalados). una actualización no pudo terminar; vuelve a intentarlo más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.ready.baseline.local = listo en la computadora de tu diario. no hace falta descargar ningún idioma adicional.

journal.window.settings.spoken.readiness.ready.baseline.confidential = listo en el procesamiento confidencial. no hace falta descargar ningún idioma adicional.

journal.window.settings.spoken.readiness.auto.model.only = la computadora de tu diario descargará alrededor de { $model_size } de archivos del modelo de habla en { $language } más el auxiliar local de habla para las grabaciones en espera o nuevas configuradas en { $language }. no se descarga nada en los otros dispositivos desde los que ves tu diario, y no hace falta dejar esta página abierta.

journal.window.settings.spoken.readiness.auto.total = la computadora de tu diario descargará alrededor de { $total_size } de archivos de habla en { $language } para las grabaciones en espera o nuevas configuradas en { $language }. no se descarga nada en los otros dispositivos desde los que ves tu diario, y no hace falta dejar esta página abierta.

journal.window.settings.spoken.readiness.auto.zero.extra = { $language } comparte archivos del modelo de habla que ya están en la computadora de tu diario, así que no hace falta descargar ningún modelo adicional.

journal.window.settings.spoken.readiness.manual = las descargas automáticas de paquetes de habla están desactivadas para tu diario. las grabaciones configuradas en { $language } esperarán hasta que instales { $language } más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.downloading = descargando archivos de habla en { $language } en la computadora de tu diario ({ $received } de { $total }).

journal.window.settings.spoken.readiness.downloading.received.only = descargando archivos de habla en { $language } en la computadora de tu diario ({ $received } descargados).

journal.window.settings.spoken.readiness.downloading.preparing = preparando archivos de habla en { $language } en la computadora de tu diario.

journal.window.settings.spoken.readiness.verifying = revisando archivos de habla en { $language } en la computadora de tu diario.

journal.window.settings.spoken.readiness.offline = la descarga de { $language } está en pausa porque la computadora de tu diario no pudo conectar con updates.solstone.app ({ $saved } guardados). volverá a intentarlo automáticamente.

journal.window.settings.spoken.readiness.offline.zero.saved = la descarga de { $language } está en pausa porque la computadora de tu diario no pudo conectar con updates.solstone.app. volverá a intentarlo automáticamente.

journal.window.settings.spoken.readiness.metered = la computadora de tu diario está en una conexión de uso medido, así que las descargas automáticas están en pausa. descargará los archivos de habla en { $language } en una red sin uso medido para las grabaciones en espera o nuevas configuradas en { $language }, o puedes iniciar la descarga más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.suppressed = los archivos de habla en { $language } se desactivaron para este diario. cambiar el idioma hablado no los instalará. para volver a activar { $language }, instálalo más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.low.disk = la computadora de tu diario necesita alrededor de { $required } libres para instalar los archivos de habla en { $language } ({ $free } libres en este momento). libera espacio en esa computadora y luego vuelve a intentarlo más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.failed = no se pudieron preparar los archivos de habla en { $language } en la computadora de tu diario. vuelve a intentarlo más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.hosted.unavailable.can.local = el procesamiento confidencial no transcribe { $language }. las grabaciones configuradas en { $language } esperarán en tu diario y no se enviarán fuera. para transcribirlas en la computadora de tu diario, desactiva "transcribir el audio en el servicio" en la vista de razonamiento.

journal.window.settings.spoken.readiness.hosted.unavailable.no.local = el procesamiento confidencial no transcribe { $language }. las grabaciones configuradas en { $language } esperarán en tu diario y no se enviarán fuera.

journal.window.settings.spoken.readiness.target.unsupported = la computadora de tu diario no puede transcribir { $language } de forma local. tu selección guardada se mantiene intacta y las grabaciones configuradas en { $language } esperarán.

journal.window.settings.spoken.readiness.unsupported.language = la transcripción en { $language } no está disponible en esta versión. tu selección guardada se mantiene intacta y las grabaciones configuradas en { $language } esperarán.

journal.window.settings.spoken.readiness.unsupported.language.follow.dark = la transcripción en { $language } no está disponible en esta versión, así que las transcripciones del habla en { $language } no se van a poder leer.

journal.window.settings.spoken.readiness.lane.disabled = la transcripción de voz no está activa en este momento. las grabaciones configuradas en { $language } esperarán hasta que la transcripción de voz esté activa.

journal.window.settings.spoken.readiness.unknown = no se pudo comprobar si los archivos de habla en { $language } están listos en la computadora de tu diario en este momento.

journal.window.settings.spoken.readiness.waiting.count = { $count ->
    [one] 1 grabación está esperando la transcripción en { $language }.
    [many] { $count } grabaciones están esperando la transcripción en { $language }.
   *[other] { $count } grabaciones están esperando la transcripción en { $language }.
}

journal.window.settings.spoken.readiness.view.status = ver estado del diario

journal.window.settings.spoken.readiness.open.thinking = abrir razonamiento

journal.window.settings.speech.packs.heading = paquetes de habla

journal.window.settings.speech.packs.intro = los paquetes de habla convierten las grabaciones en texto en la computadora de tu diario. los archivos de los paquetes se quedan ahí, y tus preferencias de descarga viajan con tu diario.

journal.window.settings.speech.packs.policy.auto.label = descargar paquetes de habla automáticamente

journal.window.settings.speech.packs.policy.auto.help = cuando esta opción está activada, la computadora de tu diario descarga un paquete de habla cuando tu diario lo necesita. cuando está desactivada, instalas los paquetes aquí por tu cuenta. hasta que lo hagas, Parakeet transcribe los idiomas europeos (sus propios archivos se descargan primero si no están ahí) y las grabaciones en otros idiomas esperan. los paquetes instalados siguen funcionando sin conexión.

journal.window.settings.speech.packs.policy.auto.paused.active = las descargas automáticas están desactivadas. la descarga automática activa se pausó con { $saved } guardados.

journal.window.settings.speech.packs.policy.auto.paused.active.zero.saved = las descargas automáticas están desactivadas. la descarga automática activa se pausó.

journal.window.settings.speech.packs.metered.active = se detectó una conexión de uso medido en la computadora de tu diario. las descargas automáticas están en pausa hasta que se conecte a una red sin uso medido.

journal.window.settings.speech.packs.metered.unknown = la computadora de tu diario no puede saber si su conexión es de uso medido. desactiva las descargas automáticas si esa conexión tiene límite de datos.

journal.window.settings.speech.packs.state.not.installed.auto.model.only = sin instalar · se descarga automáticamente cuando hace falta (alrededor de { $model_size } de archivos del modelo + auxiliar de habla)

journal.window.settings.speech.packs.state.not.installed.auto.total = sin instalar · se descarga automáticamente cuando hace falta (alrededor de { $total_size })

journal.window.settings.speech.packs.state.not.installed.auto.zero.extra = sin instalar · se usan los archivos de habla que ya están en la computadora de tu diario cuando hace falta (sin descarga adicional)

journal.window.settings.speech.packs.state.not.installed.manual.model.only = sin instalar · alrededor de { $model_size } de archivos del modelo + auxiliar de habla

journal.window.settings.speech.packs.state.not.installed.manual.total = sin instalar · alrededor de { $total_size }

journal.window.settings.speech.packs.state.not.installed.manual.zero.extra = sin instalar · se usan los archivos de habla que ya están en la computadora de tu diario (sin descarga adicional)

journal.window.settings.speech.packs.state.downloading = descargando · { $received } de { $total }

journal.window.settings.speech.packs.state.downloading.received.only = descargando · { $received } descargados

journal.window.settings.speech.packs.state.downloading.preparing = preparando archivos…

journal.window.settings.speech.packs.state.verifying = revisando archivos…

journal.window.settings.speech.packs.state.offline = en pausa · no se pudo conectar con updates.solstone.app ({ $saved } guardados; reintentando automáticamente)

journal.window.settings.speech.packs.state.offline.zero.saved = en pausa · no se pudo conectar con updates.solstone.app (reintentando automáticamente)

journal.window.settings.speech.packs.state.metered.model.only = en pausa · conexión de uso medido (alrededor de { $model_size } de archivos del modelo + auxiliar de habla)

journal.window.settings.speech.packs.state.metered.total = en pausa · conexión de uso medido (alrededor de { $total_size })

journal.window.settings.speech.packs.state.metered.zero.extra = en pausa · conexión de uso medido (no hace falta descarga adicional)

journal.window.settings.speech.packs.state.suppressed = desactivado para este diario · no se descargará automáticamente

journal.window.settings.speech.packs.state.installed = instalado · { $disk_used } en la computadora de tu diario · funciona sin conexión

journal.window.settings.speech.packs.state.installed.updating = instalado · { $disk_used } en la computadora de tu diario · funciona sin conexión (descargando actualización · { $received } de { $total })

journal.window.settings.speech.packs.state.installed.updating.received.only = instalado · { $disk_used } en la computadora de tu diario · funciona sin conexión (descargando actualización · { $received } descargados)

journal.window.settings.speech.packs.state.installed.verifying = instalado · { $disk_used } en la computadora de tu diario · funciona sin conexión (revisando actualización…)

journal.window.settings.speech.packs.state.installed.update.failed = instalado · { $disk_used } en la computadora de tu diario · funciona sin conexión (la actualización no pudo terminar; vuelve a intentarlo cuando puedas)

journal.window.settings.speech.packs.state.installed.update.metered = instalado · { $disk_used } en la computadora de tu diario · funciona sin conexión (actualización en pausa por conexión de uso medido)

journal.window.settings.speech.packs.state.low.disk = no hay suficiente espacio en el disco · necesita alrededor de { $required } libres ({ $free } libres)

journal.window.settings.speech.packs.state.failed = no se pudo terminar la configuración · vuelve a intentarlo para reparar

journal.window.settings.speech.packs.shared.languages = comparte { $family_size } de archivos del modelo con { $other_languages }, sin descarga adicional del modelo.

journal.window.settings.speech.packs.shared.other.journal = otro diario en la computadora de tu diario también usa estos archivos del modelo.

journal.window.settings.speech.packs.waiting = { $count ->
    [one] 1 grabación en espera en este diario
    [many] { $count } grabaciones en espera en este diario
   *[other] { $count } grabaciones en espera en este diario
}

journal.window.settings.speech.packs.action.preinstall = descargar para usar sin conexión

journal.window.settings.speech.packs.action.download.anyway = descargar de todos modos

journal.window.settings.speech.packs.action.install = instalar { $language }

journal.window.settings.speech.packs.action.resume = reanudar descarga

journal.window.settings.speech.packs.action.cancel = cancelar descarga

journal.window.settings.speech.packs.action.cancel.update = cancelar actualización

journal.window.settings.speech.packs.action.retry = reintentar

journal.window.settings.speech.packs.action.remove = quitar

journal.window.settings.speech.packs.action.details = detalles

journal.window.settings.speech.packs.action.notices = atribución y licencias

journal.window.settings.speech.packs.action.rollback = volver a la versión anterior

journal.window.settings.speech.packs.details.disk.used = espacio usado en la computadora de tu diario: { $disk_used }

journal.window.settings.speech.packs.details.reclaimable = espacio liberado si se quita: { $reclaimable }

journal.window.settings.speech.packs.details.peak = espacio máximo necesario durante la instalación: { $peak }

journal.window.settings.speech.packs.details.origin.note = los paquetes de habla se descargan desde updates.solstone.app, operado por sol pbc; esas solicitudes dejan el mismo tipo de registros que visitar cualquier sitio web. no se envían grabaciones, transcripciones ni identificadores del diario.

journal.window.settings.speech.packs.remove.confirm.title = ¿quitar los archivos de habla en { $language }?

journal.window.settings.speech.packs.remove.confirm.safe = tus grabaciones y transcripciones existentes se mantienen intactas.

journal.window.settings.speech.packs.remove.confirm.frees = se quitarán los archivos de habla en { $language } y se liberarán alrededor de { $reclaimable } en la computadora de tu diario.

journal.window.settings.speech.packs.remove.confirm.shared.lang = { $other_count ->
    [one] se desactivará { $language } para este diario. los archivos compartidos del modelo de { $family_size } se quedan en el disco (0 MB liberados) porque { $other_languages } todavía los usa.
    [many] se desactivará { $language } para este diario. los archivos compartidos del modelo de { $family_size } se quedan en el disco (0 MB liberados) porque { $other_languages } todavía los usan.
   *[other] se desactivará { $language } para este diario. los archivos compartidos del modelo de { $family_size } se quedan en el disco (0 MB liberados) porque { $other_languages } todavía los usan.
}

journal.window.settings.speech.packs.remove.confirm.shared.journal = se desactivará { $language } para este diario. los archivos compartidos del modelo de { $family_size } se quedan en el disco (0 MB liberados) porque otro diario en la computadora de tu diario todavía los usa.

journal.window.settings.speech.packs.remove.confirm.waiting = { $count ->
    [one] 1 grabación en espera no se transcribirá hasta que vuelvas a instalar { $language } aquí.
    [many] { $count } grabaciones en espera no se transcribirán hasta que vuelvas a instalar { $language } aquí.
   *[other] { $count } grabaciones en espera no se transcribirán hasta que vuelvas a instalar { $language } aquí.
}

journal.window.settings.speech.packs.remove.confirm.opt.out = las descargas automáticas no volverán a instalar { $language } hasta que lo instales aquí.

journal.window.settings.speech.packs.remove.confirm.keep = conservar { $language }

journal.window.settings.speech.packs.remove.confirm.commit = quitar { $language }

journal.window.settings.speech.packs.receipt.auto.on = se activaron las descargas automáticas de paquetes de habla para este diario.

journal.window.settings.speech.packs.receipt.auto.off = se desactivaron las descargas automáticas de paquetes de habla para este diario.

journal.window.settings.speech.packs.receipt.portable.saved.waiting = esta configuración se guardó para tu diario. la computadora de tu diario la aplicará cuando esté lista.

journal.window.settings.speech.packs.receipt.download.started = comenzó la descarga de archivos de habla en { $language } en la computadora de tu diario.

journal.window.settings.speech.packs.receipt.install.ready = los archivos de habla en { $language } están listos en la computadora de tu diario.

journal.window.settings.speech.packs.receipt.download.cancelled = descarga cancelada. las descargas automáticas quedaron desactivadas para { $language } en este diario.

journal.window.settings.speech.packs.receipt.update.started = descargando la actualización de { $language }. los archivos de habla en { $language } instalados siguen listos en la computadora de tu diario.

journal.window.settings.speech.packs.receipt.update.cancelled = actualización cancelada. los archivos de habla en { $language } instalados siguen listos en la computadora de tu diario.

journal.window.settings.speech.packs.receipt.removed.freed = se quitaron los archivos de habla en { $language } y se liberaron alrededor de { $reclaimable } en la computadora de tu diario.

journal.window.settings.speech.packs.receipt.removed.shared = se desactivó { $language } para este diario (0 MB liberados; se conservaron los archivos compartidos del modelo de { $family_size }).

journal.window.settings.speech.packs.receipt.removed.deferred = se desactivó { $language } para este diario. la computadora de tu diario liberará el espacio cuando termine el trabajo actual.

journal.window.settings.speech.packs.receipt.rolled.back = se revirtió { $language } a la versión verificada anterior en la computadora de tu diario.

journal.window.settings.speech.packs.error.stale.operation = esa descarga cambió antes de que llegara tu solicitud. se actualizó con el estado más reciente.

journal.window.settings.speech.packs.error.journal.changed = esta vista de configuración mostraba otro diario. se actualizó con el estado más reciente.

journal.window.settings.speech.packs.error.metered.hold = la computadora de tu diario está en una conexión de uso medido. elige descargar de todos modos para iniciar esta descarga ahora.

journal.window.settings.speech.packs.error.low.disk = no hay suficiente espacio libre en el disco de la computadora de tu diario para instalar los archivos de habla en { $language }. libera espacio ahí y vuelve a intentarlo.

journal.window.settings.speech.packs.error.rollback.unavailable = no hay ninguna versión anterior de { $language } disponible a la cual volver.

journal.window.settings.speech.packs.error.busy = la computadora de tu diario está ocupada con { $language } en este momento. vuelve a intentarlo en un momento.

journal.window.settings.speech.packs.error.unavailable = no se pudo acceder a los controles de paquetes de habla en la computadora de tu diario en este momento. vuelve a intentarlo en un momento.

journal.window.settings.speech.packs.error.notices.unavailable = no se pudo cargar atribución y licencias en este momento.

journal.window.settings.speech.packs.error.save.failed = no se pudo guardar esa configuración en este momento. vuelve a intentarlo en un momento.
journal.window.settings.spoken.readiness.hindi.script.note = las palabras en inglés al hablar en { $language } aparecen en devanagari tal como suenan.
journal.window.settings.spoken.readiness.route.local.indic = la transcripción de { $language } en la computadora de tu diario usa el paquete de habla IndicConformer 600M en la CPU, no Parakeet.
journal.window.settings.spoken.readiness.route.local.pack = la transcripción de { $language } en la computadora de tu diario usa un paquete de habla local, no Parakeet.

journal.window.settings.speech.packs.receipt.removed.shared.lang = { $other_count ->
    [one] se desactivó { $language } para este diario (0 MB liberados; { $other_languages } todavía usa los archivos compartidos del modelo de { $family_size }).
    [many] se desactivó { $language } para este diario (0 MB liberados; { $other_languages } todavía usan los archivos compartidos del modelo de { $family_size }).
   *[other] se desactivó { $language } para este diario (0 MB liberados; { $other_languages } todavía usan los archivos compartidos del modelo de { $family_size }).
}

journal.window.settings.speech.packs.receipt.removed.shared.journal = se desactivó { $language } para este diario (0 MB liberados; otro diario en la computadora de tu diario todavía usa los archivos compartidos del modelo de { $family_size }).

journal.window.sources.photos.row.attention.access.mac = el acceso a fotos en { $device } está desactivado. no entra nada nuevo desde ahí.

journal.window.sources.photos.choose.rules.imports = las fotos importadas desde una cámara o tarjeta de memoria entran una vez que las marcas (como favoritas, con una edición o en uno de tus propios álbumes).

journal.window.sources.photos.choose.range.helper.mac = una vez que empieces, las fotos nuevas que coincidan entran desde tu mac mientras está activa. puedes ampliar este período más adelante.

journal.window.sources.photos.bringing.honesty.mac = las fotos llegan desde tu mac mientras está activa, y desde tus otros dispositivos mientras la app de solstone está abierta en ellos, así que los grupos grandes pueden tardar un poco.

journal.window.sources.photos.attention.access.mac = el acceso a fotos en { $device } está desactivado, así que no entran fotos nuevas desde ahí. activa solstone en Configuración del Sistema en { $device }. las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.row.label = fotos

journal.window.sources.folders.photos.row.ready = todo listo para examinar fotos en la app de solstone en { $device }.

journal.window.sources.folders.photos.row.ready.nodevice = todo listo para examinar fotos en la app de solstone.

journal.window.sources.folders.photos.row.scanning = examinando fotos en esta carpeta…

journal.window.sources.folders.photos.row.scan.paused = revisión de fotos en pausa en { $device }.

journal.window.sources.folders.photos.row.scan.paused.nodevice = revisión de fotos en pausa.

journal.window.sources.folders.photos.row.choose = { $quantity ->
    [one] revisión completa · 1 foto lista para revisar
    [many] revisión completa · { $count } de fotos listas para revisar
    *[other] revisión completa · { $count } fotos listas para revisar
    }

journal.window.sources.folders.photos.row.choose.generic = revisión completa · elige qué fotos agregar

journal.window.sources.folders.photos.row.bringing.in = { $quantity ->
    [one] agregando { $done } de 1 foto
    [many] agregando { $done } de { $total } de fotos
    *[other] agregando { $done } de { $total } fotos
    }

journal.window.sources.folders.photos.row.paused.backfill = { $quantity ->
    [one] en pausa: { $done } de 1 foto
    [many] en pausa: { $done } de { $total } de fotos
    *[other] en pausa: { $done } de { $total } fotos
    }

journal.window.sources.folders.photos.row.paused.steady = fotos de la carpeta en pausa

journal.window.sources.folders.photos.row.in.journal = { $quantity ->
    [one] 1 foto en tu diario
    [many] { $count } de fotos en tu diario
    *[other] { $count } fotos en tu diario
    }

journal.window.sources.folders.photos.row.in.journal.none = 0 fotos en tu diario · las fotos nuevas que coincidan entran a medida que aparecen

journal.window.sources.folders.photos.row.off = fotos de la carpeta desactivadas · las fotos que ya están en tu diario se quedan

journal.window.sources.folders.photos.row.action.choose = elegir qué fotos agregar

journal.window.sources.folders.photos.row.action.manage = administrar fotos

journal.window.sources.folders.photos.row.action.open = abrir fotos

journal.window.sources.folders.photos.fallback.title = fotos de la carpeta

journal.window.sources.folders.photos.disabled.lede = las fotos de carpetas están desactivadas en este diario.

journal.window.sources.folders.photos.disabled.body = los controles de fotos de esta carpeta no están disponibles mientras las fotos de carpetas están desactivadas. las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.ambiguous.body = este enlace no indicó de qué dispositivo abrir la carpeta. elige la carpeta en fuentes para abrir su configuración de fotos.

journal.window.sources.folders.photos.ambiguous.action = volver a fuentes

journal.window.sources.folders.photos.error.load = no se pudo cargar la configuración de fotos de esta carpeta.

journal.window.sources.folders.photos.error.action = no se pudo guardar ese cambio. vuelve a intentarlo.

journal.window.sources.folders.photos.error.readonly = tu diario está abierto en modo de solo lectura, así que no se puede cambiar la configuración de fotos en este momento.

journal.window.sources.folders.photos.error.restore = hay una restauración del diario en curso. vuelve a intentarlo cuando termine.

journal.window.sources.folders.photos.export.takeout = esta carpeta parece una exportación de Google Takeout. las fotos aquí se tratan como fotos normales de carpeta y no se leen los archivos JSON complementarios para obtener fechas ni pies de foto.

journal.window.sources.folders.photos.export.generic = esta carpeta parece una fototeca exportada. las fotos aquí se tratan como fotos normales de carpeta y no se leen los archivos complementarios de exportación para obtener fechas ni pies de foto.

journal.window.sources.folders.photos.ready.body = abre la app de solstone en { $device } para examinar primero los detalles de las fotos de esta carpeta. no entra ninguna foto hasta que revises lo que se encontró y elijas.

journal.window.sources.folders.photos.ready.body.nodevice = abre la app de solstone en tu dispositivo para examinar primero los detalles de las fotos de esta carpeta. no entra ninguna foto hasta que revises lo que se encontró y elijas.

journal.window.sources.folders.photos.ready.upgraded = esta carpeta ya agrega archivos a tu diario. abre la app de solstone en { $device } para examinar sus fotos; las fotos anteriores no entrarán a menos que elijas un período.

journal.window.sources.folders.photos.ready.upgraded.nodevice = esta carpeta ya agrega archivos a tu diario. abre la app de solstone en tu dispositivo para examinar sus fotos; las fotos anteriores no entrarán a menos que elijas un período.

journal.window.sources.folders.photos.scan.heading = examinando detalles de fotos

journal.window.sources.folders.photos.scan.progress = { $quantity ->
    [one] { $checked } de 1 elemento revisado
    [many] { $checked } de { $total } de elementos revisados
    *[other] { $checked } de { $total } elementos revisados
    }

journal.window.sources.folders.photos.scan.progress.counting = { $quantity ->
    [one] 1 elemento revisado hasta ahora
    [many] { $checked } de elementos revisados hasta ahora
    *[other] { $checked } elementos revisados hasta ahora
    }

journal.window.sources.folders.photos.scan.progress.empty = iniciando revisión de fotos…

journal.window.sources.folders.photos.scan.paused = la revisión se pausó en { $device }. reanúdala en solstone en ese dispositivo.

journal.window.sources.folders.photos.scan.paused.nodevice = la revisión de la carpeta se pausó. reanúdala en solstone en el dispositivo que tiene esta carpeta.

journal.window.sources.folders.photos.scan.note.fresh = por ahora solo se revisan los detalles de las fotos. no entra ninguna foto hasta que elijas.

journal.window.sources.folders.photos.scan.note.rescan = revisando si hay fotos nuevas o modificadas. tus fotos existentes y tus elecciones quedan como están.

journal.window.sources.folders.photos.choose.lede = revisión completa. no se reciben fotos hasta que elijas.

journal.window.sources.folders.photos.choose.upgraded = esta carpeta ya agregó archivos a tu diario. las fotos anteriores quedan fuera de forma predeterminada hasta que elijas un período abajo.

journal.window.sources.folders.photos.kind.heading = ¿qué tipo de carpeta es esta?

journal.window.sources.folders.photos.kind.intro = esto define qué tan cuidadoso es tu diario con las fotos cuyo origen no está claro.

journal.window.sources.folders.photos.kind.mixed.title = carpeta mixta

journal.window.sources.folders.photos.kind.mixed.desc = contiene documentos, descargas o archivos compartidos junto con fotos. las fotos con fecha que provienen de una carpeta de cámara de un dispositivo y las fotos con fecha que marcaste entran automáticamente; las demás fotos sin marcar quedan fuera, a menos que las sugerencias de fotos de perfil estén activadas y esas fotos muestren a alguien que tu diario reconoce cerca de un momento.

journal.window.sources.folders.photos.kind.personal.title = colección personal de fotos

journal.window.sources.folders.photos.kind.personal.desc = sobre todo tus propias fotos, como una copia de seguridad de cámara o una carpeta de viaje. entran las fotos con fecha, mientras que las capturas de pantalla, los videos y las fotos casi duplicadas quedan fuera.

journal.window.sources.folders.photos.kind.updating = actualizando cantidades…

journal.window.sources.folders.photos.kind.modal.title = ¿cambiar el tipo de carpeta?

journal.window.sources.folders.photos.kind.modal.to.personal = cambiar a colección personal de fotos incluirá más fotos con fecha del período que elegiste y puede agregar fotos adicionales desde { $device }. las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.kind.modal.to.personal.nodevice = cambiar a colección personal de fotos incluirá más fotos con fecha del período que elegiste y puede agregar fotos adicionales desde tu dispositivo. las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.kind.modal.to.mixed = cambiar a carpeta mixta aplica reglas más estrictas a las fotos que todavía no están en tu diario. las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.kind.modal.confirm = cambiar tipo de carpeta

journal.window.sources.folders.photos.kind.modal.cancel = mantener el tipo actual

journal.window.sources.folders.photos.range.count = { $quantity ->
    [one] 1 foto
    [many] { $count } de fotos
    *[other] { $count } fotos
    }

journal.window.sources.folders.photos.range.none.count = 0 fotos anteriores

journal.window.sources.folders.photos.range.helper = las fotos nuevas que coincidan entran automáticamente a medida que aparecen en esta carpeta. puedes ampliar este período más adelante.

journal.window.sources.folders.photos.estimate.photos = { $quantity ->
    [one] 1 foto
    [many] { $count } de fotos
    *[other] { $count } fotos
    }

journal.window.sources.folders.photos.estimate.more.photos = { $quantity ->
    [one] 1 foto más
    [many] { $count } de fotos más
    *[other] { $count } fotos más
    }

journal.window.sources.folders.photos.estimate.zero.photos = 0 fotos anteriores

journal.window.sources.folders.photos.estimate.zero.segments = 0 segmentos

journal.window.sources.folders.photos.estimate.zero.days = 0 días pasados

journal.window.sources.folders.photos.estimate.zero.thoughts = 0 pensamientos para ponerse al día

journal.window.sources.folders.photos.estimate.gloss.one = cada foto se describe una vez para que puedas buscarla. los originales se quedan en tu carpeta.

journal.window.sources.folders.photos.estimate.gloss.two.before = los días anteriores se procesan del más reciente al más antiguo, después de los días recientes. puedes pausar o reanudar el historial anterior cuando quieras en

journal.window.sources.folders.photos.estimate.gloss.two.link = estado

journal.window.sources.folders.photos.estimate.gloss.two.after = .

journal.window.sources.folders.photos.estimate.no.thinking = todavía no se configuró el razonamiento. puedes agregar tus fotos ahora y quedarán en espera de una descripción.

journal.window.sources.folders.photos.originals.heading = tamaño de archivos de fotos

journal.window.sources.folders.photos.originals.choose.label = conservar archivos originales de fotos

journal.window.sources.folders.photos.originals.choose.desc = de forma predeterminada, tu diario guarda una copia pequeña de cada foto. activa esto para guardar también archivos originales JPEG, PNG, WebP o GIF de hasta 64 MB de las fotos elegidas. tus originales se quedan en esta carpeta de cualquier modo.

journal.window.sources.folders.photos.originals.steady.label = conservar archivos originales de fotos de ahora en adelante

journal.window.sources.folders.photos.originals.steady.desc = guarda archivos originales JPEG, PNG, WebP o GIF de hasta 64 MB para fotos nuevas y períodos que amplíes de ahora en adelante. las fotos que ya están en el período elegido quedan como están.

journal.window.sources.folders.photos.originals.saved = guardado

journal.window.sources.folders.photos.choose.confirm = { $quantity ->
    [one] agregar 1 foto
    [many] agregar { $count } de fotos
    *[other] agregar { $count } fotos
    }

journal.window.sources.folders.photos.leftout.summary = { $quantity ->
    [one] 1 elemento quedó fuera
    [many] { $count } de elementos quedaron fuera
    *[other] { $count } elementos quedaron fuera
    }

journal.window.sources.folders.photos.leftout.note = no se guarda el contenido de las fotos que quedaron fuera. las fotos apartadas para revisar se pueden incluir abajo cuando aparezcan en la lista.

journal.window.sources.folders.photos.reason.undated = sin fecha de toma

journal.window.sources.folders.photos.reason.uncertain = sin marcar en una carpeta mixta

journal.window.sources.folders.photos.reason.rejected = marcadas como rechazadas

journal.window.sources.folders.photos.reason.near.duplicates = fotos casi duplicadas

journal.window.sources.folders.photos.reason.videos = videos

journal.window.sources.folders.photos.reason.saved.shared = imágenes guardadas y compartidas

journal.window.sources.folders.photos.reason.busy.moments = tomas adicionales en momentos con muchas fotos

journal.window.sources.folders.photos.reason.screenshots = capturas de pantalla

journal.window.sources.folders.photos.reason.noise = descartadas como ruido

journal.window.sources.folders.photos.bringing.heading = agregando las fotos que elegiste

journal.window.sources.folders.photos.bringing.progress = { $quantity ->
    [one] { $done } de 1 foto recibida de { $device }.
    [many] { $done } de { $total } de fotos recibidas de { $device }.
    *[other] { $done } de { $total } fotos recibidas de { $device }.
    }

journal.window.sources.folders.photos.bringing.progress.nodevice = { $quantity ->
    [one] { $done } de 1 foto recibida.
    [many] { $done } de { $total } de fotos recibidas.
    *[other] { $done } de { $total } fotos recibidas.
    }

journal.window.sources.folders.photos.bringing.stat.journal = en tu diario

journal.window.sources.folders.photos.bringing.stat.pending = en espera de descripción

journal.window.sources.folders.photos.bringing.stat.waiting = en espera en el dispositivo

journal.window.sources.folders.photos.bringing.offline = { $quantity ->
    [one] en espera de que { $device } se vuelva a conectar. 1 foto sigue en espera ahí.
    [many] en espera de que { $device } se vuelva a conectar. { $waiting } de fotos siguen en espera ahí.
    *[other] en espera de que { $device } se vuelva a conectar. { $waiting } fotos siguen en espera ahí.
    }

journal.window.sources.folders.photos.bringing.offline.nodevice = { $quantity ->
    [one] en espera de que tu dispositivo se vuelva a conectar. 1 foto sigue en espera ahí.
    [many] en espera de que tu dispositivo se vuelva a conectar. { $waiting } de fotos siguen en espera ahí.
    *[other] en espera de que tu dispositivo se vuelva a conectar. { $waiting } fotos siguen en espera ahí.
    }

journal.window.sources.folders.photos.bringing.status.link = seguir o pausar el historial anterior en la página de estado

journal.window.sources.folders.photos.bringing.status.paused = el procesamiento del historial anterior está en pausa en la página de estado. las fotos de hoy se siguen describiendo cuando llegan; las fotos anteriores quedan en espera de descripción.

journal.window.sources.folders.photos.bringing.status.paused.link = abrir estado

journal.window.sources.folders.photos.paused.heading = las fotos de la carpeta están en pausa

journal.window.sources.folders.photos.paused.backfill = { $quantity ->
    [one] en pausa. { $done } de 1 foto recibida. no se reciben más fotos hasta que reanudes.
    [many] en pausa. { $done } de { $total } de fotos recibidas. no se reciben más fotos hasta que reanudes.
    *[other] en pausa. { $done } de { $total } fotos recibidas. no se reciben más fotos hasta que reanudes.
    }

journal.window.sources.folders.photos.paused.steady = no entran fotos de esta carpeta mientras está en pausa. las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.action.pause = pausar

journal.window.sources.folders.photos.action.resume = reanudar

journal.window.sources.folders.photos.action.bring.older = agregar fotos anteriores

journal.window.sources.folders.photos.action.widen = ampliar período

journal.window.sources.folders.photos.action.turn.off = desactivar fotos de la carpeta

journal.window.sources.folders.photos.action.view.journal = ver fotos en tu diario

journal.window.sources.folders.photos.steady.boundary = una foto que ya está en tu diario se queda si la eliminas de esta carpeta.

journal.window.sources.folders.photos.prefs.heading = configuración de fotos

journal.window.sources.folders.photos.widen.heading = agregar fotos anteriores

journal.window.sources.folders.photos.widen.intro = elige un período más amplio abajo para ver cuántas fotos, días y pensamientos adicionales agregaría antes de que entre algo.

journal.window.sources.folders.photos.widen.delta = { $quantity ->
    [one] +1 foto
    [many] +{ $count } de fotos
    *[other] +{ $count } fotos
    }

journal.window.sources.folders.photos.widen.total = { $count } en total

journal.window.sources.folders.photos.widen.confirm = { $quantity ->
    [one] agregar 1 foto más
    [many] agregar { $count } de fotos más
    *[other] agregar { $count } fotos más
    }

journal.window.sources.folders.photos.widen.estimate.gloss = solo se agregan las fotos adicionales de este período; las fotos que ya están en tu diario no se vuelven a copiar.

journal.window.sources.folders.photos.fact.in.journal = en tu diario

journal.window.sources.folders.photos.fact.chosen = elegidas

journal.window.sources.folders.photos.fact.range = período

journal.window.sources.folders.photos.fact.range.since = desde el { $start } hasta hoy

journal.window.sources.folders.photos.fact.range.today = desde que empezaste

journal.window.sources.folders.photos.fact.device = dispositivo

journal.window.sources.folders.photos.fact.last.added = última foto agregada

journal.window.sources.folders.photos.fact.last.checked = última revisión

journal.window.sources.folders.photos.fact.originals = originales

journal.window.sources.folders.photos.fact.originals.value = { $quantity ->
    [one] 1 foto configurada para conservar el archivo original
    [many] { $count } de fotos configuradas para conservar los archivos originales
    *[other] { $count } fotos configuradas para conservar los archivos originales
    }

journal.window.sources.folders.photos.fact.duplicates = ya en tu diario

journal.window.sources.folders.photos.fact.duplicates.value = { $quantity ->
    [one] 1 foto coincidió con una foto existente
    [many] { $count } de fotos coincidieron con fotos existentes
    *[other] { $count } fotos coincidieron con fotos existentes
    }

journal.window.sources.folders.photos.fact.duplicates.sub = enlazadas sin agregar otra copia.

journal.window.sources.folders.photos.fact.unavailable = no disponibles

journal.window.sources.folders.photos.fact.unavailable.value = { $quantity ->
    [one] 1 foto no disponible
    [many] { $count } de fotos no disponibles
    *[other] { $count } fotos no disponibles
    }

journal.window.sources.folders.photos.fact.trashed = fotos que moviste a la papelera

journal.window.sources.folders.photos.fact.trashed.value = { $quantity ->
    [one] 1 foto no volverá automáticamente
    [many] { $count } de fotos no volverán automáticamente
    *[other] { $count } fotos no volverán automáticamente
    }

journal.window.sources.folders.photos.avail.cloud.only = { $count } solo en la nube (sin descargar en el dispositivo)

journal.window.sources.folders.photos.avail.offline = { $count } en una unidad sin conexión

journal.window.sources.folders.photos.avail.unavailable = { $count } sin poder leerse en el dispositivo

journal.window.sources.folders.photos.avail.cloud.waiting = { $count } en espera de descarga desde la nube

journal.window.sources.folders.photos.avail.unsupported.original = { $quantity ->
    [one] 1 archivo original no compatible (más de 64 MB o tipo no compatible)
    [many] { $count } de archivos originales no compatibles (más de 64 MB o tipo no compatible)
    *[other] { $count } archivos originales no compatibles (más de 64 MB o tipo no compatible)
    }

journal.window.sources.folders.photos.turnoff.modal.title = ¿desactivar las fotos de la carpeta?

journal.window.sources.folders.photos.turnoff.modal.body.one = esto deja de agregar fotos de esta carpeta a tu diario y borra los detalles examinados de sus fotos y su configuración.

journal.window.sources.folders.photos.turnoff.modal.body.two = las fotos que ya están en tu diario se quedan.

journal.window.sources.folders.photos.turnoff.modal.body.mixed = los demás archivos de esta carpeta siguen entrando a tu diario como antes.

journal.window.sources.folders.photos.turnoff.modal.body.reenable = puedes volver a activar las fotos de la carpeta más adelante desde la app de solstone en { $device }.

journal.window.sources.folders.photos.turnoff.modal.body.reenable.nodevice = puedes volver a activar las fotos de la carpeta más adelante desde la app de solstone en tu dispositivo.

journal.window.sources.folders.photos.turnoff.modal.cancel = mantener fotos activadas

journal.window.sources.folders.photos.off.heading = las fotos de la carpeta están desactivadas

journal.window.sources.folders.photos.off.body = las fotos que ya están en tu diario se quedan. para volver a agregar fotos de esta carpeta, actívalas de nuevo en la app de solstone en { $device }.

journal.window.sources.folders.photos.off.body.nodevice = las fotos que ya están en tu diario se quedan. para volver a agregar fotos de esta carpeta, actívalas de nuevo en la app de solstone en tu dispositivo.

journal.window.sources.folders.photos.attn.grant.lost = la app de solstone en { $device } perdió el acceso a esta carpeta. no pueden entrar fotos nuevas hasta que se restablezca el acceso. las fotos que ya están en tu diario se quedan. vuelve a abrir la app de solstone en { $device } y concede de nuevo el acceso a la carpeta.

journal.window.sources.folders.photos.attn.grant.lost.nodevice = la app de solstone perdió el acceso a esta carpeta. no pueden entrar fotos nuevas hasta que se restablezca el acceso. las fotos que ya están en tu diario se quedan. vuelve a abrir la app de solstone en tu dispositivo y concede de nuevo el acceso a la carpeta.

journal.window.sources.folders.photos.attn.volume.offline = la unidad que contiene esta carpeta no está conectada en { $device }. las fotos esperan hasta que la unidad vuelva a conectarse. las fotos que ya están en tu diario se quedan. vuelve a conectar la unidad y abre la app de solstone en { $device }.

journal.window.sources.folders.photos.attn.volume.offline.nodevice = la unidad que contiene esta carpeta no está conectada. las fotos esperan hasta que la unidad vuelva a conectarse. las fotos que ya están en tu diario se quedan. vuelve a conectar la unidad y abre la app de solstone en tu dispositivo.

journal.window.sources.folders.photos.attn.access.limited = la app de solstone en { $device } solo tiene acceso parcial a esta carpeta. no pueden entrar fotos nuevas hasta que se conceda acceso completo a la carpeta. las fotos que ya están en tu diario se quedan. abre la app de solstone en { $device } para actualizar el acceso a la carpeta.

journal.window.sources.folders.photos.attn.access.limited.nodevice = la app de solstone solo tiene acceso parcial a esta carpeta. no pueden entrar fotos nuevas hasta que se conceda acceso completo a la carpeta. las fotos que ya están en tu diario se quedan. abre la app de solstone en tu dispositivo para actualizar el acceso a la carpeta.

journal.window.sources.folders.photos.attn.folder.missing = no se encontró esta carpeta en su ubicación guardada en { $device }. las fotos que ya están en tu diario se quedan. abre la app de solstone en { $device } para revisar o volver a conectar la carpeta.

journal.window.sources.folders.photos.attn.folder.missing.nodevice = no se encontró esta carpeta en su ubicación guardada. las fotos que ya están en tu diario se quedan. abre la app de solstone en tu dispositivo para revisar o volver a conectar la carpeta.

journal.window.sources.folders.photos.attn.generic = las fotos de esta carpeta en { $device } necesitan atención antes de que puedan entrar fotos nuevas. las fotos que ya están en tu diario se quedan. abre la app de solstone en { $device } para revisar esta carpeta.

journal.window.sources.folders.photos.attn.generic.nodevice = las fotos de esta carpeta necesitan atención antes de que puedan entrar fotos nuevas. las fotos que ya están en tu diario se quedan. abre la app de solstone en tu dispositivo para revisar esta carpeta.

journal.window.sources.folders.photos.row.attn.grant.lost = se perdió el acceso a la carpeta en { $device }

journal.window.sources.folders.photos.row.attn.grant.lost.nodevice = se perdió el acceso a la carpeta

journal.window.sources.folders.photos.row.attn.volume.offline = unidad sin conexión en { $device }

journal.window.sources.folders.photos.row.attn.volume.offline.nodevice = unidad sin conexión

journal.window.sources.folders.photos.row.attn.access.limited = acceso parcial a la carpeta en { $device }

journal.window.sources.folders.photos.row.attn.access.limited.nodevice = acceso parcial a la carpeta

journal.window.sources.folders.photos.row.attn.folder.missing = carpeta no encontrada en { $device }

journal.window.sources.folders.photos.row.attn.folder.missing.nodevice = carpeta no encontrada

journal.window.sources.folders.photos.row.attn.generic = abre la app de solstone en { $device } para revisar las fotos de la carpeta

journal.window.sources.folders.photos.row.attn.generic.nodevice = abre la app de solstone para revisar las fotos de la carpeta

journal.window.sources.folders.photos.review.heading = fotos apartadas para revisar

journal.window.sources.folders.photos.review.lede = estas fotos quedaron fuera automáticamente, como las fotos sin fecha de toma o sin marcar en una carpeta mixta. incluye las que quieras en tu diario.

journal.window.sources.folders.photos.review.lede.attention = estas fotos quedaron fuera automáticamente. soluciona primero el problema de la carpeta de arriba antes de agregar alguna a tu diario.

journal.window.sources.folders.photos.review.fold.summary = { $quantity ->
    [one] revisar 1 foto que quedó fuera
    [many] revisar { $count } de fotos que quedaron fuera
    *[other] revisar { $count } fotos que quedaron fuera
    }

journal.window.sources.folders.photos.review.tab.undated = sin fecha de toma ({ $count })

journal.window.sources.folders.photos.review.tab.uncertain = sin marcar ({ $count })

journal.window.sources.folders.photos.review.tab.all = todas las apartadas ({ $count })

journal.window.sources.folders.photos.review.tablist.label = categorías de fotos que quedaron fuera

journal.window.sources.folders.photos.review.meta.nodate = sin fecha de toma

journal.window.sources.folders.photos.review.meta.marked = marcada por ti

journal.window.sources.folders.photos.review.meta.cloud.only = solo en la nube

journal.window.sources.folders.photos.review.meta.offline = unidad sin conexión

journal.window.sources.folders.photos.review.meta.unavailable = no disponible

journal.window.sources.folders.photos.review.action.include = incluir

journal.window.sources.folders.photos.review.action.add = agregar al diario

journal.window.sources.folders.photos.review.action.add.paused = agregar al reanudar

journal.window.sources.folders.photos.review.included.choose = incluida en tu selección. entrará cuando confirmes arriba.

journal.window.sources.folders.photos.review.included.active = agregada a tu selección.

journal.window.sources.folders.photos.review.included.paused = agregada a tu selección. entrará cuando reanudes.

journal.window.sources.folders.photos.review.empty = no quedan fotos por revisar en esta pestaña.

journal.window.sources.folders.photos.review.loading = cargando fotos para revisar…

journal.window.sources.folders.photos.review.show.more = mostrar más ({ $remaining } por ver)

journal.window.network.free.selector.hint = tu elección, cambia cuando quieras. de cualquier forma, la conexión entre tus dispositivos y tu diario está cifrada de extremo a extremo; nada en medio puede leerla.

journal.window.network.free.mode.hosted.desc = conéctate con tu diario desde cualquier lugar a través de un servidor de retransmisión gratuito que { $slot1 } opera para ti.

journal.window.network.free.detail.summary = cómo se protege esto

journal.window.network.free.detail.p1 = { $slot1 } opera este servidor de retransmisión en { $slot2 } y es responsable de él. el servidor de retransmisión pasa bytes cifrados que no puede leer. { $slot3 } y { $slot4 } pueden ver las direcciones de red, los tiempos y cuántos datos cifrados pasaron, y nada de su contenido. la red privada no pide iniciar sesión.

journal.window.network.free.detail.p2 = la computadora donde funciona tu diario igual tiene que estar activa para que tus dispositivos se conecten con él cuando estás fuera.

journal.window.network.free.detail.p3 = si los servicios de { $slot1 } no están accesibles por un tiempo, la conexión remota puede pausarse hasta que vuelvan. el acceso por la red local y por VPN no se ve afectado.

journal.window.network.free.detail.p4 = desactivar la red privada detiene la conexión remota y hace que tu diario deje de renovar el acceso al servidor de retransmisión.

journal.window.network.free.already.away.note = ¿ya vinculaste un teléfono en casa? la próxima vez que se conecte en tu wifi o VPN, obtiene conexión desde cualquier lugar automáticamente. no hace falta volver a vincular.

journal.window.network.free.turnon.cta = activar red privada

journal.window.network.free.turning.on.status = activando tu red privada…

journal.window.network.free.turning.on.detail = conectando al servidor de retransmisión de { $slot1 }. no hace falta iniciar sesión.

journal.window.network.free.pending.headline = esperando para activar la red privada…

journal.window.network.free.pending.detail = tu diario todavía no pudo conectar con { $slot1 } y seguirá intentándolo. el acceso por la red local y por VPN no se ve afectado. puedes cancelar para dejarla desactivada.

journal.window.network.free.enrollments.paused.headline = activar la red privada está en pausa en este momento

journal.window.network.free.enrollments.paused.detail = tu diario seguirá intentándolo, o puedes cancelar para dejarla desactivada. el acceso por la red local y por VPN no se ve afectado.

journal.window.network.free.cancel.cta = cancelar

journal.window.network.free.cancelled.headline = no se activó la red privada.

journal.window.network.free.outage.status = tu red privada está en pausa mientras los servicios de { $slot1 } no están accesibles. tu diario vuelve a intentar por su cuenta. el acceso por la red local y por VPN no se ve afectado.

journal.window.network.free.outage.body = la conexión remota vuelve a funcionar por su cuenta en cuanto regresen los servicios de { $slot1 }. no hay nada que volver a configurar.

journal.window.network.free.paused.status = la red privada está en pausa para este diario.

journal.window.network.free.paused.body = { $slot1 } pausó el acceso al servidor de retransmisión para este diario. volver a activar la red privada no quitará la pausa. el acceso por la red local y por VPN no se ve afectado. contacta a soporte si crees que es un error.

journal.window.network.free.contact.support = contactar a soporte

journal.window.network.free.local.fail.headline = no se pudo conectar con tu diario

journal.window.network.free.local.fail.detail = no se pudo conectar con tu diario para activar la red privada. vuelve a intentarlo en un momento.

journal.window.network.free.disable.confirm = ¿desactivar la red privada? tu diario sigue a salvo, tus dispositivos siguen vinculados y aún pueden conectarse con tu diario por tu propia red wifi o VPN. desactivarla detiene la conexión desde cualquier lugar, cierra las conexiones activas del servidor de retransmisión y hace que tu diario deje de renovar el acceso al servidor de retransmisión. puedes volver a activarla cuando quieras.

journal.window.network.free.disable.confirm.closed = ¿desactivar la red privada? tu diario sigue a salvo y tus dispositivos siguen vinculados, aunque otros dispositivos no podrán conectarse con tu diario mientras el acceso por la red local esté cerrado. desactivarla detiene la conexión desde cualquier lugar, cierra las conexiones activas del servidor de retransmisión y hace que tu diario deje de renovar el acceso al servidor de retransmisión. puedes volver a activarla cuando quieras o abrir el acceso por la red local.

journal.window.network.free.pair.local.closed.body = tu diario está cerrado a los dispositivos de tu red. ábrelo para vincular dispositivos en el mismo wifi o VPN, o activa la red privada para vincular desde cualquier lugar.

journal.window.network.free.pair.network.expiry = el dispositivo debe estar en tu red (o tu VPN) para vincularse. vence en { $remaining_time }.

journal.window.sources.bluesky.activity.like = a { $account } le gustó una publicación de { $subject }.

journal.window.sources.bluesky.activity.repost = { $account } republicó una publicación de { $subject }.

journal.window.sources.bluesky.activity.article = { $account } publicó "{ $title }".

journal.window.sources.bluesky.activity.credited.article = { $account } publicó "{ $title }", con crédito a { $writer }.

journal.window.sources.bluesky.name = Bluesky

journal.window.sources.bluesky.catalog.desc = publicaciones públicas, respuestas, reacciones y artículos de Standard.site y WhiteWind de tus cuentas de Bluesky y Atmosphere

journal.window.sources.bluesky.row.ready = conecta una cuenta de Bluesky o Atmosphere para traer tus publicaciones públicas, artículos y reacciones.

journal.window.sources.bluesky.row.syncing.link = seguir el historial anterior en la página de estado

journal.window.sources.bluesky.row.empty = { $account } · 0 elementos · última revisión: { $when }

journal.window.sources.bluesky.row.paused = { $account } está en pausa. los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.row.retrying = { $account } está esperando al servidor de la cuenta y volverá a intentarlo automáticamente.

journal.window.sources.bluesky.row.attention.one = { $account } necesita atención. no entra nada nuevo; los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.row.attention.many = cuentas que necesitan atención: { $attention } de { $total }.

journal.window.sources.bluesky.row.off = desconectado. los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.row.action.connect = conectar Bluesky

journal.window.sources.bluesky.row.action.manage = administrar Bluesky

journal.window.sources.bluesky.row.action.open = abrir Bluesky

journal.window.sources.bluesky.waiting.title = Bluesky ({ $account })

journal.window.sources.bluesky.waiting.meta = { $reason } los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.page.title = Bluesky y Atmosphere

journal.window.sources.bluesky.page.lede = trae a tu diario publicaciones públicas, respuestas, citas, reacciones y artículos de Standard.site y WhiteWind de cuentas que controlas.

journal.window.sources.bluesky.trust.surface = iniciar sesión solo demuestra que controlas esta cuenta. tu diario lee publicaciones públicas, artículos y acciones directamente desde el servidor de tu cuenta, y nunca publica, da me gusta ni cambia nada en tu cuenta. sol pbc no interviene en el inicio de sesión ni en la sincronización.

journal.window.sources.bluesky.trust.summary = cómo funciona

journal.window.sources.bluesky.trust.b1 = tu diario solo pide un inicio de sesión de identidad para verificar que controlas la cuenta; el token de inicio de sesión no se guarda para sincronizar.

journal.window.sources.bluesky.trust.b2 = no se pide permiso para publicar, subir archivos, enviar mensajes directos ni compartir experiencias. compartir experiencias sigue aparte, y desconectar cualquiera de los dos deja al otro funcionando.

journal.window.sources.bluesky.trust.b3 = una vez verificada la cuenta, tu diario lee registros públicos directamente desde el servidor de tu cuenta usando su ID permanente, así tu historial se mantiene unido aunque cambies de identificador o de servidor.

journal.window.sources.bluesky.trust.b4 = el servidor de tu cuenta ve las solicitudes públicas que tu diario le hace. todo lo que se trae vive en tu diario, y tu diario lo resume con el modelo que elegiste.

journal.window.sources.bluesky.connect.heading.first = conectar una cuenta

journal.window.sources.bluesky.connect.heading.another = conectar otra cuenta

journal.window.sources.bluesky.connect.another.note = cada cuenta conectada mantiene su propia selección de historial, su estado de sincronización y sus controles de pausa.

journal.window.sources.bluesky.connect.field.label = identificador o ID permanente

journal.window.sources.bluesky.connect.field.placeholder = tu.bsky.social o tu propio dominio

journal.window.sources.bluesky.connect.field.hint = funciona con identificadores de Bluesky, dominios personalizados y cuentas de Atmosphere en servidor propio (o un ID did:plc / did:web).

journal.window.sources.bluesky.connect.action = verificar cuenta en el navegador

journal.window.sources.bluesky.waiting.heading = esperando el inicio de sesión

journal.window.sources.bluesky.waiting.body = termina de iniciar sesión con { $handle } en tu navegador y vuelve aquí. no se guarda nada hasta que confirmes tus selecciones.

journal.window.sources.bluesky.waiting.open = volver a abrir la página de inicio de sesión

journal.window.sources.bluesky.waiting.cancel = cancelar inicio de sesión

journal.window.sources.bluesky.waiting.fallback.summary = ¿el inicio de sesión no volvió automáticamente?

journal.window.sources.bluesky.waiting.fallback.body = pega la dirección web completa a la que te redirigió tu navegador después de iniciar sesión.

journal.window.sources.bluesky.waiting.fallback.label = dirección web de redirección

journal.window.sources.bluesky.waiting.fallback.submit = terminar verificación

journal.window.sources.bluesky.err.canceled = se canceló el inicio de sesión. no se agregó nada a tu diario.

journal.window.sources.bluesky.err.scope = el inicio de sesión no devolvió un permiso solo de identidad, así que no se agregó nada a tu diario. vuelve a intentarlo.

journal.window.sources.bluesky.err.identity = la cuenta con la que iniciaste sesión no coincide con { $handle }. no se agregó nada a tu diario.

journal.window.sources.bluesky.err.notfound = no se encontró una cuenta de Atmosphere para { $handle }. revisa cómo está escrito o prueba con tu dominio completo.

journal.window.sources.bluesky.err.unsupported = el servidor de esa cuenta no admite el inicio de sesión estándar de Atmosphere.

journal.window.sources.bluesky.err.expired = ese intento de inicio de sesión venció. empieza de nuevo para verificar la cuenta.

journal.window.sources.bluesky.err.network = no se pudo conectar con el servidor de la cuenta en este momento. revisa tu conexión y vuelve a intentarlo.

journal.window.sources.bluesky.err.already = { $account } ya está conectada a tu diario.

journal.window.sources.bluesky.err.busy = ya hay otro inicio de sesión de Bluesky en curso. termínalo o cancélalo primero.

journal.window.sources.bluesky.err.callback = esa dirección web no coincide con este intento de inicio de sesión. pega la dirección completa de redirección o empieza de nuevo.

journal.window.sources.bluesky.err.load = no se pudieron cargar las cuentas de Bluesky en este momento. vuelve a intentarlo.

journal.window.sources.bluesky.confirm.verified.heading = cuenta verificada

journal.window.sources.bluesky.confirm.verified.note = todavía no se agregó nada a tu diario. elige abajo qué traer.

journal.window.sources.bluesky.confirm.fact.account = cuenta

journal.window.sources.bluesky.confirm.fact.host = servidor de la cuenta

journal.window.sources.bluesky.confirm.fact.did = ID permanente

journal.window.sources.bluesky.confirm.fact.signin = inicio de sesión

journal.window.sources.bluesky.confirm.fact.signin.val = prueba de identidad verificada

journal.window.sources.bluesky.confirm.kinds.heading = qué traer

journal.window.sources.bluesky.confirm.group.writing = lo que escribes

journal.window.sources.bluesky.confirm.group.reactions = tus reacciones

journal.window.sources.bluesky.kind.post = publicaciones, respuestas y citas

journal.window.sources.bluesky.kind.article = artículos

journal.window.sources.bluesky.kind.repost = republicaciones

journal.window.sources.bluesky.kind.like = me gusta

journal.window.sources.bluesky.kind.reaction.note = se guarda como una acción tuya, separada del autor original.

journal.window.sources.bluesky.confirm.count.found = encontrados: { $count }

journal.window.sources.bluesky.confirm.count.unknown = conteo disponible después de la primera lectura

journal.window.sources.bluesky.confirm.zero.note = un tipo marcado con 0 elementos por ahora queda activado para la actividad futura.

journal.window.sources.bluesky.confirm.kinds.err = elige al menos un tipo para traer.

journal.window.sources.bluesky.confirm.unsupported.summary = otras colecciones no incluidas ({ $count })

journal.window.sources.bluesky.confirm.unsupported.body = tu diario omite estas colecciones sin guardarlas:

journal.window.sources.bluesky.confirm.range.heading = de antes de hoy

journal.window.sources.bluesky.confirm.range.all.sub = todos los elementos que aún existen en los tipos que elegiste

journal.window.sources.bluesky.confirm.range.future = solo de ahora en adelante

journal.window.sources.bluesky.confirm.range.future.sub = empieza desde el momento en que confirmas; los elementos anteriores y con fecha pasada quedan fuera

journal.window.sources.bluesky.confirm.host.limit = el servidor de tu cuenta solo conserva lo que existe ahora. las publicaciones eliminadas antes de la primera lectura, los me gusta quitados y los cambios anteriores entre revisiones no se pueden recuperar.

journal.window.sources.bluesky.confirm.est.heading = qué se procesará con esta opción

journal.window.sources.bluesky.confirm.est.gloss.before = el historial anterior se procesa del más reciente al más antiguo y cede el paso a la actividad de hoy en tu diario. puedes pausarlo en 

journal.window.sources.bluesky.confirm.est.unknown.title = todavía no se conoce la estimación

journal.window.sources.bluesky.confirm.est.unknown.before = tu diario contará los segmentos, días y pensamientos mientras lee el historial de la cuenta. el historial anterior cede el paso a la actividad de hoy y puedes pausarlo en 

journal.window.sources.bluesky.confirm.action.history = agregar cuenta y traer el historial

journal.window.sources.bluesky.confirm.action.future = agregar cuenta y empezar desde ahora

journal.window.sources.bluesky.confirm.action.cancel = cancelar sin agregar

journal.window.sources.bluesky.acct.details.summary = detalles de la cuenta

journal.window.sources.bluesky.acct.details.with.unsupported = detalles de la cuenta · colecciones no incluidas ({ $count })

journal.window.sources.bluesky.acct.did.note = sigue este ID permanente aunque cambies tu identificador o cambies de servidor.

journal.window.sources.bluesky.prog.open = trayendo elementos ({ $fetched } hasta ahora)

journal.window.sources.bluesky.prog.col.post = leyendo publicaciones

journal.window.sources.bluesky.prog.col.article = leyendo artículos

journal.window.sources.bluesky.prog.col.repost = leyendo republicaciones

journal.window.sources.bluesky.prog.col.like = leyendo me gusta

journal.window.sources.bluesky.prog.separate = los elementos se obtienen aquí; el procesamiento del historial anterior corre por separado y puedes pausarlo en { $status_start }la página de estado{ $status_end }. los elementos nuevos de hoy siguen llegando mientras el procesamiento del historial anterior está en pausa.

journal.window.sources.bluesky.state.empty = conectada y al día. esta cuenta tiene 0 elementos que coincidan hasta ahora.

journal.window.sources.bluesky.state.partial = parte del historial todavía no termina de llegar. los elementos que ya están en tu diario están listos para leer.

journal.window.sources.bluesky.state.ratelimit = el servidor de tu cuenta le pidió a tu diario que vaya más despacio. seguirá automáticamente después de { $when }.

journal.window.sources.bluesky.state.ratelimit.plain = el servidor de tu cuenta le pidió a tu diario que vaya más despacio. seguirá automáticamente.

journal.window.sources.bluesky.state.offline = no se pudo conectar con { $pds } en la última revisión. tu diario volverá a intentarlo cuando { $pds } esté disponible.

journal.window.sources.bluesky.state.paused = esta cuenta está en pausa. no entra nada nuevo; los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.state.attn.host = no se pudo conectar con { $pds } en las revisiones recientes. no entra nada nuevo; los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.state.attn.host.short = no se pudo conectar con { $pds } en las revisiones recientes.

journal.window.sources.bluesky.state.attn.account = no se pudieron leer los registros públicos de { $account } desde su servidor. revisa que la cuenta esté activa y accesible en su servidor actual, o vuelve a verificar la cuenta. los elementos que ya están en tu diario se quedan.

journal.window.sources.bluesky.state.attn.account.short = no se pudieron leer los registros públicos de { $account } desde su servidor.

journal.window.sources.bluesky.fact.in.journal = en tu diario

journal.window.sources.bluesky.fact.counts = publicaciones ({ $posts }) · artículos ({ $articles }) · republicaciones ({ $reposts }) · me gusta ({ $likes })

journal.window.sources.bluesky.fact.bringing = qué se trae

journal.window.sources.bluesky.fact.last.check = última revisión exitosa

journal.window.sources.bluesky.fact.last.check.none = todavía sin completar

journal.window.sources.bluesky.fact.removed = eliminados por ti

journal.window.sources.bluesky.fact.since = desde el { $date }

journal.window.sources.bluesky.action.check = revisar ahora

journal.window.sources.bluesky.action.change = cambiar qué se trae

journal.window.sources.bluesky.action.pause = pausar

journal.window.sources.bluesky.action.resume = reanudar

journal.window.sources.bluesky.action.verify = volver a verificar la cuenta

journal.window.sources.bluesky.action.reconnect = volver a conectar

journal.window.sources.bluesky.widen.intro = ampliar el período o activar un tipo trae lo que falta. acortar el período o desactivar un tipo aplica solo a la actividad nueva y conserva todo lo que ya está en tu diario.

journal.window.sources.bluesky.widen.save = guardar cambios

journal.window.sources.bluesky.widen.cancel = mantener la selección actual

journal.window.sources.bluesky.footer.edits = las ediciones a una publicación o un artículo que ya está en tu diario lo actualizan aquí. los elementos eliminados o deshechos en Bluesky o en el servidor de tu cuenta se quedan en tu diario una vez que se trajeron.

journal.window.sources.bluesky.footer.trash = para eliminar una publicación, un artículo o una acción de tu diario, ábrelo en su día en la vista recuerdos y muévelo a la papelera. los elementos eliminados no vuelven en una sincronización posterior.

journal.window.sources.bluesky.disc.title = ¿desconectar { $account }?

journal.window.sources.bluesky.disc.safe.one = todo lo que ya se trajo de { $account } se queda en tu diario.

journal.window.sources.bluesky.disc.safe.many = todo lo que ya se trajo de { $account } se queda en tu diario, y tus otras cuentas conectadas no se ven afectadas.

journal.window.sources.bluesky.disc.changes = tu diario dejará de revisar { $account } en busca de nuevas publicaciones, artículos y reacciones. compartir experiencias sigue aparte y sin cambios.

journal.window.sources.bluesky.disc.reopen = puedes volver a conectar esta cuenta cuando quieras.

journal.window.sources.bluesky.disc.confirm = desconectar { $account }

journal.window.sources.bluesky.disc.cancel = mantener conectada

journal.window.sources.bluesky.disc.receipt = se desconectó { $account }. los elementos que ya están en tu diario se quedan.

journal.window.sources.email.provider.microsoft = Outlook

journal.window.sources.email.provider.microsoft.kind = Outlook.com, Hotmail, Live, MSN

journal.window.sources.email.connect.provider.note.microsoft = elige Gmail, Outlook personal o IMAP para cualquier proveedor que admita IMAP con una contraseña o contraseña de aplicación.

journal.window.sources.email.discover.microsoft.notice = { $provider } usa la configuración de inicio de sesión con Outlook.

journal.window.sources.email.discover.microsoft.switch = usar la configuración de Outlook

journal.window.sources.email.discover.unsupported.microsoft.work = los buzones de trabajo y escolares de Microsoft 365 todavía no son compatibles aquí. Microsoft retiró las contraseñas de IMAP para ellos, y el inicio de sesión con Outlook aquí solo funciona con cuentas personales de Outlook.com, Hotmail, Live y MSN.

journal.window.sources.email.microsoft.trust.surface = tu diario solo le pide a Microsoft permiso para leer tu correo y nunca envía, cambia ni elimina nada en Outlook. tu diario se conecta directamente con Microsoft. sol pbc no interviene en el inicio de sesión ni en la sincronización.

journal.window.sources.email.microsoft.fold.scan = tu diario lee primero los encabezados mediante la interfaz de correo de Microsoft y luego lee y guarda solo los mensajes que elijas. no se agrega nada a tu diario hasta que elijas.

journal.window.sources.email.microsoft.fold.index = tu diario guarda un índice local de encabezados para que las revisiones sean rápidas. cuando eliminas un correo en Outlook, se quita de tu diario al sincronizar el buzón. si desconectas el correo o el acceso deja de funcionar, los mensajes que ya están en tu diario se quedan. al desconectar, también se quita el índice de encabezados.

journal.window.sources.email.microsoft.fold.services = si activas servicios opcionales operados por sol pbc, el correo que agregas sigue las reglas de cada servicio. la copia de seguridad cifrada guarda una copia cifrada que solo tú puedes leer. el procesamiento confidencial usa hardware confidencial que opera sol pbc; el servicio no retiene ningún contenido, ninguna persona lo revisa y nada se usa para entrenar. la red privada conecta tus dispositivos y tu diario mediante un servidor de retransmisión ciego. solstone.me es una dirección y un servidor de retransmisión ciego para los agentes a los que les das acceso en la app de agentes.

journal.window.sources.email.microsoft.fold.provider = si elegiste un proveedor de modelos externo para tu diario, sus términos se aplican a lo que tu diario le envía.

journal.window.sources.email.microsoft.fold.storage.hardware = tu acceso a Microsoft se sella con una clave integrada en la computadora donde funciona tu diario. solo se puede abrir ahí y queda fuera de las copias de seguridad. si mueves o restauras tu diario, volverás a iniciar sesión sin perder el correo que ya está en tu diario.

journal.window.sources.email.microsoft.fold.storage.osstore = tu acceso a Microsoft se guarda con la protección que tu sistema operativo ofrece para tu cuenta y queda fuera de las copias de seguridad. si mueves o restauras tu diario, tal vez tengas que volver a iniciar sesión. el correo que ya está en tu diario se queda.


journal.window.sources.email.microsoft.fold.revoke = al desconectar, se quita tu acceso guardado a Microsoft y se detiene la sincronización. también puedes quitar solstone cuando quieras en los permisos de apps de tu cuenta de Microsoft (account.live.com/consent/Manage).

journal.window.sources.email.microsoft.sign.in = iniciar sesión con Microsoft

journal.window.sources.email.microsoft.signin.starting = abriendo la página de inicio de sesión de Microsoft…

journal.window.sources.email.microsoft.reassure = para buzones personales de Outlook.com, Hotmail, Live y MSN. abre Microsoft en tu navegador. no se sincroniza nada hasta que revises lo que se encontró y elijas qué agregar.


journal.window.sources.email.microsoft.code.entry = ¿inicias sesión en otro dispositivo? usa un código corto

journal.window.sources.email.microsoft.waiting.code.switch = ¿no volviste a esta página? usa un código corto en su lugar

journal.window.sources.email.microsoft.paste.placeholder = http://localhost:.../auth/callback?...

journal.window.sources.email.microsoft.code.starting = obteniendo un código de inicio de sesión de Microsoft…

journal.window.sources.email.microsoft.code.prompt = ingresa este código en microsoft.com/link desde cualquier dispositivo y luego inicia sesión en tu cuenta personal de Microsoft.

journal.window.sources.email.microsoft.code.copy = copiar código

journal.window.sources.email.microsoft.code.copied = copiado

journal.window.sources.email.microsoft.code.open = abrir microsoft.com/link

journal.window.sources.email.microsoft.code.expires = { $quantity ->
    [one] vence en 1 min
    [many] vence en { $count } min
   *[other] vence en { $count } min
}

journal.window.sources.email.microsoft.code.expires.soon = vence en menos de 1 min

journal.window.sources.email.microsoft.code.waiting = esperando el inicio de sesión con Microsoft…

journal.window.sources.email.microsoft.code.expired = ese código venció antes de que terminara el inicio de sesión. obtén un código nuevo para volver a intentarlo.

journal.window.sources.email.microsoft.code.new = obtener un código nuevo

journal.window.sources.email.microsoft.switch.disconnected.note = los mensajes que ya están en tu diario se quedan. si vuelves a conectar { $account } más adelante, tu diario revisa el buzón de nuevo y tú eliges qué agregar.

journal.window.sources.email.microsoft.switch.modal.title = ¿cambiar de { $current } a Outlook?

journal.window.sources.email.microsoft.switch.modal.keep = los mensajes de { $current } que ya están en tu diario se quedan.

journal.window.sources.email.microsoft.switch.modal.change = tu diario sigue un buzón a la vez. conectar Outlook detiene la sincronización de { $current } y quita su acceso guardado, su índice de encabezados y su selección guardada.

journal.window.sources.email.microsoft.switch.modal.reverse = volver a { $current } más adelante implica conectarlo, revisar los encabezados y elegir de nuevo qué agregar. si cancelas el inicio de sesión con Microsoft, { $current } se queda como está.

journal.window.sources.email.microsoft.switch.modal.confirm = continuar al inicio de sesión con Microsoft

journal.window.sources.email.microsoft.stopped.row = Microsoft detuvo este inicio de sesión. no se recibe nada nuevo. los mensajes que ya están en tu diario se quedan. vuelve a iniciar sesión.

journal.window.sources.email.microsoft.stopped.row.nooffer = Microsoft detuvo este inicio de sesión. no se recibe nada nuevo. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.microsoft.needed.row = vuelve a iniciar sesión con Microsoft para reanudar la sincronización.

journal.window.sources.email.microsoft.needed.row.nooffer = sincronización de correo en pausa. el inicio de sesión con Microsoft no está disponible en esta versión de tu diario.



journal.window.sources.email.microsoft.row.attention.unreachable = no se pudo conectar con Outlook en este momento. no se recibe nada nuevo.

journal.window.sources.email.microsoft.row.attention.general = Outlook necesita atención para reanudar la sincronización. no se recibe nada nuevo.

journal.window.sources.email.microsoft.stopped.alert = Microsoft detuvo este inicio de sesión, así que no se recibe nada nuevo. esto puede ocurrir si quitaste solstone en tu cuenta de Microsoft, cambiaste tu contraseña de Microsoft o si Microsoft dejó de permitir el inicio de sesión para solstone. los mensajes que ya están en tu diario se quedan.

journal.window.sources.email.microsoft.stopped.alert.nooffer = Microsoft detuvo este inicio de sesión, así que no se recibe nada nuevo. los mensajes que ya están en tu diario se quedan. el inicio de sesión con Microsoft no está disponible en esta versión de tu diario; puedes conservar lo que está en tu diario o desconectar para conectar otro buzón.

journal.window.sources.email.microsoft.needed.alert = vuelve a iniciar sesión con Microsoft para reanudar la sincronización. el correo que ya está en tu diario se queda.

journal.window.sources.email.microsoft.needed.alert.nooffer = sincronización de correo en pausa. el inicio de sesión con Microsoft no está disponible en esta versión de tu diario. el correo que ya está en tu diario se queda.



journal.window.sources.email.microsoft.stopped.signin = volver a iniciar sesión con Microsoft

journal.window.sources.email.microsoft.stopped.hint = tus mensajes y tu selección se quedan como están una vez que vuelvas a iniciar sesión.

journal.window.sources.email.microsoft.disconnect.modal.title = ¿desconectar Outlook?

journal.window.sources.email.microsoft.disconnect.modal.body = esto quita tu acceso guardado a Microsoft y deja de sincronizar correo nuevo. los mensajes que ya están en tu diario se quedan. tu diario también quita su índice de encabezados y tu selección guardada, así que volver a conectar más adelante implica revisar de nuevo el buzón y elegir qué agregar. para quitar también el permiso de solstone en Microsoft, abre los permisos de apps de tu cuenta de Microsoft.

journal.window.sources.email.microsoft.consent.manage.link = abrir los permisos de apps de Microsoft

journal.window.sources.email.microsoft.disconnected.note = { $quantity ->
    [one] Outlook está desconectado. 1 mensaje que ya está en tu diario se queda.
    [many] Outlook está desconectado. los { $count } mensajes que ya están en tu diario se quedan.
   *[other] Outlook está desconectado. los { $count } mensajes que ya están en tu diario se quedan.
}

journal.window.sources.email.microsoft.disconnected.note.none = Outlook está desconectado.

journal.window.sources.email.microsoft.disconnected.revoke.note = tu acceso guardado a Microsoft se quitó de tu diario. para retirar también el permiso en Microsoft, quita solstone en los permisos de apps de tu cuenta de Microsoft.

journal.window.sources.email.microsoft.disconnected.reconnect = volver a conectar Outlook

journal.window.sources.email.microsoft.error.no.mailbox = esta cuenta de Microsoft no tiene un buzón de Outlook.com. inicia sesión con una cuenta personal de Outlook.com, Hotmail, Live o MSN que tenga correo.

journal.window.sources.email.microsoft.error.no.mailbox.account = { $account } no tiene un buzón de Outlook.com. inicia sesión con una cuenta personal de Outlook.com, Hotmail, Live o MSN que tenga correo.

journal.window.sources.email.microsoft.reconnect.error.account = iniciaste sesión con { $actual } en lugar de { $expected }. inicia sesión con { $expected } para reanudar la sincronización de este buzón o cambia de buzón para conectar uno distinto.

journal.window.sources.email.microsoft.error.denied = se canceló el inicio de sesión en Microsoft. vuelve a intentarlo cuando quieras.

journal.window.sources.email.microsoft.error.expired = venció ese intento de iniciar sesión con Microsoft. vuelve a intentar iniciar sesión.

journal.window.sources.email.microsoft.error.scope = Microsoft devolvió un permiso distinto al de solo lectura del correo, así que tu diario no guardó el acceso. vuelve a intentarlo y permite leer tu correo.

journal.window.sources.email.microsoft.error.exchange = no se pudo terminar de iniciar sesión con Microsoft. vuelve a intentarlo.

journal.window.sources.email.microsoft.error.network = no se pudo conectar con Microsoft en este momento. revisa la conexión a internet de tu diario y vuelve a intentarlo.

journal.window.sources.email.microsoft.error.unavailable = este diario no guarda el acceso a Microsoft en este momento.

journal.window.sources.email.microsoft.error.unreachable = no se pudo conectar con Outlook en este momento. revisa la conexión a internet de tu diario y vuelve a intentarlo.

journal.window.sources.email.steady.fact.connected.microsoft = inicio de sesión con Microsoft

journal.window.sources.email.steady.fact.connected.microsoft.sub = permiso de correo de solo lectura

journal.window.sources.email.microsoft.steady.boundary1 = si eliminas en Outlook un correo que ya está en tu diario, se quita al sincronizar el buzón sin pasar por la papelera del diario. para recuperarlo, restáuralo en Outlook mientras siga ahí.

journal.window.sources.email.microsoft.steady.check.started = revisando si hay mensajes nuevos en Outlook.

journal.window.sources.email.microsoft.runs.modal.body = { $quantity ->
    [one] esto mueve 1 mensaje de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en Outlook. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
    [many] esto mueve { $count } mensajes de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en Outlook. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
   *[other] esto mueve { $count } mensajes de correo de la sincronización del { $date } a la papelera de tu diario. no cambia nada en Outlook. los mensajes se quedan en la papelera hasta que se borren y puedes recuperarlos hasta entonces. los mensajes eliminados no vuelven en una sincronización posterior.
}

journal.window.sources.linkedin.activity.reaction = reacción a algo en { $slot1 }.

journal.window.network.pair.updated = obtener un enlace para la app más reciente

journal.window.network.pair.older = vincular una app anterior

journal.window.network.pair.compare = revisa que las marcas coincidan y luego confirma en tu otro dispositivo.

journal.window.network.pair.help = ¿usas una app anterior?

journal.window.network.pair.update = actualiza la app de solstone en el dispositivo que vas a vincular y abre un enlace nuevo.

journal.window.network.pair.note = este enlace permite vincular una app anterior. actualízala lo antes posible.

journal.window.network.pair.closefailed = no se pudo cerrar este enlace. puede seguir funcionando hasta que venza. vuelve a intentarlo.

journal.window.network.pair.removalunknown = no se pudo confirmar si se quitó este dispositivo. actualiza la lista antes de volver a intentarlo.

journal.window.network.pair.closewarning = no se pudo cerrar el enlace de vinculación. puede seguir funcionando hasta que venza.

journal.window.network.pair.moved = la vinculación se movió a un nuevo dispositivo

journal.window.network.pair.movedbody = la vinculación anterior de { $device } ya no puede conectarse.

journal.window.network.pair.movehelp = si no fuiste tú quien movió la vinculación, revisa tus dispositivos vinculados.

journal.window.network.pair.devices = revisar dispositivos
journal.window.settings.journal.language.burmese.help = con birmano seleccionado, tu diario escribe sus resúmenes y textos en inglés. lo que ya está escrito queda como está, y las citas y las transcripciones no se traducen. el idioma de estas pantallas no cambia.
journal.window.settings.journal.language.burmese.saved = guardado. el birmano está seleccionado. los nuevos textos y resúmenes estarán en inglés.
journal.window.settings.ocr.packs.action.cancel = cancelar descarga
journal.window.settings.ocr.packs.action.download = descargar
journal.window.settings.ocr.packs.action.download.anyway = descargar de todos modos
journal.window.settings.ocr.packs.action.notices = atribución y licencias
journal.window.settings.ocr.packs.action.remove = quitar
journal.window.settings.ocr.packs.action.retry = reintentar
journal.window.settings.ocr.packs.action.try.again = reintentar
journal.window.settings.ocr.packs.error.busy = la computadora de tu diario está ocupada con estos archivos ahora mismo. vuelve a intentarlo en un momento.
journal.window.settings.ocr.packs.error.journal.changed = esta vista de configuración mostraba otro diario. se actualizó con el estado más reciente.
journal.window.settings.ocr.packs.error.low.disk = no hay espacio libre suficiente en la computadora de tu diario para los archivos de texto de pantalla y PDF en { $language }. libera espacio ahí y luego reintenta.
journal.window.settings.ocr.packs.error.metered.hold = la computadora de tu diario está en una conexión de uso medido. elige descargar de todos modos para iniciar esta descarga ahora.
journal.window.settings.ocr.packs.error.notices.unavailable = no se pudieron cargar la atribución y las licencias ahora mismo.
journal.window.settings.ocr.packs.error.stale.operation = esa descarga cambió antes de que llegara tu solicitud. se actualizó con el estado más reciente.
journal.window.settings.ocr.packs.error.unavailable = no se pudo conectar con los controles de texto de pantalla y PDF en la computadora de tu diario ahora mismo. vuelve a intentarlo en un momento.
journal.window.settings.ocr.packs.meta.downloading = tu diario sigue funcionando mientras esto termina. no se descarga nada en otros dispositivos desde los que ves tu diario y no necesitas mantener esta página abierta.
journal.window.settings.ocr.packs.meta.failed = reintenta para reparar la descarga. hasta entonces, no se podrá buscar de forma confiable en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.meta.fallback = hasta que estos archivos estén listos, no se podrá buscar de forma confiable en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.meta.low.disk = libera espacio en la computadora de tu diario y luego reintenta. hasta entonces, no se podrá buscar de forma confiable en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.meta.not.installed.auto = la computadora de tu diario los descarga automáticamente en segundo plano. no se descarga nada en otros dispositivos desde los que ves tu diario.
journal.window.settings.ocr.packs.meta.not.installed.manual = las descargas automáticas están desactivadas para este diario. descárgalos para poder buscar en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.meta.removed = las descargas automáticas no los volverán a traer a menos que los descargues aquí (alrededor de { $size }). sin ellos, no se podrá buscar de forma confiable en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.meta.shared.journal = estos archivos también los usa otro diario en la computadora de tu diario.
journal.window.settings.ocr.packs.meta.waiting.metered = conéctala a una red sin uso medido y elige descargar aquí, o elige descargar de todos modos ahora. hasta entonces, no se podrá buscar de forma confiable en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.notices.origin = estos archivos se descargan desde updates.solstone.app, operado por sol pbc; esas solicitudes dejan el mismo tipo de registros que visitar cualquier sitio web. no se envían pantallas, PDF ni identificadores del diario.
journal.window.settings.ocr.packs.notices.region.label = atribución y licencias de { $language }
journal.window.settings.ocr.packs.receipt.cancelled = descarga cancelada. las descargas automáticas quedaron desactivadas para el texto de pantalla y PDF en { $language } en este diario.
journal.window.settings.ocr.packs.receipt.download.started = comenzó la descarga de archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario.
journal.window.settings.ocr.packs.receipt.ready = los archivos de texto de pantalla y PDF en { $language } están listos en la computadora de tu diario.
journal.window.settings.ocr.packs.receipt.removed.deferred = se desactivó el texto de pantalla y PDF en { $language } para este diario. la computadora de tu diario liberará el espacio la próxima vez que se reinicie tu diario.
journal.window.settings.ocr.packs.receipt.removed.freed = se quitaron los archivos de texto de pantalla y PDF en { $language } y se liberaron alrededor de { $reclaimable } en la computadora de tu diario.
journal.window.settings.ocr.packs.receipt.removed.shared = se desactivó el texto de pantalla y PDF en { $language } para este diario (0 MB liberados).
journal.window.settings.ocr.packs.receipt.removed.shared.journal = se desactivó el texto de pantalla y PDF en { $language } para este diario (0 MB liberados; otro diario en la computadora de tu diario sigue usando los archivos compartidos de { $pack_size }).
journal.window.settings.ocr.packs.remove.confirm.commit = quitar archivos en { $language }
journal.window.settings.ocr.packs.remove.confirm.frees = quita los archivos de texto de pantalla y PDF en { $language } y libera alrededor de { $reclaimable } en la computadora de tu diario.
journal.window.settings.ocr.packs.remove.confirm.keep = conservar archivos en { $language }
journal.window.settings.ocr.packs.remove.confirm.opt.out = las descargas automáticas no los volverán a instalar hasta que elijas descargar aquí. sin ellos, no se podrá buscar de forma confiable en el texto de pantalla y los PDF escaneados nuevos en { $language }.
journal.window.settings.ocr.packs.remove.confirm.safe = tus pantallas, PDF y texto buscable existente permanecen intactos.
journal.window.settings.ocr.packs.remove.confirm.shared.generic = desactiva el texto de pantalla y PDF en { $language } para este diario (0 MB liberados).
journal.window.settings.ocr.packs.remove.confirm.shared.journal = desactiva el texto de pantalla y PDF en { $language } para este diario. los archivos compartidos de { $pack_size } quedan en el disco (0 MB liberados) porque otro diario en la computadora de tu diario todavía los usa.
journal.window.settings.ocr.packs.remove.confirm.title = ¿quitar los archivos de texto de pantalla y PDF en { $language }?
journal.window.settings.ocr.packs.state.downloading = descargando los archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario ({ $received } de { $total }).
journal.window.settings.ocr.packs.state.downloading.preparing = preparando los archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario…
journal.window.settings.ocr.packs.state.downloading.received.only = descargando los archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario ({ $received } descargados).
journal.window.settings.ocr.packs.state.failed = no se pudieron preparar los archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario.
journal.window.settings.ocr.packs.state.low.disk = la computadora de tu diario necesita alrededor de { $required } libres para los archivos de texto de pantalla y PDF en { $language } (ahora mismo hay { $free } libres).
journal.window.settings.ocr.packs.state.low.disk.unknown.free = no se pudo revisar el espacio libre en la computadora de tu diario; necesita alrededor de { $required } libres para los archivos de texto de pantalla y PDF en { $language }.
journal.window.settings.ocr.packs.state.not.installed.auto = los archivos de texto de pantalla y PDF en { $language } todavía no están instalados en la computadora de tu diario (alrededor de { $size }).
journal.window.settings.ocr.packs.state.not.installed.manual = los archivos de texto de pantalla y PDF en { $language } todavía no están instalados en la computadora de tu diario (alrededor de { $size }).
journal.window.settings.ocr.packs.state.offline = en pausa: la computadora de tu diario no pudo conectar con updates.solstone.app ({ $saved } guardados). volverá a intentarlo automáticamente.
journal.window.settings.ocr.packs.state.offline.manual = en pausa: la computadora de tu diario no pudo conectar con updates.solstone.app ({ $saved } guardados). reintenta cuando la computadora de tu diario vuelva a estar en línea.
journal.window.settings.ocr.packs.state.offline.manual.zero.saved = en pausa: la computadora de tu diario no pudo conectar con updates.solstone.app. reintenta cuando la computadora de tu diario vuelva a estar en línea.
journal.window.settings.ocr.packs.state.offline.zero.saved = en pausa: la computadora de tu diario no pudo conectar con updates.solstone.app. volverá a intentarlo automáticamente.
journal.window.settings.ocr.packs.state.ready = listos en la computadora de tu diario ({ $disk_used }). funcionan sin conexión para texto de pantalla y PDF escaneados en { $language }.
journal.window.settings.ocr.packs.state.removed = los archivos de texto de pantalla y PDF en { $language } se desactivaron para este diario.
journal.window.settings.ocr.packs.state.unknown = no se pudieron revisar los archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario ahora mismo.
journal.window.settings.ocr.packs.state.verifying = revisando los archivos de texto de pantalla y PDF en { $language } en la computadora de tu diario…
journal.window.settings.ocr.packs.state.waiting.metered = en pausa por una conexión de uso medido en la computadora de tu diario (alrededor de { $size }).
journal.window.settings.ocr.packs.title = texto de pantalla y PDF en { $language }
journal.window.settings.trash.erase.after.autosave = se guarda automáticamente
journal.window.sources.email.keyring.detail = desbloquea el llavero en la computadora con { $system } donde funciona tu diario. tu diario usará tu acceso guardado para reanudar la sincronización automáticamente.
journal.window.sources.email.keyring.help = cómo desbloquear el llavero
journal.window.sources.email.keyring.push.body = abre tu diario para ver qué necesita tu ayuda.
journal.window.sources.email.keyring.push.title = sincronización en pausa
journal.window.sources.email.keyring.row = desbloquea el llavero en { $system } para reanudar la sincronización.
journal.window.sources.email.storage.current = tu diario guarda tu acceso a Google en la memoria. si tu diario se reinicia antes de poder guardar el acceso de forma segura, tendrás que volver a iniciar sesión.
journal.window.sources.email.storage.details = cómo se guarda tu acceso
journal.window.sources.email.storage.file = tu diario guarda este acceso en un archivo sin cifrar en { $system }. los administradores y los programas que se ejecutan con la cuenta de tu diario pueden leerlo. tu diario lo deja fuera de las copias de seguridad.
journal.window.sources.email.storage.google = el almacenamiento protegido no está disponible en { $system }. si tu diario se reinicia antes de poder guardar tu acceso a Google de forma segura, tendrás que volver a iniciar sesión.
journal.window.sources.email.storage.help = cómo conservar tu acceso después de reiniciar
journal.window.sources.email.storage.locked = desbloquea el llavero en { $system } para conservar tu acceso a Google. si sigue bloqueado cuando tu diario se reinicie, tendrás que volver a iniciar sesión.
journal.window.sources.email.storage.lost = tu acceso a Google terminó cuando tu diario se reinició. tu diario no pudo guardarlo de forma segura. el correo que ya está en tu diario se queda.
journal.window.sources.email.storage.lost.row = tu acceso a Google terminó cuando tu diario se reinició. vuelve a iniciar sesión para reanudar la sincronización.
journal.window.sources.email.storage.unlock = desbloquea el llavero en { $system } antes de iniciar sesión.
journal.window.sources.email.storage.wait = tu diario no puede guardar un acceso en { $system } ahora mismo. vuelve a intentarlo más tarde.
journal.window.sources.lunchmoney.trust = tu banco y Lunch Money ven las transacciones bancarias antes que tu diario. este token puede cambiar o eliminar transacciones. tu diario solo las lee.
journal.window.atmosphere.account = configura tu acceso de Atmosphere
journal.window.atmosphere.account.note = usa este correo electrónico y esta contraseña para iniciar sesión en tu cuenta de Atmosphere. tu diario guarda la cuenta en su propio servidor.
journal.window.atmosphere.account.open = abrir tu cuenta del servidor
journal.window.atmosphere.backup.restore.cta = restaurar desde copia de seguridad
journal.window.atmosphere.backup.restore.desc = restaurar tus publicaciones, contenido multimedia y Spaces en una computadora nueva requiere una copia de seguridad cifrada del servidor y tu clave de recuperación del diario (en solstone.me, restaura en un diario con la misma asignación de dirección de servidor). mantén detenida cualquier copia anterior para que dos servidores no actualicen la misma identidad.
journal.window.atmosphere.backup.restore.title = restaurar en una computadora nueva
journal.window.atmosphere.backup.snapshot.cta = guardar copia de seguridad cifrada
journal.window.atmosphere.backup.snapshot.desc = guarda una copia cifrada de tu repositorio de Atmosphere, contenido multimedia, Spaces y claves del servidor en línea, protegida con tu clave de recuperación del diario. es independiente de la copia de seguridad de tu diario.
journal.window.atmosphere.backup.snapshot.pause.note = guardar una copia de seguridad pausa el servicio de Atmosphere durante unos segundos para que la copia sea consistente y luego lo inicia de nuevo automáticamente.
journal.window.atmosphere.backup.snapshot.title = copia de seguridad cifrada del servidor
journal.window.atmosphere.change.handle.cta.apply = cambiar a @{ $new_handle }
journal.window.atmosphere.change.handle.intro = tu ID permanente ({ $did }) y la dirección del servidor (https://{ $server_host }) siguen siendo los mismos. tu identificador actual (@{ $current_handle }) sigue activo hasta que el nuevo se verifique en ambas direcciones.
journal.window.atmosphere.change.handle.old.managed.to.custom.note = cambiar a tu propio dominio quita el registro DNS de @{ $current_handle }, pero mantiene ese nombre reservado para tu ID permanente. nadie más puede tomarlo y puedes volver a él más adelante.
journal.window.atmosphere.change.handle.old.managed.to.managed.note = cambiar a otro identificador de solstone.me quita el registro DNS de @{ $current_handle } y retira ese nombre de forma permanente para que nadie pueda volver a tomarlo, incluyéndote a ti.
journal.window.atmosphere.change.handle.title = cambiar tu identificador público
journal.window.atmosphere.checked = última conexión por la dirección pública el { $time }.
journal.window.atmosphere.cleanup = tu nombre está retirado. la eliminación de DNS todavía está en curso.
journal.window.atmosphere.confirm.ack.endpoint = apruebo publicar la dirección del servidor de mi diario (https://{ $pds_hostname }) y mi ID permanente en directorios públicos de Atmosphere, DNS y registros de certificados, sabiendo que los registros de certificados permanecen públicos para siempre y que otros enlaces públicos pueden persistir.
journal.window.atmosphere.confirm.ack.endpoint.default = apruebo publicar la dirección del servidor de mi diario (https://{ $pds_hostname }), el identificador predeterminado (@{ $pds_hostname }) y mi ID permanente en directorios públicos de Atmosphere, DNS y registros de certificados, sabiendo que los registros de certificados permanecen públicos para siempre y que otros enlaces públicos pueden persistir.
journal.window.atmosphere.confirm.ack.endpoint.default.tunnel = apruebo publicar la dirección del servidor de mi diario (https://{ $tunnel_host }), el identificador predeterminado (@{ $tunnel_host }) y mi ID permanente en directorios públicos de Atmosphere, sabiendo que los enlaces públicos pueden persistir.
journal.window.atmosphere.confirm.ack.endpoint.tunnel = apruebo publicar la dirección del servidor de mi diario (https://{ $tunnel_host }) y mi ID permanente en directorios públicos de Atmosphere, sabiendo que los enlaces públicos pueden persistir.
journal.window.atmosphere.confirm.ack.handle.custom.create = apruebo empezar con @{ $server_host } y cambiar a @{ $handle } una vez que mi registro TXT de DNS, mi ID permanente y la dirección del servidor coincidan en ambas direcciones.
journal.window.atmosphere.confirm.ack.handle.custom.migrate = apruebo asociar @{ $handle } con mi ID permanente existente una vez que mi registro TXT de DNS, mi ID permanente y la dirección del servidor coincidan en ambas direcciones.
journal.window.atmosphere.confirm.ack.handle.managed = apruebo publicar @{ $handle } en el DNS de solstone.me y vincularlo a mi ID permanente. entiendo que renunciar a este nombre es definitivo y que nadie puede volver a tomarlo, incluyéndome a mí.
journal.window.atmosphere.confirm.card1.body = tu diario permanece privado y local. los recuerdos cotidianos nunca entran en tu servidor de datos personales salvo que los publiques o compartas. tu diario nunca envía tu clave de recuperación a sol pbc.
journal.window.atmosphere.confirm.card1.title = qué permanece privado
journal.window.atmosphere.confirm.card2.body.custom.create = la dirección del servidor de tu diario (https://{ $pds_hostname }), el identificador predeterminado (@{ $pds_hostname }) y tu ID permanente se escriben primero en directorios públicos de Atmosphere, DNS y registros de certificados para que tu diario pueda darte el registro TXT exacto para { $domain }. los registros de certificados permanecen públicos para siempre y otros registros públicos pueden seguir existiendo después de detener el servicio, cerrar tu acceso o trasladarte.
journal.window.atmosphere.confirm.card2.body.custom.create.tunnel = la dirección del servidor de tu diario (https://{ $tunnel_host }), el identificador predeterminado (@{ $tunnel_host }) y tu ID permanente se escriben primero en directorios públicos de Atmosphere para que tu diario pueda darte el registro TXT exacto para { $domain }. el DNS y los registros de certificados de tu túnel permanecen públicos por su cuenta y los registros públicos de Atmosphere pueden seguir existiendo después de detener el servicio o trasladarte.
journal.window.atmosphere.confirm.card2.body.custom.migrate = la dirección del servidor de tu diario (https://{ $pds_hostname }) y la actualización de tu ID permanente existente se escriben en directorios públicos de Atmosphere, DNS y registros de certificados, junto con la verificación de { $domain } mediante su registro TXT _atproto. los registros de certificados permanecen públicos para siempre y otros registros públicos pueden seguir existiendo después de detener el servicio, cerrar tu acceso o trasladarte.
journal.window.atmosphere.confirm.card2.body.custom.migrate.tunnel = la dirección del servidor de tu diario (https://{ $tunnel_host }) y la actualización de tu ID permanente existente se escriben en directorios públicos de Atmosphere, junto con la verificación de { $domain } mediante su registro TXT _atproto. el DNS y los registros de certificados de tu túnel permanecen públicos por su cuenta y los registros públicos de Atmosphere pueden seguir existiendo después de detener el servicio o trasladarte.
journal.window.atmosphere.confirm.card2.body.default = la dirección del servidor de tu diario (https://{ $pds_hostname }), tu identificador predeterminado (@{ $pds_hostname }) y tu ID permanente se escriben en directorios públicos de Atmosphere, DNS y registros de certificados. los registros de certificados permanecen públicos para siempre y otros registros públicos pueden seguir existiendo después de detener el servicio, cerrar tu acceso o trasladarte.
journal.window.atmosphere.confirm.card2.body.default.tunnel = la dirección del servidor de tu diario (https://{ $tunnel_host }), tu identificador predeterminado (@{ $tunnel_host }) y tu ID permanente se escriben en directorios públicos de Atmosphere. el DNS y los registros de certificados de tu túnel permanecen públicos por su cuenta y los registros públicos de Atmosphere pueden seguir existiendo después de detener el servicio o trasladarte.
journal.window.atmosphere.confirm.card2.body.managed = la dirección del servidor de tu diario (https://{ $pds_hostname }), tu ID permanente y tu identificador elegido (@{ $handle }) se escriben en directorios públicos de Atmosphere, DNS y registros de certificados. los registros de certificados permanecen públicos para siempre y otros registros públicos pueden seguir existiendo después de detener el servicio, renunciar a un nombre, cerrar tu acceso o trasladarte. renunciar a @{ $handle } más adelante es definitivo y nadie puede volver a tomarlo, incluyéndote a ti.
journal.window.atmosphere.confirm.card2.title = qué se hace público y puede persistir
journal.window.atmosphere.confirm.card3.body.default.offline = la búsqueda en vivo del identificador, los nuevos inicios de sesión, las publicaciones, las consultas en vivo y parte del acceso a Spaces privados se pausan hasta que tu diario vuelva a estar en línea. las publicaciones públicas que los servidores de retransmisión ya copiaron pueden seguir visibles mientras está sin conexión.
journal.window.atmosphere.confirm.card3.body.dns.offline = tu identificador sigue resolviéndose en DNS. los nuevos inicios de sesión, las publicaciones, las consultas en vivo y parte del acceso a Spaces privados se pausan hasta que tu diario vuelva a estar en línea. las publicaciones públicas que los servidores de retransmisión ya copiaron pueden seguir visibles mientras está sin conexión.
journal.window.atmosphere.confirm.card3.title.offline = mientras tu diario está sin conexión
journal.window.atmosphere.confirm.card4.details.p1 = en solstone.me, sol pbc opera el host del servidor de retransmisión y la zona DNS. el servidor de retransmisión ve las direcciones de red, la temporización, el tamaño del tráfico y el nombre de host del servidor, y no puede leer el tráfico HTTPS cifrado que pasa por él.
journal.window.atmosphere.confirm.card4.details.p2 = sol pbc publica una fijación de DNS que vincula la emisión de certificados de la dirección generada para tu servidor a la clave de cuenta de Let's Encrypt de tu diario. el control de la zona DNS de solstone.me todavía puede cambiar esa fijación y obtener otro certificado, y los certificados públicos dejan entradas permanentes en los registros de transparencia de certificados.
journal.window.atmosphere.confirm.card4.details.p3 = para un identificador @name.solstone.me elegido, sol pbc publica un registro TXT público de DNS que vincula ese nombre a tu ID permanente. sol pbc retira un identificador de solstone.me solo por incumplimiento de reglas de nombres, abuso verificado, engaño o infracción, o proceso legal, con aviso previo y apelación cuando la ley lo permita, y nunca lo transfiere a otra persona. en tu propio dominio, en cambio, tú publicas y quitas ese registro TXT en tu proveedor de DNS.
journal.window.atmosphere.confirm.card4.details.p4 = tu servidor de datos personales se ejecuta en tu diario como un proceso administrado independiente con su propio almacenamiento y sus propias claves. los recuerdos cotidianos del diario permanecen separados y no son accesibles para él. los hosts participantes que reciben los Spaces privados pueden leerlos.
journal.window.atmosphere.confirm.card4.details.summary = cómo se protege esto
journal.window.atmosphere.confirm.card4.surface.sme = tu diario guarda su propia clave TLS y ejecuta el servidor localmente. el servidor de retransmisión de solstone.me deja pasar bytes cifrados que no puede leer. sol pbc ve que hubo una conexión cifrada y conserva el vínculo entre tu acceso, esta dirección de servidor y cualquier identificador de solstone.me.
journal.window.atmosphere.confirm.card4.surface.tunnel = sol pbc no está en la ruta. tu túnel lleva el tráfico de Atmosphere de https://{ $tunnel_host } a tu diario y tu diario atiende solo solicitudes de Atmosphere en ese punto de escucha.
journal.window.atmosphere.confirm.card4.title.sme = qué ve sol pbc
journal.window.atmosphere.confirm.card4.title.tunnel = tu propio túnel
journal.window.atmosphere.confirm.cta.back = volver
journal.window.atmosphere.confirm.cta.create.custom = crear cuenta y configurar DNS
journal.window.atmosphere.confirm.cta.create.default = crear cuenta en tu diario
journal.window.atmosphere.confirm.cta.create.managed = crear cuenta y publicar @{ $handle }
journal.window.atmosphere.confirm.cta.migrate = comenzar traslado a tu diario
journal.window.atmosphere.confirm.lead.create = todavía no se ha publicado nada. revisa qué permanece privado en tu diario y qué se hace público antes de crear tu cuenta.
journal.window.atmosphere.confirm.lead.migrate = todavía no cambió nada en tu cuenta actual. revisa qué se hace público antes de iniciar el traslado a tu diario.
journal.window.atmosphere.confirm.summary.handle = identificador público
journal.window.atmosphere.confirm.summary.server = servidor en tu diario
journal.window.atmosphere.confirm.title = revisa antes de publicar
journal.window.atmosphere.detach.button = desvincular el servidor de tu diario
journal.window.atmosphere.detach.confirm.changes = esto retira de forma permanente el servidor de tu diario para https://{ $server_host }. los registros de certificados permanecen públicos para siempre, el historial público de tu ID permanente puede persistir y cualquier registro DNS activo permanece publicado hasta que lo quites o renuncies a él.
journal.window.atmosphere.detach.confirm.commit = desvincular y retirar servidor
journal.window.atmosphere.detach.confirm.keep = mantener el servidor vinculado
journal.window.atmosphere.detach.confirm.reversibility = esto no se puede deshacer in situ. para volver a ejecutar esta identidad más adelante, restaura una copia de seguridad cifrada del servidor con tu clave de recuperación del diario. desvincular no cambia nada en el portal de servicios.
journal.window.atmosphere.detach.confirm.safe = los recuerdos de tu diario y cualquier copia de seguridad cifrada que guardaste quedan intactos. la copia detenida del servidor se conserva en el disco, retirada para que no pueda enviar actualizaciones desactualizadas.
journal.window.atmosphere.detach.confirm.title = ¿desvincular tu servidor de Atmosphere?
journal.window.atmosphere.detach.receipt = se retiró y desvinculó el servidor local de Atmosphere. tu diario quedó intacto.
journal.window.atmosphere.dns.card.intro = agrega este registro para { $domain }. tu sitio web, correo electrónico y certificado de dominio existentes quedan intactos.
journal.window.atmosphere.dns.card.title = agrega un registro TXT en tu proveedor de DNS
journal.window.atmosphere.dns.conflict = el registro TXT no coincide con tu ID permanente. revisa si hay un segundo registro o un valor anterior.
journal.window.atmosphere.dns.cta.verify = verificar registro DNS
journal.window.atmosphere.dns.status.not.found = todavía no se encontró un registro TXT _atproto para { $domain }. los cambios de DNS suelen tardar unos minutos y, a veces, hasta una hora.
journal.window.atmosphere.dns.table.fqdn = nombre completo
journal.window.atmosphere.dns.table.type = tipo
journal.window.atmosphere.dns.table.value = valor
journal.window.atmosphere.email = correo electrónico
journal.window.atmosphere.entry.back = todas las opciones
journal.window.atmosphere.entry.existing.cta = usar cuenta existente
journal.window.atmosphere.entry.existing.cue = Bluesky o cualquier host de Atmosphere
journal.window.atmosphere.entry.existing.desc = ¿ya usas Bluesky u otra app de Atmosphere? inicia sesión donde está tu cuenta o muévela a tu diario.
journal.window.atmosphere.entry.existing.title = ya tengo una cuenta de Atmosphere
journal.window.atmosphere.entry.new.cta = configurar en tu diario
journal.window.atmosphere.entry.new.cue = tu diario es tu servidor de datos personales
journal.window.atmosphere.entry.new.desc = crea una nueva identidad de Atmosphere guardada directamente en tu diario, en tu propia computadora.
journal.window.atmosphere.entry.new.title = crear una cuenta de Atmosphere en tu diario
journal.window.atmosphere.entry.remote.notice = estás viendo tu diario desde otro dispositivo. inicia la configuración inicial de Atmosphere en la computadora de tu diario.
journal.window.atmosphere.existing.move.bsky.note = los identificadores que terminan en .bsky.social se quedan en Bluesky, así que puedes usar la dirección de tu diario o elegir un identificador nuevo durante la configuración inicial.
journal.window.atmosphere.existing.move.cta = continuar
journal.window.atmosphere.existing.move.desc = trae tu ID permanente, publicaciones públicas, contenido multimedia y Spaces privados desde Bluesky u otro host a tu diario, en tu propia computadora.
journal.window.atmosphere.existing.move.reassure = nada cambia en tu cuenta actual hasta que revises y confirmes en el paso final.
journal.window.atmosphere.existing.move.title = moverla a tu diario
journal.window.atmosphere.existing.password = contraseña de Atmosphere
journal.window.atmosphere.existing.signin.cta = iniciar sesión con Atmosphere
journal.window.atmosphere.existing.signin.desc = mantén tu cuenta en Bluesky o en tu host actual y conéctala con tu diario para compartir Spaces y experiencias.
journal.window.atmosphere.existing.signin.note = tu host actual sigue a cargo. no se publica nada nuevo para tu diario.
journal.window.atmosphere.existing.signin.title = iniciar sesión donde está
journal.window.atmosphere.existing.title = ¿qué quieres hacer con tu cuenta?
journal.window.atmosphere.expired = tu confirmación venció o algo cambió. revisa los detalles de nuevo.
journal.window.atmosphere.failed = tu diario no pudo terminar este paso. revisa el estado actual antes de volver a intentarlo.
journal.window.atmosphere.handle.check.cta = revisar disponibilidad
journal.window.atmosphere.handle.input.domain.label = dominio o subdominio
journal.window.atmosphere.handle.input.sme.label = nombre elegido
journal.window.atmosphere.handle.lead = tu identificador es cómo te encuentran otras personas y cómo inicias sesión en las apps de Atmosphere. puedes cambiarlo en cualquier momento sin perder tu ID permanente.
journal.window.atmosphere.handle.opt.default.desc = no necesitas un nombre extra. responde mientras tu diario está en línea; cambia a un identificador personalizado en cualquier momento para que tu identificador se resuelva en DNS cuando tu diario esté sin conexión.
journal.window.atmosphere.handle.opt.default.title = mantener @{ $default_handle }
journal.window.atmosphere.handle.opt.domain.desc = usa un dominio que ya tengas, como alice.example. tu sitio web, correo electrónico y certificado de dominio quedan intactos.
journal.window.atmosphere.handle.opt.domain.title = usar tu propio dominio
journal.window.atmosphere.handle.opt.sme.desc = por orden de llegada, en tu propio sistema de escritura. se resuelve en DNS incluso mientras tu diario está sin conexión.
journal.window.atmosphere.handle.opt.sme.title = elegir @name.solstone.me
journal.window.atmosphere.handle.review.cta = solicitar revisión
journal.window.atmosphere.handle.state.available = @{ $handle } está disponible. no se reserva ni se publica nada hasta que confirmes en el paso de revisión.
journal.window.atmosphere.handle.state.invalid = usa entre 2 y 24 caracteres sin mezclar sistemas de escritura no relacionados, con al menos una letra (se permiten las combinaciones estándar en japonés y coreano). se permiten dígitos y guiones simples en el interior, sin emojis ni símbolos.
journal.window.atmosphere.handle.state.pending = @{ $handle } queda reservado para ti hasta el { $deadline } mientras termina la configuración inicial.
journal.window.atmosphere.handle.state.review = @{ $handle } necesita una revisión antes de poder publicarse. elige otro nombre ahora o solicita una revisión (queda reservado hasta por 48 horas mientras se revisa).
journal.window.atmosphere.handle.state.review.unavailable = @{ $handle } necesita una revisión antes de poder publicarse y en este momento no hay capacidad de revisión disponible. elige otro nombre, mantén tu identificador predeterminado o usa tu propio dominio.
journal.window.atmosphere.handle.state.unavailable = @{ $handle } no está disponible. prueba otro nombre, mantén tu identificador predeterminado o usa tu propio dominio.
journal.window.atmosphere.handle.title = elige tu identificador
journal.window.atmosphere.inactive = tu cuenta de Atmosphere no está activa en este servidor. revisa tu traslado antes de volver a empezar.
journal.window.atmosphere.invalid.domain = ingresa un dominio que te pertenezca, como alice.example.
journal.window.atmosphere.loading = revisando Atmosphere…
journal.window.atmosphere.migrate.in.awaiting.activation = se firmó el cambio a https://{ $server_host } y todavía falta activar tu servidor de Atmosphere para terminar. no publiques publicaciones nuevas en tu host anterior. termina el cambio en tu diario.
journal.window.atmosphere.migrate.in.complete = traslado completo. tu ID permanente no cambió. vuelve a iniciar sesión en https://{ $server_host } en Bluesky y otras apps de Atmosphere y configura contraseñas de app o llaves de acceso según necesites (no se transfieren desde tu host anterior).
journal.window.atmosphere.migrate.in.cta.activate = terminar cambio
journal.window.atmosphere.migrate.in.cta.resume = reanudar transferencia
journal.window.atmosphere.migrate.in.leg.blobs = copiando contenido multimedia ({ $synced } de { $total })
journal.window.atmosphere.migrate.in.leg.plc = confirmando el traslado firmado con tu host anterior
journal.window.atmosphere.migrate.in.leg.repo = copiando registros del repositorio
journal.window.atmosphere.migrate.in.safe = antes del cambio final firmado, tu servidor anterior sigue activo y puedes cancelar en cualquier momento.
journal.window.atmosphere.migration.note = continúa en tu servidor. usa el código de invitación cuando te lo pida. revisa que tus publicaciones, contenido multimedia y Spaces estén ahí antes de aprobar el traslado.
journal.window.atmosphere.migration.open = continuar tu traslado
journal.window.atmosphere.mismatch = ingresa el nombre exacto que se muestra.
journal.window.atmosphere.move.guide = inicia la transferencia en tu nuevo host. mantén este servidor en ejecución hasta que hayas revisado tus publicaciones, contenido multimedia y Spaces allí y confirmado que tu ID permanente apunta al nuevo host.
journal.window.atmosphere.move.open = abrir página de transferencia
journal.window.atmosphere.move.out.cta = empezar a mudarte
journal.window.atmosphere.move.out.host.note = puedes mover tu ID permanente a cualquier host de Atmosphere que acepte transferencias entrantes.
journal.window.atmosphere.move.out.safe.note = los recuerdos de tu diario quedan intactos.
journal.window.atmosphere.move.out.title = mover tu identidad a otro host
journal.window.atmosphere.moved = tu ID permanente apunta a otro servidor. revisa tu cuenta de Atmosphere allí antes de continuar.
journal.window.atmosphere.names = gestionar nombres de solstone.me
journal.window.atmosphere.names.empty = no tienes nombres personalizados de solstone.me aquí.
journal.window.atmosphere.overview.endpoint.lapsed.cta = abrir el portal de servicios
journal.window.atmosphere.overview.endpoint.lapsed.detail = el acceso en vivo está en pausa mientras solstone.me no está activo. la dirección de tu servidor sigue reservada, cualquier registro DNS de identificador permanece en su lugar (un identificador predeterminado pausa las búsquedas mientras el acceso está en pausa) y puedes mover tu identidad a otro host en cualquier momento. abre el portal de servicios para reanudar el acceso.
journal.window.atmosphere.overview.handle.domain.lost = el registro DNS no coincide
journal.window.atmosphere.overview.handle.verified = verificado en DNS
journal.window.atmosphere.overview.handle.verified.cached.detail = última verificación: { $last_verified_at }. se resuelve en DNS incluso mientras tu diario está sin conexión.
journal.window.atmosphere.overview.handle.verified.default.cached.detail = última verificación: { $last_verified_at }. el identificador predeterminado responde mientras tu diario está en línea; cambia a un identificador personalizado en cualquier momento para que tu identificador se resuelva en DNS cuando tu diario esté sin conexión.
journal.window.atmosphere.page.lede = una identidad portátil entre Bluesky, Spaces privados y apps abiertas de Atmosphere. tu diario es tu servidor de datos personales, así que tus publicaciones y tu identidad social viven en tu propia computadora en lugar de en la nube de otra persona.
journal.window.atmosphere.page.primer.p1.body = inicia sesión en Bluesky, comparte Spaces privados desde tu diario y usa otras apps de Atmosphere con un solo identificador. si ya usas Bluesky, ya tienes una cuenta de Atmosphere.
journal.window.atmosphere.page.primer.p1.title = una sola identidad entre apps
journal.window.atmosphere.page.primer.p2.body = en lugar de guardar tu cuenta social en el servidor de otra persona, tu diario la guarda en tu propia computadora. los recuerdos cotidianos del diario permanecen privados y nunca entran en tu servidor de datos personales salvo que los publiques o compartas.
journal.window.atmosphere.page.primer.p2.title = tu diario guarda tu identidad
journal.window.atmosphere.page.primer.p3.body = tu ID permanente te pertenece. puedes mover tu identidad y tus datos a otro host de Atmosphere que los acepte cuando quieras.
journal.window.atmosphere.page.primer.p3.title = tuya para moverla cuando quieras
journal.window.atmosphere.page.primer.summary = ¿no conoces Atmosphere? cómo funciona
journal.window.atmosphere.page.title = Atmosphere
journal.window.atmosphere.password = nueva contraseña de Atmosphere
journal.window.atmosphere.pause.backup = detén el servicio antes de guardar una copia de seguridad cifrada del servidor. vuelve a iniciarlo cuando termines.
journal.window.atmosphere.port = puerto local para tu túnel
journal.window.atmosphere.provisional = tu cuenta de Atmosphere empieza con @{ $default_handle } hasta que se verifique el nuevo identificador.
journal.window.atmosphere.reach.lead = tu diario se ejecuta localmente. para que tu diario funcione como tu servidor de datos personales en Atmosphere, las apps necesitan una dirección pública HTTPS que pueda conectarse con él.
journal.window.atmosphere.reach.sme.cta = configurar solstone.me
journal.window.atmosphere.reach.sme.desc = sol pbc opera un servidor de retransmisión ciego para que las apps de Atmosphere puedan conectarse con tu diario. actívalo una vez en el portal de servicios y quedará listo en todo tu diario.
journal.window.atmosphere.reach.sme.notyet = solstone.me todavía no está activo. termina de configurarlo en el portal de servicios o usa tu propio túnel.
journal.window.atmosphere.reach.sme.ready.cta = continuar con solstone.me
journal.window.atmosphere.reach.sme.ready.title = solstone.me ya está activado para tu diario
journal.window.atmosphere.reach.sme.title = solstone.me
journal.window.atmosphere.reach.sme.waiting.body = termina de permitir solstone.me en el portal de servicios y luego vuelve aquí. tu diario lo detectará automáticamente.
journal.window.atmosphere.reach.sme.waiting.open = continuar en el portal de servicios
journal.window.atmosphere.reach.sme.waiting.title = esperando a que permitas solstone.me
journal.window.atmosphere.reach.title = cómo se conectan las apps de Atmosphere con tu diario
journal.window.atmosphere.reach.tunnel.check.cta = revisar accesibilidad
journal.window.atmosphere.reach.tunnel.desc = dirige una dirección HTTPS pública y estable de tu propio dominio hacia tu diario. tu diario sigue siendo tu servidor de datos personales de cualquier manera.
journal.window.atmosphere.reach.tunnel.host.label = tu nombre de host público HTTPS
journal.window.atmosphere.reach.tunnel.host.placeholder = pds.alice.example
journal.window.atmosphere.reach.tunnel.setup.body = apunta el puerto 443 de { $tunnel_host } a { $listener } con un certificado HTTPS público y válido. un túnel o proxy de terceros que termina HTTPS puede leer el tráfico de Atmosphere que pasa por él, así que termina HTTPS en una máquina que controles antes de reenviar hacia { $listener }.
journal.window.atmosphere.reach.tunnel.setup.summary = cómo apuntar tu túnel a tu diario
journal.window.atmosphere.reach.tunnel.title = tu propio túnel
journal.window.atmosphere.reach.tunnel.unreachable = https://{ $tunnel_host } todavía no pudo conectarse con tu diario. revisa tu túnel y DNS y vuelve a intentarlo.
journal.window.atmosphere.reach.tunnel.wrong.cert = https://{ $tunnel_host } respondió con un certificado que no coincide con { $tunnel_host }. revisa tu enrutamiento y tu certificado y vuelve a intentarlo.
journal.window.atmosphere.reckey.step.title = protege tu identidad de Atmosphere
journal.window.atmosphere.recovery.key.cta.backup.settings = abrir copia de seguridad cifrada
journal.window.atmosphere.refresh = volver a revisar
journal.window.atmosphere.restore.file = nombre del archivo de copia de seguridad en la carpeta de tu diario
journal.window.atmosphere.review.reason = ¿por qué este nombre es adecuado para ti?
journal.window.atmosphere.review.sent = se recibió la solicitud de revisión { $ticket }. tu nombre queda reservado hasta el { $deadline }.
journal.window.atmosphere.running = tu servidor está ejecutándose en tu diario.
journal.window.atmosphere.saved = se guardó la copia de seguridad cifrada del servidor en tu diario como { $file }. cópiala en un lugar seguro.
journal.window.atmosphere.signin.appview.note = los servidores de retransmisión reciben tus publicaciones públicas mientras tu diario está en línea. los índices de apps de terceros deciden por su cuenta si muestran y cuándo muestran las publicaciones de servidores recién autoalojados.
journal.window.atmosphere.signin.handle.label = identificador
journal.window.atmosphere.signin.section.intro = cuando una app te pida tu proveedor de alojamiento, elige servidor personalizado e ingresa la dirección del servidor de tu diario que aparece abajo.
journal.window.atmosphere.signin.section.title = iniciar sesión en Bluesky y apps de Atmosphere
journal.window.atmosphere.signin.sharing.cta = usar para compartir desde el diario
journal.window.atmosphere.start.button = iniciar el servicio
journal.window.atmosphere.stop.button = detener el servicio
journal.window.atmosphere.stop.confirm.changes = las conexiones abiertas de Atmosphere se cierran de inmediato. los inicios de sesión, las publicaciones nuevas, las actualizaciones en vivo de Spaces y las búsquedas del identificador predeterminado se pausan hasta que vuelvas a iniciar el servicio. detenerlo nunca borra el historial público de tu identidad.
journal.window.atmosphere.stop.confirm.commit = detener el servicio
journal.window.atmosphere.stop.confirm.keep = mantener el servicio activo
journal.window.atmosphere.stop.confirm.reversibility = puedes volver a iniciarlo en cualquier momento desde esta vista. desactivarlo en tu diario no cambia nada en el portal de servicios.
journal.window.atmosphere.stop.confirm.safe = tu diario y tus publicaciones, contenido multimedia y Spaces quedan intactos. detenerlo no quita tus claves, ninguna reserva de servidor en solstone.me ni ningún registro DNS de identificador.
journal.window.atmosphere.stop.confirm.title = ¿detener el servicio de Atmosphere?
journal.window.atmosphere.stop.receipt = se detuvo el servicio de Atmosphere. tu diario quedó intacto. puedes volver a iniciarlo en cualquier momento.
journal.window.atmosphere.stopped = tu servidor está sin conexión.
journal.window.atmosphere.transfer.code = mostrar código de transferencia
journal.window.atmosphere.transfer.empty = no hay ningún código de transferencia en espera. solicita uno desde el nuevo host o la página de transferencia y luego vuelve a revisar.
journal.window.atmosphere.transfer.warning = ingresa este código solo si pediste mover tu ID permanente y revisaste el nuevo host. cualquier persona con el código y acceso a tu cuenta de Atmosphere puede mover tu identidad.
journal.window.atmosphere.type.handle = escribe el nombre que aparece abajo para confirmar
journal.window.atmosphere.verify = revisar acceso público
journal.window.atmosphere.verify.key = confirma tu clave de recuperación existente del diario en la configuración de copias de seguridad y luego vuelve aquí. puedes dejar las copias de seguridad desactivadas.
journal.window.atmosphere.wait = esto está tardando un poco más. dale un momento y luego vuelve a revisar.
journal.window.atmosphere.withdraw.name.button = renunciar a @{ $handle }
journal.window.atmosphere.withdraw.name.confirm.changes = sol pbc quita el registro TXT público de DNS para @{ $handle } y retira el nombre de forma permanente para que nadie pueda volver a reclamarlo, incluyéndote a ti. los registros públicos anteriores en directorios, cachés y servidores de retransmisión de Atmosphere todavía pueden persistir.
journal.window.atmosphere.withdraw.name.confirm.commit = renunciar a @{ $handle }
journal.window.atmosphere.withdraw.name.confirm.keep = conservar @{ $handle }
journal.window.atmosphere.withdraw.name.confirm.reversibility = renunciar a @{ $handle } es definitivo y no se puede deshacer. tu cuenta puede volver a @{ $default_handle } o cambiar a otro identificador para que las apps de Atmosphere todavía puedan encontrarte.
journal.window.atmosphere.withdraw.name.confirm.safe = los recuerdos de tu diario, tu ID permanente, tus publicaciones, tu contenido multimedia y tus Spaces quedan intactos. renunciar a un nombre no cambia nada en el portal de servicios.
journal.window.atmosphere.withdraw.name.confirm.title = ¿renunciar a @{ $handle } de forma permanente?
journal.window.atmosphere.withdraw.name.receipt = se quitó @{ $handle } de DNS y se retiró de forma permanente. no se cambió la configuración de tu servidor, de tu diario ni del portal de servicios.

journal.window.devices.inspect.aria = inspeccionar { $device }
journal.window.devices.security.update.needed = actualización de seguridad necesaria
journal.window.devices.security.version.running = versión { $installed } · actualizar a { $fixed_in } o posterior
journal.window.devices.security.version.target = actualizar a { $fixed_in } o posterior
journal.window.network.device.alerts.label = alertas
journal.window.network.device.alerts.manage = administrar en configuración
journal.window.network.device.alerts.registered = registrado
journal.window.network.device.back = volver a la red
journal.window.network.device.delivery.attention = tu diario no pudo aceptar subidas desde este dispositivo
journal.window.network.device.delivery.attention.source = { $source }: tu diario no pudo aceptar subidas desde este dispositivo
journal.window.network.device.details.heading = detalles
journal.window.network.device.fact.paired = vinculado
journal.window.network.device.fact.type = tipo
journal.window.network.device.forgetting = olvidando…
journal.window.network.device.label.saved = guardado.
journal.window.network.device.label.saving = guardando…
journal.window.network.device.name.heading = nombre
journal.window.network.device.not.found = este dispositivo ya no está vinculado con tu diario.
journal.window.network.device.remove.heading = quitar de tu diario
journal.window.network.device.security.body = la app de solstone en { $device } usa la versión { $installed }, a la que le falta una corrección de seguridad. actualízala a { $fixed_in } o posterior.
journal.window.network.device.security.body.no.version = a la app de solstone en { $device } le falta una corrección de seguridad. actualízala a { $fixed_in } o posterior.
journal.window.network.device.security.recovery = { $kind ->
    [mac] actualiza la app de solstone en esa mac para que desaparezca este aviso.
    [iphone] actualiza la app de solstone en ese iphone para que desaparezca este aviso.
    [ipad] actualiza la app de solstone en ese ipad para que desaparezca este aviso.
    [phone] actualiza la app de solstone en ese teléfono para que desaparezca este aviso.
    [tablet] actualiza la app de solstone en esa tablet para que desaparezca este aviso.
    [computer] actualiza la app de solstone en esa computadora para que desaparezca este aviso.
    [watch] actualiza la app de solstone en ese reloj para que desaparezca este aviso.
   *[other] actualiza la app de solstone en ese dispositivo para que desaparezca este aviso.
}
journal.window.network.device.sources.empty = todavía no se compartió nada desde este dispositivo.
journal.window.network.device.sources.heading = fuentes de este dispositivo
journal.window.network.device.sources.open = abrir fuentes
journal.window.network.reach.bar.closed = cerrado para otros dispositivos en tu red
journal.window.network.reach.bar.hosted = accesible desde cualquier lugar · red privada
journal.window.network.reach.bar.local = accesible en tu propia red
journal.window.network.reach.bar.settings = configuración de conexión
journal.window.sources.bluesky.confirm.est.gloss = el historial anterior se procesa de lo más reciente a lo más antiguo y cede el paso al trabajo de hoy en tu diario. puedes pausarlo en la página de estado.
journal.window.sources.bluesky.confirm.est.unknown.gloss = tu diario contará segmentos, días y pensamientos mientras lee el historial de la cuenta. el historial anterior cede el paso al trabajo de hoy y se puede pausar en la página de estado.
journal.window.sources.bluesky.err.storage = no se pudo guardar esto en tu diario. revisa que tu diario tenga espacio libre y vuelve a intentarlo.
journal.window.sources.bluesky.row.action.choose = elegir qué entra
journal.window.sources.bluesky.row.setting.up = sesión iniciada como { $account }. elige qué entra antes de guardar nada.
journal.window.sources.email.choose.estimate.gloss2 = el correo anterior se procesa de lo más reciente a lo más antiguo, después de la actividad de hoy. puedes pausarlo o reanudarlo en cualquier momento en la página de estado.
journal.window.sources.folders.photos.estimate.gloss.two = los días anteriores se procesan de lo más reciente a lo más antiguo, detrás de los días recientes. puedes pausar o reanudar el historial anterior en cualquier momento en la página de estado.
journal.window.sources.lunchmoney.back = cambiar cuentas
journal.window.sources.lunchmoney.backfill.incomplete = todavía hay historial anterior en espera de entrar. tu diario continuará donde se quedó en la próxima revisión, o puedes revisar ahora.
journal.window.sources.lunchmoney.developers.link = abrir la página de desarrolladores en Lunch Money
journal.window.sources.lunchmoney.error.expired = esta sesión de configuración venció. escribe tu token de nuevo para continuar.
journal.window.sources.lunchmoney.error.timeout = Lunch Money tardó demasiado en responder. vuelve a intentarlo en un momento.
journal.window.sources.lunchmoney.estimate.approx = estimación aproximada basada en una muestra de un presupuesto grande.
journal.window.sources.lunchmoney.estimate.count = { $quantity ->
    [one] 1 transacción
    [many] { $count } de transacciones
   *[other] { $count } transacciones
}
journal.window.sources.lunchmoney.estimate.gloss = las transacciones anteriores se procesan de la más reciente a la más antigua, detrás de la actividad de hoy. puedes pausar o reanudar el historial anterior en cualquier momento en
journal.window.sources.lunchmoney.estimate.gloss.plain = las transacciones anteriores se procesan de la más reciente a la más antigua, después de la actividad de hoy. puedes pausar o reanudar el historial anterior en cualquier momento en la página de estado.
journal.window.sources.lunchmoney.estimate.span = { $quantity ->
    [one] 1 transacción ({ $oldest } a { $newest })
    [many] { $count } de transacciones ({ $oldest } a { $newest })
   *[other] { $count } transacciones ({ $oldest } a { $newest })
}
journal.window.sources.lunchmoney.estimate.unknown = este presupuesto es lo bastante grande como para que tu diario no pudiera estimar esta selección a partir de una muestra. igual puedes empezar a sincronizar, y tu diario traerá el historial de lo más reciente a lo más antiguo.
journal.window.sources.lunchmoney.estimate.zero = no hay nada nuevo para traer de estas cuentas.
journal.window.sources.lunchmoney.estimating = revisando las cuentas seleccionadas…
journal.window.sources.lunchmoney.estimating.progress = { $quantity ->
    [one] revisando { $year }… 1 transacción encontrada hasta ahora
    [many] revisando { $year }… { $count } de transacciones encontradas hasta ahora
   *[other] revisando { $year }… { $count } transacciones encontradas hasta ahora
}
journal.window.sources.lunchmoney.inactive = inactiva
journal.window.sources.lunchmoney.syncing = trayendo transacciones…
journal.window.sources.lunchmoney.syncing.checking = revisando cambios recientes…
journal.window.sources.lunchmoney.syncing.year = { $quantity ->
    [one] trayendo { $year } (1 transacción hasta ahora)…
    [many] trayendo { $year } ({ $count } de transacciones hasta ahora)…
   *[other] trayendo { $year } ({ $count } transacciones hasta ahora)…
}
journal.window.sources.photos.estimate.gloss2 = los días anteriores se procesan de lo más reciente a lo más antiguo, después de los días recientes. puedes pausar o reanudar el historial anterior en cualquier momento en la página de estado.
journal.window.sources.source.or.date.unit.label.other = otras fuentes

journal.window.network.free.relay.sees = { $company } ve que hubo una conexión cifrada.

journal.window.network.mode.byo.summary = opción predeterminada: por tu propia wifi o VPN, nunca a través de { $company }.

journal.window.network.mode.byo.summary.closed = por tu propia wifi o VPN una vez que abras tu diario a tus dispositivos, nunca a través de { $company }.

journal.window.settings.about.devices.unversioned = { $quantity ->
        [one] 1 dispositivo no envió una versión
        [many] { $count } de dispositivos no enviaron una versión
       *[other] { $count } dispositivos no enviaron una versión
    }

journal.window.settings.consent.trash.copy.unnamed.archive.your.backup.storage.may.hold = un archivo en tu almacenamiento de copias de seguridad puede contener lo que borraste. algo que conservaste, u otra copia de tu diario, todavía puede necesitarlo, así que ese archivo se queda.

journal.window.settings.consent.trash.copy.uploaded.zip.merge.may.hold = un ZIP que subiste para fusionar otro diario puede contener lo que borraste. tu diario no puede sacar un solo elemento de un ZIP, así que ese ZIP se queda tal como está, y también sus copias en tus copias de seguridad.

journal.window.settings.facet.color.name.blue = azul

journal.window.settings.facet.color.name.brown = café

journal.window.settings.facet.color.name.gold = dorado

journal.window.settings.facet.color.name.gray = gris

journal.window.settings.facet.color.name.green = verde

journal.window.settings.facet.color.name.indigo = índigo

journal.window.settings.facet.color.name.olive = oliva

journal.window.settings.facet.color.name.orange = naranja

journal.window.settings.facet.color.name.purple = morado

journal.window.settings.facet.color.name.red = rojo

journal.window.settings.facet.color.name.rose = rosa

journal.window.settings.facet.color.name.teal = verde azulado

journal.window.settings.storage.originals.missing.note = { $quantity ->
        [one] { $count } segmento tiene su texto pero ningún archivo original, y no hay registro de que se haya quitado uno.
        [many] { $count } de segmentos tienen su texto pero ningún archivo original, y no hay registro de que se haya quitado uno.
       *[other] { $count } segmentos tienen su texto pero ningún archivo original, y no hay registro de que se haya quitado uno.
    }

journal.window.settings.storage.whole.counting = contando el resto de tu diario…

journal.window.settings.storage.whole.only = { $total } en total, sin contar la papelera. es aproximadamente el tamaño de una exportación completa.

journal.window.settings.storage.whole.total = más { $rest } por el resto de tu diario, sin contar la papelera. en conjunto son { $total }, aproximadamente el tamaño de una exportación completa.

journal.window.settings.visible.text.couldn.t.check.which.programs.have.reached = no se pudo revisar qué programas se conectaron con tu diario sin un navegador desde que inició. los que lo hicieron dejarán de funcionar hasta que se actualicen.

journal.window.settings.vision.category.ignored = este tipo de pantalla se ignora, así que no se usa su instrucción.

journal.window.settings.vision.category.instruction = instrucción para { $label }

journal.window.settings.vision.category.level = importancia de { $label }

journal.window.network.device.sources.recent = audio, pantalla y ubicación muestran solo las subidas recientes.

journal.window.settings.facet.receipt.erase.when = { $when ->
    [today] se borra hoy a menos que la recuperes.
    [tomorrow] se borra mañana a menos que la recuperes.
   *[date] se borra el { $erase_day } a menos que la recuperes.
    }

journal.window.settings.garmin.runs.receipt.moved.erases.when = { $when ->
    [today] se movió esa sincronización de { $garmin } a la papelera. se borra hoy a menos que la recuperes.
    [tomorrow] se movió esa sincronización de { $garmin } a la papelera. se borra mañana a menos que la recuperes.
   *[date] se movió esa sincronización de { $garmin } a la papelera. se borra el { $erase_day } a menos que la recuperes.
    }

journal.window.settings.removal.history.event.trashed.by.update = movido a la papelera por una actualización

journal.window.settings.removal.history.group.merged.zip.count = { $quantity ->
    [one] { $count } ZIP de una fusión del diario
    [many] { $count } de ZIP de fusiones del diario
    *[other] { $count } ZIP de fusiones del diario
    }

journal.window.settings.removal.kind.merged.zip = ZIP de una fusión del diario

journal.window.settings.trash.erase.when = { $when ->
    [today] se borra hoy
    [tomorrow] se borra mañana
   *[date] se borra el { $erase_day }
    }

journal.window.settings.trash.kind.label.merged.zip = ZIP de una fusión del diario

journal.window.sources.bluesky.confirm.action.item.count = { $quantity ->
    [one] agregar cuenta y traer { $count } elemento
    [many] agregar cuenta y traer { $count } de elementos
    *[other] agregar cuenta y traer { $count } elementos
    }

journal.window.sources.bluesky.confirm.est.segment.count = { $quantity ->
    [one] { $count } segmento
    [many] { $count } de segmentos
    *[other] { $count } segmentos
    }

journal.window.sources.bluesky.confirm.est.thought.count = { $quantity ->
    [one] { $count } pensamiento
    [many] { $count } de pensamientos
    *[other] { $count } pensamientos
    }

journal.window.sources.bluesky.fact.removed.count = { $quantity ->
    [one] { $count } elemento (no volverá en una sincronización posterior)
    [many] { $count } de elementos (no volverán en una sincronización posterior)
    *[other] { $count } elementos (no volverán en una sincronización posterior)
    }

journal.window.sources.bluesky.prog.of.count = { $quantity ->
    [one] trayendo { $fetched } de { $target } elemento
    [many] trayendo { $fetched } de { $target } de elementos
    *[other] trayendo { $fetched } de { $target } elementos
    }

journal.window.sources.bluesky.row.steady.account = { $quantity ->
    [one] { $account } · { $count } elemento en tu diario · última revisión: { $when }
    [many] { $account } · { $count } de elementos en tu diario · última revisión: { $when }
    *[other] { $account } · { $count } elementos en tu diario · última revisión: { $when }
    }

journal.window.sources.bluesky.row.steady.accounts = { $quantity ->
    [one] { $accounts } cuentas · { $count } elemento en tu diario · última revisión: { $when }
    [many] { $accounts } cuentas · { $count } de elementos en tu diario · última revisión: { $when }
    *[other] { $accounts } cuentas · { $count } elementos en tu diario · última revisión: { $when }
    }

journal.window.sources.bluesky.row.syncing.count = { $quantity ->
    [one] { $account }: trayendo { $count } elemento hasta ahora.
    [many] { $account }: trayendo { $count } de elementos hasta ahora.
    *[other] { $account }: trayendo { $count } elementos hasta ahora.
    }

journal.window.sources.bluesky.row.syncing.of.count = { $quantity ->
    [one] { $account }: trayendo { $done } de { $total } elemento.
    [many] { $account }: trayendo { $done } de { $total } de elementos.
    *[other] { $account }: trayendo { $done } de { $total } elementos.
    }

journal.window.sources.bluesky.state.media.missing.count = { $quantity ->
    [one] no se pudo obtener { $count } adjunto multimedia del servidor de la cuenta. su publicación sigue en tu diario.
    [many] no se pudieron obtener { $count } de adjuntos multimedia del servidor de la cuenta. sus publicaciones siguen en tu diario.
    *[other] no se pudieron obtener { $count } adjuntos multimedia del servidor de la cuenta. sus publicaciones siguen en tu diario.
    }

journal.window.sources.bluesky.state.media.pending.count = { $quantity ->
    [one] { $count } adjunto multimedia todavía está llegando o procesándose.
    [many] { $count } de adjuntos multimedia todavía están llegando o procesándose.
    *[other] { $count } adjuntos multimedia todavía están llegando o procesándose.
    }

journal.window.sources.bluesky.state.unreadable.count = { $quantity ->
    [one] no se pudo leer { $count } registro y se omitió.
    [many] no se pudieron leer { $count } de registros y se omitieron.
    *[other] no se pudieron leer { $count } registros y se omitieron.
    }

journal.window.sources.email.connect.guide.step1.sentence = { $link_start }abre las contraseñas de aplicación de Google{ $link_end } e inicia sesión en tu cuenta de Google.

journal.window.settings.consent.trash.copy.part.get.help.with.older.backups = pide ayuda si también necesitas quitar eso.

journal.window.settings.consent.trash.copy.waiterror.couldnt.read.what.it.needs = tu diario no pudo leer lo necesario para quitarlos.

journal.window.settings.consent.trash.copy.waitrefused.backup.cant.be.used.now = tu diario no puede usar tu copia de seguridad ahora. abre copia de seguridad para revisarla.

journal.window.settings.trash.aside.count = { $quantity ->
    [one] al restaurar tu diario, se apartó { $count } archivo que no coincide con ninguna grabación y podría ser una copia de algo que borraste.
    [many] al restaurar tu diario, se apartaron { $count } de archivos que no coinciden con ninguna grabación y cualquiera podría ser una copia de algo que borraste.
   *[other] al restaurar tu diario, se apartaron { $count } archivos que no coinciden con ninguna grabación y cualquiera podría ser una copia de algo que borraste.
}

journal.window.settings.trash.aside.link = abre copia de seguridad para ver más

journal.window.settings.trash.backup.delete.refused = tu almacenamiento dijo que no. si la clave de almacenamiento que usa tu diario no puede eliminar archivos, concédele ese permiso.

journal.window.settings.trash.unread.count = { $quantity ->
    [one] no se puede leer { $count } elemento de la papelera, así que tu diario no puede recuperarlo ni lo borrará. pide ayuda con esto.
    [many] no se pueden leer { $count } de elementos de la papelera, así que tu diario no puede recuperarlos ni los borrará. pide ayuda con esto.
   *[other] no se pueden leer { $count } elementos de la papelera, así que tu diario no puede recuperarlos ni los borrará. pide ayuda con esto.
}

journal.window.sources.bluesky.state.media.failing.count = { $quantity ->
        [one] no se pudo traer { $count } imagen o video. tu diario sigue intentando.
        [many] no se pudieron traer { $count } de imágenes o videos. tu diario sigue intentando.
        *[other] no se pudieron traer { $count } imágenes o videos. tu diario sigue intentando.
    }

journal.window.sources.folders.photos.steady.boundary.small.copy = tu diario guarda una copia pequeña de cada foto. si eliminas el original de esta carpeta, solo queda la copia pequeña.

journal.window.sources.photos.boundary.small.copy = tu diario guarda una copia pequeña de cada foto. si eliminas el original de Fotos, solo queda la copia pequeña.

journal.window.sources.photos.trash.modal.more = qué más cambia

journal.window.sources.photos.trash.modal.more.body = { $quantity ->
        [one] esto mueve la foto, su análisis y su ubicación si la tiene. las actividades que se crearon a partir de ella dejan de incluirla ahora y los textos de ese día y esa semana dejan de aparecer en la búsqueda. tu diario vuelve a escribirlos a partir de lo que queda, con el razonamiento que elegiste. las entidades que cuidas se quedan y lo que tu diario escribió sobre ellas todavía puede mencionar la foto. una foto eliminada no vuelve en una sincronización posterior.
        [many] esto mueve cada foto, su análisis y su ubicación si la tiene. las actividades que se crearon a partir de ellas dejan de incluirlas ahora y los textos de esos días y semanas dejan de aparecer en la búsqueda. tu diario vuelve a escribirlos a partir de lo que queda, con el razonamiento que elegiste. las entidades que cuidas se quedan y lo que tu diario escribió sobre ellas todavía puede mencionar las fotos. las fotos eliminadas no vuelven en una sincronización posterior.
        *[other] esto mueve cada foto, su análisis y su ubicación si la tiene. las actividades que se crearon a partir de ellas dejan de incluirlas ahora y los textos de esos días y semanas dejan de aparecer en la búsqueda. tu diario vuelve a escribirlos a partir de lo que queda, con el razonamiento que elegiste. las entidades que cuidas se quedan y lo que tu diario escribió sobre ellas todavía puede mencionar las fotos. las fotos eliminadas no vuelven en una sincronización posterior.
    }

journal.window.day.speech.waits =
    { $count ->
    [one] 1 entrada tiene una grabación de audio en espera de transcripción en { $language }. lo que se dijo en ella se agregará al día cuando se transcriba.
    [many] { $count } de entradas tienen grabaciones de audio en espera de transcripción en { $language }. lo que se dijo en ellas se agregará al día cuando se transcriban.
   *[other] { $count } entradas tienen grabaciones de audio en espera de transcripción en { $language }. lo que se dijo en ellas se agregará al día cuando se transcriban.
    }

journal.window.settings.journal.language.speech.waits = la conversión a texto del habla en { $language } todavía no está disponible, así que las grabaciones de audio nuevas esperan en tu diario, a menos que la transcripción esté configurada en otro idioma hablado.

journal.window.settings.logs.response.beforemute = tus otros cambios se guardaron. puede que falten en el registro de actividad. la configuración de silencio se mantuvo igual.

journal.window.settings.logs.response.earlier = un cambio anterior aquí se guardó. puede que falte en el registro de actividad.

journal.window.settings.logs.response.mute = tus otros cambios se guardaron. no se pudo confirmar la configuración de silencio.

journal.window.settings.logs.response.saved = tu cambio se guardó. puede que falte en el registro de actividad.

journal.window.settings.logs.response.unreadable = no se pudieron leer estas acciones.

journal.window.settings.spoken.readiness.not.offered.yet = la conversión a texto del habla en { $language } todavía no está disponible, así que las grabaciones de audio nuevas esperan en tu diario, sin importar qué idioma se hable en ellas. se transcriben automáticamente en cuanto esté disponible para tu diario. si hablas principalmente otro idioma, elígelo arriba para las grabaciones de audio nuevas.

journal.window.settings.transcribe.languages.body.with.local = la transcripción funciona en inglés y otros 24 idiomas europeos, en la computadora de tu diario y con el procesamiento confidencial. también funciona en { $languages }, solo en la computadora de tu diario. estamos trabajando en más idiomas. el habla en cualquier otro idioma todavía no tendrá una transcripción legible.

journal.window.settings.transcribe.languages.detail.local = solo en la computadora de tu diario: { $languages }.

journal.window.sources.bluesky.activity.article.untitled = { $account } publicó un artículo sin título.

journal.window.sources.bluesky.activity.credited.article.untitled = { $account } publicó un artículo sin título, con crédito a { $writer }.

journal.window.network.device.id.copy.failure = no se pudo copiar el id del dispositivo

journal.window.network.device.id.copy.success = id del dispositivo copiado

journal.window.settings.clues.card.more = { $count } más en uso

journal.window.signin.store.locked = el llavero de la computadora donde se ejecuta tu diario está bloqueado. desbloquéalo y vuelve a intentarlo.

journal.window.signin.store.unavailable = tu diario no puede abrir ahora el almacén de claves de la computadora donde se ejecuta tu diario. vuelve a intentarlo en un momento.

journal.window.system.health.index.checking = revisando la búsqueda…

journal.window.settings.region.current = las semanas empiezan el { $day }.

journal.window.settings.region.device = usar la configuración de la computadora del diario ({ $country })

journal.window.settings.region.invalid = usa un código de país ISO de dos letras como { $example } o { $kosovo }. envía { $reset } para usar la configuración de la computadora del diario.

journal.window.settings.region.label = país o región

journal.window.settings.region.preview = con esta opción, las semanas empezarán el { $day }.

journal.window.settings.region.reload = país guardado. guarda cualquier otro cambio y luego recarga.

journal.window.settings.region.save = guardar país

journal.window.settings.region.unavailable = no se pudieron cargar los países. recarga para volver a intentarlo.

journal.window.settings.region.unknown = automático (país desconocido)

journal.window.settings.speech.packs.remove.confirm.parakeet = Parakeet transcribirá { $language } en su lugar. si sus archivos de habla no están en la computadora de tu diario, se descargan primero.

journal.window.settings.spoken.language.found.computer = tu diario eligió { $language } porque está entre los idiomas configurados en la computadora de tu diario o en el navegador que usaste para la configuración inicial. Parakeet transcribe { $language } y otros 24 idiomas europeos, incluido el inglés. si no hablas { $language }, elige tu idioma aquí.

journal.window.settings.spoken.language.found.recordings = tu diario eligió { $language } porque algunas de tus grabaciones recientes están en ese idioma. Parakeet transcribe { $language } y otros 24 idiomas europeos, incluido el inglés. si no hablas { $language }, elige tu idioma aquí.

journal.window.settings.spoken.readiness.manual.optional = las descargas automáticas de paquetes de habla están desactivadas para tu diario. para usar el paquete de habla en { $language }, instálalo más abajo en paquetes de habla.

journal.window.settings.spoken.readiness.parakeet.downloads = Parakeet transcribe { $language }. sus archivos de habla (alrededor de { $size }) se descargan primero en la computadora de tu diario y las grabaciones esperan hasta que esos archivos estén ahí.

journal.window.settings.spoken.readiness.parakeet.stands.in = por ahora, Parakeet transcribe { $language } en la computadora de tu diario.

journal.window.settings.transcribe.backend.label.speech.packs.and.parakeet = paquetes de habla y { $slot1 } - procesamiento local

journal.window.settings.transcribe.language.name.ar = árabe

journal.window.settings.visible.text.parakeet.cpp.can.t.run.on.mac = { $slot1 } no puede ejecutarse en una mac. elige el otro backend.

journal.window.sources.bluesky.likes.all = { $quantity ->
    [one] seleccionar el me gusta en este rango de fechas
    [many] seleccionar todos los me gusta en todas las páginas ({ $count })
   *[other] seleccionar todos los { $count } me gusta en todas las páginas
}

journal.window.sources.bluesky.likes.back = { $quantity ->
    [one] se recuperó { $count } me gusta.
    [many] se recuperaron { $count } de me gusta.
   *[other] se recuperaron { $count } me gusta.
}

journal.window.sources.bluesky.likes.clear = quitar la selección

journal.window.sources.bluesky.likes.dates = elige una fecha de inicio igual o anterior a la fecha de finalización.

journal.window.sources.bluesky.likes.days = { $quantity ->
    [one] puedes recuperar estos me gusta de la papelera durante { $count } día.
    [many] puedes recuperar estos me gusta de la papelera durante { $count } de días.
   *[other] puedes recuperar estos me gusta de la papelera durante { $count } días.
}

journal.window.sources.bluesky.likes.empty = no hay me gusta guardados en este rango de fechas.

journal.window.sources.bluesky.likes.error = no se pudieron cargar estos me gusta. cierra esta ventana y revisa tus me gusta guardados de nuevo.

journal.window.sources.bluesky.likes.from = desde

journal.window.sources.bluesky.likes.future = los me gusta nuevos seguirán entrando en tu diario. para detener eso, cambia qué se trae de esta cuenta.

journal.window.sources.bluesky.likes.loading = cargando me gusta guardados…

journal.window.sources.bluesky.likes.local = esto cambia solo tu diario. tus me gusta en Bluesky se quedan como están. los resúmenes en tu diario todavía pueden mencionarlos.

journal.window.sources.bluesky.likes.move = { $quantity ->
    [one] mover { $count } me gusta a la papelera
    [many] mover { $count } de me gusta a la papelera
   *[other] mover { $count } me gusta a la papelera
}

journal.window.sources.bluesky.likes.moved = { $quantity ->
    [one] se movió { $count } me gusta a la papelera.
    [many] se movieron { $count } de me gusta a la papelera.
   *[other] se movieron { $count } me gusta a la papelera.
}

journal.window.sources.bluesky.likes.moving = moviendo me gusta a la papelera · { $done } de { $total }

journal.window.sources.bluesky.likes.next = más antiguos

journal.window.sources.bluesky.likes.page = { $first }–{ $last } de { $total }

journal.window.sources.bluesky.likes.previous = más recientes

journal.window.sources.bluesky.likes.recovering = recuperando me gusta · { $done } de { $total }

journal.window.sources.bluesky.likes.retry = puedes salir de esta vista. si tu diario está revisando Bluesky, terminará de revisar primero.

journal.window.sources.bluesky.likes.review = revisar me gusta guardados

journal.window.sources.bluesky.likes.skipped = { $quantity ->
    [one] se omitió { $count } me gusta que cambió o no estaba disponible.
    [many] se omitieron { $count } de me gusta que cambiaron o no estaban disponibles.
   *[other] se omitieron { $count } me gusta que cambiaron o no estaban disponibles.
}

journal.window.sources.bluesky.likes.through = hasta

journal.window.sources.bluesky.likes.title = me gusta guardados de { $account }

journal.window.sources.bluesky.likes.trash = abrir la papelera

journal.window.sources.bluesky.likes.undo = recuperar estos me gusta

journal.window.sources.bluesky.likes.unknown = publicación no disponible

journal.window.system.health.backlog.day.your.ai.provider.s.usage.limit.was.reached.check.your.plan.or.key = se alcanzó el límite de uso de tu proveedor de IA. revisa tu plan, o tu clave en la vista de razonamiento
