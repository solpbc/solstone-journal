journal.window.backup.age.backup.failed.clock = el intento de copia de seguridad falló · { $recorded_at }

journal.window.backup.age.backup.failed.day =
    { $quantity ->
        [one] el intento de copia de seguridad falló hace { $count } día
        [many] el intento de copia de seguridad falló hace { $count } días
       *[other] el intento de copia de seguridad falló hace { $count } días
    }

journal.window.backup.age.backup.failed.hour =
    { $quantity ->
        [one] el intento de copia de seguridad falló hace { $count } hora
        [many] el intento de copia de seguridad falló hace { $count } horas
       *[other] el intento de copia de seguridad falló hace { $count } horas
    }

journal.window.backup.age.backup.failed.minute =
    { $quantity ->
        [one] el intento de copia de seguridad falló hace { $count } minuto
        [many] el intento de copia de seguridad falló hace { $count } minutos
       *[other] el intento de copia de seguridad falló hace { $count } minutos
    }

journal.window.backup.age.backup.failed.month =
    { $quantity ->
        [one] el intento de copia de seguridad falló hace { $count } mes
        [many] el intento de copia de seguridad falló hace { $count } meses
       *[other] el intento de copia de seguridad falló hace { $count } meses
    }

journal.window.backup.age.backup.failed.second =
    { $quantity ->
        [one] el intento de copia de seguridad falló hace { $count } segundo
        [many] el intento de copia de seguridad falló hace { $count } segundos
       *[other] el intento de copia de seguridad falló hace { $count } segundos
    }

journal.window.backup.age.backup.failed.week =
    { $quantity ->
        [one] el intento de copia de seguridad falló hace { $count } semana
        [many] el intento de copia de seguridad falló hace { $count } semanas
       *[other] el intento de copia de seguridad falló hace { $count } semanas
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day =
    { $quantity ->
        [one] hace { $count } día
        [many] hace { $count } días
       *[other] hace { $count } días
    }

journal.window.backup.age.elapsed.hour =
    { $quantity ->
        [one] hace { $count } hora
        [many] hace { $count } horas
       *[other] hace { $count } horas
    }

journal.window.backup.age.elapsed.minute =
    { $quantity ->
        [one] hace { $count } minuto
        [many] hace { $count } minutos
       *[other] hace { $count } minutos
    }

journal.window.backup.age.elapsed.month =
    { $quantity ->
        [one] hace { $count } mes
        [many] hace { $count } meses
       *[other] hace { $count } meses
    }

journal.window.backup.age.elapsed.second =
    { $quantity ->
        [one] hace { $count } segundo
        [many] hace { $count } segundos
       *[other] hace { $count } segundos
    }

journal.window.backup.age.elapsed.week =
    { $quantity ->
        [one] hace { $count } semana
        [many] hace { $count } semanas
       *[other] hace { $count } semanas
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days =
    { $days_quantity ->
        [one] 1 día de tu diario ({ $backup_size }) existe solo en esa copia de seguridad.
        [many] { $days } días de tu diario ({ $backup_size }) existen solo en esa copia de seguridad.
       *[other] { $days } días de tu diario ({ $backup_size }) existen solo en esa copia de seguridad.
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
        [one] solo tu copia de seguridad guarda { $days } día ({ $backup_size }) de originales antiguos, así que tu diario todavía no la eliminará. restáuralos primero y luego vuelve para desactivar y eliminar tu copia de seguridad.
        [many] solo tu copia de seguridad guarda { $days } días ({ $backup_size }) de originales antiguos, así que tu diario todavía no la eliminará. restáuralos primero y luego vuelve para desactivar y eliminar tu copia de seguridad.
       *[other] solo tu copia de seguridad guarda { $days } días ({ $backup_size }) de originales antiguos, así que tu diario todavía no la eliminará. restáuralos primero y luego vuelve para desactivar y eliminar tu copia de seguridad.
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] solo tu copia de seguridad guarda { $days } día ({ $backup_size }) de originales anteriores, así que tu diario todavía no la eliminará. restáuralos primero y luego vuelve para desactivar y eliminar tu copia de seguridad. eliminar esta copia de seguridad aquí no cambia nada en el portal de servicios.
        [many] solo tu copia de seguridad guarda { $days } días ({ $backup_size }) de originales anteriores, así que tu diario todavía no la eliminará. restáuralos primero y luego vuelve para desactivar y eliminar tu copia de seguridad. eliminar esta copia de seguridad aquí no cambia nada en el portal de servicios.
       *[other] solo tu copia de seguridad guarda { $days } días ({ $backup_size }) de originales anteriores, así que tu diario todavía no la eliminará. restáuralos primero y luego vuelve para desactivar y eliminar tu copia de seguridad. eliminar esta copia de seguridad aquí no cambia nada en el portal de servicios.
    }

journal.window.backup.copy.action.labels.confirm.rotated.key = confirmar clave nueva

journal.window.backup.copy.hosted.open.portal = abrir el portal de servicios

journal.window.backup.copy.management.rotate.confirm.action = reemplazar clave

journal.window.backup.copy.management.rotate.confirm.body = guarda y confirma la clave nueva en la siguiente pantalla antes de salir. una vez que se reemplace la clave anterior, ninguna de las dos claves podrá restaurar tu diario en una computadora nueva hasta que termine tu siguiente copia de seguridad. si la copia de seguridad está en pausa, reanúdala para hacer una.

journal.window.backup.copy.management.rotate.confirm.cancel = conservar clave actual

journal.window.backup.copy.management.rotate.confirm.title = ¿reemplazar tu clave de recuperación?

journal.window.backup.copy.management.teardown.cancel.action = conservar copia de seguridad

journal.window.backup.copy.management.teardown.confirm.action = eliminar copia de seguridad

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = tu diario no pudo revisar si hay originales anteriores que solo existen en esta copia de seguridad. antes de eliminar nada, volverá a revisar y se detendrá si encuentra alguno que podría estar solo ahí o si sigue sin poder revisar. de lo contrario, esto elimina tu copia de seguridad cifrada definitivamente y detiene las copias nuevas. tu diario queda intacto. eliminar esta copia aquí no cambia nada en el portal de servicios.

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = esto elimina tu copia de seguridad cifrada de forma definitiva y detiene las copias nuevas. tu diario queda intacto. eliminar esta copia de seguridad aquí no cambia nada en el portal de servicios.

journal.window.backup.copy.management.teardown.hosted.done = se desactivó y eliminó la copia de seguridad. administra la copia de seguridad cifrada en el portal de servicios.

journal.window.backup.copy.offload.help.budget.gb = espacio máximo en la computadora de tu diario para el contenido multimedia original (audio, video y fotogramas de pantalla) antes de que los originales más antiguos con copia de seguridad se incluyan en la lista para quitarlos.

journal.window.backup.copy.offload.help.floor.gb = espacio libre mínimo que se debe mantener en la unidad de tu diario.

journal.window.backup.copy.offload.labels.under.one.mb = menos de 1 { $slot1 }

journal.window.backup.copy.offload.stakes.v2 = el traslado de contenido multimedia luego muestra los originales anteriores en la vista de originales. no se quita nada de la computadora de tu diario hasta que lo apruebes ahí. después, tu copia de seguridad cifrada guarda la única copia, y solo tu clave de recuperación puede abrirla.

journal.window.backup.erasure.paused.count =
    { $things_quantity ->
        [one] 1 elemento borrado no se quitará de tus copias de seguridad hasta que reanudes.
        [many] { $things } elementos borrados no se quitarán de tus copias de seguridad hasta que reanudes.
       *[other] { $things } elementos borrados no se quitarán de tus copias de seguridad hasta que reanudes.
    }

journal.window.backup.erasure.running.count =
    { $things_quantity ->
        [one] quitando 1 elemento borrado de tus copias de seguridad…
        [many] quitando { $things } elementos borrados de tus copias de seguridad…
       *[other] quitando { $things } elementos borrados de tus copias de seguridad…
    }

journal.window.backup.offload.capacity.suggested = sugerido: { $suggested_size }

journal.window.backup.offload.days.show.all =
    { $days_quantity ->
        [one] mostrar { $days } día
        [many] mostrar todos los { $days } días
       *[other] mostrar todos los { $days } días
    }

journal.window.backup.offload.restore.capacity.expectation = restaurando { $restore_size } desde tu copia de seguridad. una restauración grande puede tardar un rato.

journal.window.backup.offload.restore.day.accessible.name = restaurar este día: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
    [one] archivos restaurados: { $files } · agregado a la computadora de tu diario: { $size }
    [many] archivos restaurados: { $files } · agregado a la computadora de tu diario: { $size }
   *[other] archivos restaurados: { $files } · agregado a la computadora de tu diario: { $size }
}

journal.window.backup.status.activity.active.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: en curso
        [rotate] cambio de la clave de recuperación: en curso
        [stop] desactivación de la copia de seguridad: en curso
        [restore] restauración: en curso
        [prepare] preparación de la copia: en curso
       *[approve] aprobación del paquete: en curso
    }

journal.window.backup.status.activity.active.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: en curso.
        [rotate] cambio de la clave de recuperación: en curso.
        [stop] desactivación de la copia de seguridad: en curso.
        [restore] restauración: en curso.
        [prepare] preparación de la copia: en curso.
       *[approve] aprobación del paquete: en curso.
    }

journal.window.backup.status.activity.cancelled.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: cancelada
        [rotate] cambio de la clave de recuperación: cancelado
        [stop] desactivación de la copia de seguridad: cancelada
        [restore] restauración: cancelada
        [prepare] preparación de la copia: cancelada
       *[approve] aprobación del paquete: cancelada
    }

journal.window.backup.status.activity.cancelled.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: cancelada.
        [rotate] cambio de la clave de recuperación: cancelado.
        [stop] desactivación de la copia de seguridad: cancelada.
        [restore] restauración: cancelada.
        [prepare] preparación de la copia: cancelada.
       *[approve] aprobación del paquete: cancelada.
    }

journal.window.backup.status.activity.cancelling.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: cancelando
        [rotate] cambio de la clave de recuperación: cancelando
        [stop] desactivación de la copia de seguridad: cancelando
        [restore] restauración: cancelando
        [prepare] preparación de la copia: cancelando
       *[approve] aprobación del paquete: cancelando
    }

journal.window.backup.status.activity.cancelling.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: cancelando.
        [rotate] cambio de la clave de recuperación: cancelando.
        [stop] desactivación de la copia de seguridad: cancelando.
        [restore] restauración: cancelando.
        [prepare] preparación de la copia: cancelando.
       *[approve] aprobación del paquete: cancelando.
    }

journal.window.backup.status.activity.cleanup.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: en espera de la limpieza
        [rotate] cambio de la clave de recuperación: en espera de la limpieza
        [stop] desactivación de la copia de seguridad: en espera de la limpieza
        [restore] restauración: en espera de la limpieza
        [prepare] preparación de la copia: en espera de la limpieza
       *[approve] aprobación del paquete: en espera de la limpieza
    }

journal.window.backup.status.activity.cleanup.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: en espera de la limpieza.
        [rotate] cambio de la clave de recuperación: en espera de la limpieza.
        [stop] desactivación de la copia de seguridad: en espera de la limpieza.
        [restore] restauración: en espera de la limpieza.
        [prepare] preparación de la copia: en espera de la limpieza.
       *[approve] aprobación del paquete: en espera de la limpieza.
    }

journal.window.backup.status.activity.completed.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: completada
        [rotate] cambio de la clave de recuperación: completado
        [stop] desactivación de la copia de seguridad: completada
        [restore] restauración: completada
        [prepare] preparación de la copia: completada
       *[approve] aprobación del paquete: completada
    }

journal.window.backup.status.activity.degraded.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: completada con problemas
        [rotate] cambio de la clave de recuperación: completado con problemas
        [stop] desactivación de la copia de seguridad: completada con problemas
        [restore] restauración: completada con problemas
        [prepare] preparación de la copia: completada con problemas
       *[approve] aprobación del paquete: completada con problemas
    }

journal.window.backup.status.activity.degraded.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: completada con problemas.
        [rotate] cambio de la clave de recuperación: completado con problemas.
        [stop] desactivación de la copia de seguridad: completada con problemas.
        [restore] restauración: completada con problemas.
        [prepare] preparación de la copia: completada con problemas.
       *[approve] aprobación del paquete: completada con problemas.
    }

journal.window.backup.status.activity.failed.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: no se pudo terminar
        [rotate] cambio de la clave de recuperación: no se pudo terminar
        [stop] desactivación de la copia de seguridad: no se pudo terminar
        [restore] restauración: no se pudo terminar
        [prepare] preparación de la copia: no se pudo terminar
       *[approve] aprobación del paquete: no se pudo terminar
    }

journal.window.backup.status.activity.failed.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: no se pudo terminar.
        [rotate] cambio de la clave de recuperación: no se pudo terminar.
        [stop] desactivación de la copia de seguridad: no se pudo terminar.
        [restore] restauración: no se pudo terminar.
        [prepare] preparación de la copia: no se pudo terminar.
       *[approve] aprobación del paquete: no se pudo terminar.
    }

journal.window.backup.status.activity.refused.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: no se pudo iniciar
        [rotate] cambio de la clave de recuperación: no se pudo iniciar
        [stop] desactivación de la copia de seguridad: no se pudo iniciar
        [restore] restauración: no se pudo iniciar
        [prepare] preparación de la copia: no se pudo iniciar
       *[approve] aprobación del paquete: no se pudo iniciar
    }

journal.window.backup.status.activity.refused.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: no se pudo iniciar.
        [rotate] cambio de la clave de recuperación: no se pudo iniciar.
        [stop] desactivación de la copia de seguridad: no se pudo iniciar.
        [restore] restauración: no se pudo iniciar.
        [prepare] preparación de la copia: no se pudo iniciar.
       *[approve] aprobación del paquete: no se pudo iniciar.
    }

journal.window.backup.status.activity.subscription.label =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: en espera de terminar en el portal de servicios
        [rotate] cambio de la clave de recuperación: en espera de terminar en el portal de servicios
        [stop] desactivación de la copia de seguridad: en espera de terminar en el portal de servicios
        [restore] restauración: en espera de terminar en el portal de servicios
        [prepare] preparación de la copia: en espera de terminar en el portal de servicios
       *[approve] aprobación del paquete: en espera de terminar en el portal de servicios
    }

journal.window.backup.status.activity.subscription.sentence =
    { $operation_kind ->
        [setup] configuración inicial de la copia de seguridad: en espera de terminar en el portal de servicios.
        [rotate] cambio de la clave de recuperación: en espera de terminar en el portal de servicios.
        [stop] desactivación de la copia de seguridad: en espera de terminar en el portal de servicios.
        [restore] restauración: en espera de terminar en el portal de servicios.
        [prepare] preparación de la copia: en espera de terminar en el portal de servicios.
       *[approve] aprobación del paquete: en espera de terminar en el portal de servicios.
    }

journal.window.backup.status.backup.off.superseded = la copia de seguridad está desactivada. otra copia de tu diario se hizo cargo de la copia de seguridad cifrada.

journal.window.backup.status.check.result.date.known.label =
    { $outcome ->
        [completed] se completó, { $recorded_at }
        [failed] falló, { $recorded_at }
        [never-recorded] no hay un intento completado registrado, { $recorded_at }
       *[could-not-run] no se pudo ejecutar, { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence =
    { $outcome ->
        [completed] se completó, { $recorded_at }.
        [failed] falló, { $recorded_at }.
        [never-recorded] no hay un intento completado registrado, { $recorded_at }.
       *[could-not-run] no se pudo ejecutar, { $recorded_at }.
    }

journal.window.backup.status.check.result.date.unknown.label =
    { $outcome ->
        [completed] se completó, no se conoce la fecha
        [failed] falló, no se conoce la fecha
        [never-recorded] no hay un intento completado registrado, no se conoce la fecha
       *[could-not-run] no se pudo ejecutar, no se conoce la fecha
    }

journal.window.backup.status.check.result.date.unknown.sentence =
    { $outcome ->
        [completed] se completó, no se conoce la fecha.
        [failed] falló, no se conoce la fecha.
        [never-recorded] no hay un intento completado registrado, no se conoce la fecha.
       *[could-not-run] no se pudo ejecutar, no se conoce la fecha.
    }

journal.window.backup.status.last.attempt.completed.date = tu última copia de seguridad terminó ({ $completed_at }).

journal.window.backup.status.paused.label.date = en pausa por ti, { $paused_at }

journal.window.backup.status.paused.on.date = pausaste la copia de seguridad ({ $paused_at }).

journal.window.backup.storage.user.backend = tu propio almacenamiento · { $storage_backend }

journal.window.backup.verification.parts.checked =
    { $parts_quantity ->
        [one] se revisó 1 de { $parts } parte de tu copia de seguridad.
        [many] se revisó 1 de { $parts } partes de tu copia de seguridad.
       *[other] se revisó 1 de { $parts } partes de tu copia de seguridad.
    }

journal.window.backup.verification.parts.checked.all = se revisó toda tu copia de seguridad esta semana.

journal.window.export.days.formatted = { $quantity ->
        [one] { $count } día
        [many] { $count } de días
       *[other] { $count } días
    }

journal.window.export.files.formatted = { $quantity ->
        [one] { $count } archivo
        [many] { $count } de archivos
       *[other] { $count } archivos
    }

journal.window.handoff.spl.relay.rejected.with.status = el servidor de retransmisión no pudo terminar de configurar tu red privada (error { $http_status }).

journal.window.import.body.facet.apple.ask.named = ¿guardar tus entrenamientos, tu sueño y otros datos del cuerpo en la faceta que llamaste { $facet_name }?

journal.window.import.body.facet.apple.files.named = esto archiva todo lo que contiene esta exportación en { $facet_name }, incluido lo que ya aparece en la vista de actividades. la vista previa indica cuántos de esos podrían moverse, como máximo.

journal.window.import.body.facet.shared.ask.named = ¿archivar tus entrenamientos bajo la faceta que nombraste { $facet_name }?

journal.window.import.body.facet.shared.files.named = esto archiva cada entrenamiento de esta descarga en { $facet_name }, incluidos los que ya aparecen en la vista de actividades. la vista previa indica cuántos de esos se moverían.

journal.window.import.consent.removal.again.apple.health.erase = cada exportación de Apple Health guarda todo tu historial, así que importarla otra vez vuelve a traer lo que esto borra.

journal.window.import.consent.removal.again.apple.health.move = cada exportación de Apple Health guarda todo tu historial, así que importarla otra vez vuelve a traer lo que esto elimina.

journal.window.import.consent.removal.again.oura.erase = la sincronización de Oura omite lo que borres aquí. para recuperarlo, solicita una sincronización para los días que abarcó la importación.

journal.window.import.consent.removal.again.oura.move = la sincronización de Oura omite lo que elimines aquí. para recuperarlo, solicita una sincronización para los días que abarcó la importación.

journal.window.import.consent.removal.again.strava.erase = importar otra vez una descarga de Strava vuelve a traer los entrenamientos que esto borra.

journal.window.import.consent.removal.again.strava.move = importar otra vez una descarga de Strava vuelve a traer los entrenamientos que esto elimina.

journal.window.import.consent.removal.multiple.erase =
    { $quantity ->
    [one] ¿borrar { $import_count } importación ahora?
    [many] ¿borrar { $import_count } importaciones ahora?
   *[other] ¿borrar { $import_count } importaciones ahora?
    }

journal.window.import.consent.removal.multiple.move =
    { $quantity ->
    [one] ¿eliminar { $import_count } importación?
    [many] ¿eliminar { $import_count } importaciones?
   *[other] ¿eliminar { $import_count } importaciones?
    }

journal.window.import.consent.removal.storage.total = tamaño total: { $storage }

journal.window.import.detail.content.attendees =
    { $quantity ->
    [one] { $count } asistente
    [many] { $count } asistentes
   *[other] { $count } asistentes
    }

journal.window.import.detail.content.duration.minutes = { $minutes } min

journal.window.import.detail.content.highlights =
    { $quantity ->
    [one] { $count } destacado
    [many] { $count } destacados
   *[other] { $count } destacados
    }

journal.window.import.detail.content.messages =
    { $quantity ->
    [one] { $count } mensaje
    [many] { $count } mensajes
   *[other] { $count } mensajes
    }

journal.window.import.detail.content.summary.count =
    { $quantity ->
    [one] { $source_name }, { $count } elemento
    [many] { $source_name }, { $count } elementos
   *[other] { $source_name }, { $count } elementos
    }

journal.window.import.detail.count.entities =
    { $quantity ->
    [one] { $count } entidad
    [many] { $count } entidades
   *[other] { $count } entidades
    }

journal.window.import.detail.count.entries =
    { $quantity ->
    [one] { $count } entrada
    [many] { $count } entradas
   *[other] { $count } entradas
    }

journal.window.import.detail.count.files =
    { $quantity ->
    [one] { $count } archivo
    [many] { $count } archivos
   *[other] { $count } archivos
    }

journal.window.import.detail.duration.completed.day = { $quantity ->
    [one] completada en { $count } día
    [many] completada en { $count } días
   *[other] completada en { $count } días
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
    [one] completada en { $count } hora
    [many] completada en { $count } horas
   *[other] completada en { $count } horas
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
    [one] completada en { $count } minuto
    [many] completada en { $count } minutos
   *[other] completada en { $count } minutos
    }

journal.window.import.detail.duration.completed.short = completada en menos de un minuto

journal.window.import.detail.duration.elapsed.day =
    { $quantity ->
    [one] { $count } día
    [many] { $count } días
   *[other] { $count } días
    }

journal.window.import.detail.duration.elapsed.hour =
    { $quantity ->
    [one] { $count } hora
    [many] { $count } horas
   *[other] { $count } horas
    }

journal.window.import.detail.duration.elapsed.minute =
    { $quantity ->
    [one] { $count } minuto
    [many] { $count } minutos
   *[other] { $count } minutos
    }

journal.window.import.detail.duration.elapsed.short = menos de un minuto

journal.window.import.detail.heading.timestamp = importación: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
        [one] 1 día de datos del cuerpo estaba oculto en el archivo comprimido, así que también está oculto en este diario.
        [many] { $count } días de datos del cuerpo estaban ocultos en el archivo comprimido, así que también están ocultos en este diario.
       *[other] { $count } días de datos del cuerpo estaban ocultos en el archivo comprimido, así que también están ocultos en este diario.
    }

journal.window.import.detail.merge.clock.hours =
    { $quantity ->
    [one] 1 hora de { $source } puede mostrarse a la hora equivocada: se guardó en una zona horaria distinta de la que este diario guarda para { $source }.
    [many] { $count } horas de { $source } pueden mostrarse a la hora equivocada: se guardaron en una zona horaria distinta de la que este diario guarda para { $source }.
   *[other] { $count } horas de { $source } pueden mostrarse a la hora equivocada: se guardaron en una zona horaria distinta de la que este diario guarda para { $source }.
    }

journal.window.import.detail.merge.clock.under.hour = menos de una hora de { $source } puede mostrarse a la hora equivocada: se guardó en una zona horaria distinta de la que este diario guarda para { $source }.

journal.window.import.detail.merge.copied =
    { $quantity ->
    [one] { $count } se copió
    [many] { $count } se copiaron
   *[other] { $count } se copiaron
    }

journal.window.import.detail.merge.errored =
    { $quantity ->
    [one] { $count } con error
    [many] { $count } con error
   *[other] { $count } con error
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
    [one] { $count } enlace de entidad omitido
    [many] { $count } enlaces de entidades omitidos
   *[other] { $count } enlaces de entidades omitidos
    }

journal.window.import.detail.merge.owner.collision = este diario pertenece a { $journal_owner }, y el diario importado identifica a { $archive_owner } como su propietario. el propietario de este diario no cambia; la otra persona entró como una entidad normal.

journal.window.import.detail.merge.owner.collision.staged = este diario pertenece a { $journal_owner } y el diario importado indica que pertenece a { $archive_owner }. este diario sigue siendo de la misma persona; se retuvieron los datos de la otra persona y no se agregaron.

journal.window.import.detail.merge.skipped =
    { $quantity ->
    [one] { $count } se omitió
    [many] { $count } se omitieron
   *[other] { $count } se omitieron
    }

journal.window.import.detail.merge.staged = { $quantity ->
        [one] { $count } retenida, no agregada
        [many] { $count } retenidas, no agregadas
       *[other] { $count } retenidas, no agregadas
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
        [one] { $count } entidad retenida más
        [many] { $count } entidades retenidas más
       *[other] { $count } entidades retenidas más
    }

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable =
    { $quantity ->
    [one] no se pudo extraer 1 página
    [many] no se pudieron extraer { $count } páginas
   *[other] no se pudieron extraer { $count } páginas
    }

journal.window.import.detail.preview.recordings =
    { $recording_quantity ->
    [one] { $day_quantity ->
        [one] { $recordings } segmento en { $days } día
        [many] { $recordings } segmento en { $days } días
       *[other] { $recordings } segmento en { $days } días
    }
    [many] { $day_quantity ->
        [one] { $recordings } segmentos en { $days } día
        [many] { $recordings } segmentos en { $days } días
       *[other] { $recordings } segmentos en { $days } días
    }
   *[other] { $day_quantity ->
        [one] { $recordings } segmentos en { $days } día
        [many] { $recordings } segmentos en { $days } días
       *[other] { $recordings } segmentos en { $days } días
    }
    }

journal.window.import.detail.provenance.importer = importador de { $source_type }

journal.window.import.detail.provenance.processed = procesado { $finished_at }

journal.window.import.guide.facebook.download = { $slot1 } te avisa cuando tus archivos están listos. descárgalos pronto, porque los enlaces vencen.

journal.window.import.guide.facebook.encrypted = los chats de { $slot1 } cifrados de extremo a extremo vienen en una descarga aparte. esta importación no puede traer ese { $slot2 }.

journal.window.import.guide.facebook.format = elige { $slot1 } como formato y todo el historial como rango de fechas. es posible que tengan otra opción seleccionada.

journal.window.import.guide.facebook.left = tu diario guarda copias pequeñas de las fotos de tus publicaciones y álbumes y, si lo eliges, de tus chats. esta importación no trae videos, mensajes de voz de { $slot1 } ni fotos de tamaño completo.

journal.window.import.guide.facebook.open = en { $slot1 }, abre la configuración y busca la opción para exportar tu información. elige exportarla a tu dispositivo.

journal.window.import.guide.facebook.several = si recibes más de un { $slot1 }, empieza con el que tiene tus publicaciones o chats. puedes agregarle los que solo tienen fotos y videos antes de iniciar la importación.

journal.window.import.guide.facebook.sign.in = tu diario no conserva el { $slot1 } después de importar. el que descargaste puede contener un inicio de sesión de { $slot2 } guardado, así que elimínalo cuando termines.

journal.window.import.guide.journal.archive.v2.heading = fusionar la exportación de otro diario

journal.window.import.guide.journal.archive.v2.intro = la fusión agrega contenido a este diario y no puede revertir nada.

journal.window.import.guide.journal.archive.v2.note = el .zip es una copia legible de tu diario. quítala de tus descargas cuando termine la fusión.

journal.window.import.guide.journal.archive.v2.step1 = en el otro diario, abre exportación para preparar una copia .zip completa.

journal.window.import.guide.journal.archive.v2.step2 = lleva ese archivo .zip a esta computadora y súbelo abajo.

journal.window.import.guide.journal.archive.v2.step3 = selecciona vista previa para revisar qué contiene y confirma para fusionarlo con este diario.

journal.window.import.guide.step.number = paso { $step_number }

journal.window.import.history.archive.left.out = { $quantity ->
    [one] { $count } entrada del archivo omitida
    [many] { $count } entradas del archivo omitidas
   *[other] { $count } entradas del archivo omitidas
    }

journal.window.import.history.archive.processing = { $quantity ->
    [one] { $count } pendiente de procesar
    [many] { $count } pendientes de procesar
   *[other] { $count } pendientes de procesar
    }

journal.window.import.history.archive.rejected =
    { $quantity ->
    [one] { $count } parte rechazada
    [many] { $count } partes rechazadas
   *[other] { $count } partes rechazadas
    }

journal.window.import.history.archive.remaining =
    { $quantity ->
    [one] { $count } por guardar
    [many] { $count } por guardar
   *[other] { $count } por guardar
    }

journal.window.import.history.archive.saved =
    { $quantity ->
    [one] { $count } parte guardada
    [many] { $count } partes guardadas
   *[other] { $count } partes guardadas
    }

journal.window.import.history.archive.unavailable =
    { $quantity ->
    [one] { $count } no disponible
    [many] { $count } no disponibles
   *[other] { $count } no disponibles
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
    [one] { $imports } importación, conteo no disponible.
    [many] { $imports } de importaciones, conteo no disponible.
   *[other] { $imports } importaciones, conteo no disponible.
}

journal.window.import.history.count.summary =
    { $import_quantity ->
    [one] { $entry_quantity ->
        [one] { $imports } importación, { $entries } entrada.
        [many] { $imports } importación, { $entries } entradas.
       *[other] { $imports } importación, { $entries } entradas.
    }
    [many] { $entry_quantity ->
        [one] { $imports } importaciones, { $entries } entrada.
        [many] { $imports } importaciones, { $entries } entradas.
       *[other] { $imports } importaciones, { $entries } entradas.
    }
   *[other] { $entry_quantity ->
        [one] { $imports } importaciones, { $entries } entrada.
        [many] { $imports } importaciones, { $entries } entradas.
       *[other] { $imports } importaciones, { $entries } entradas.
    }
    }

journal.window.import.history.load.more.count = { $total_quantity ->
    [one] { $shown_quantity ->
        [one] cargar más ({ $shown_count } de { $total_count } a la vista)
        [many] cargar más ({ $shown_count } de { $total_count } a la vista)
       *[other] cargar más ({ $shown_count } de { $total_count } a la vista)
    }
    [many] { $shown_quantity ->
        [one] cargar más ({ $shown_count } de { $total_count } a la vista)
        [many] cargar más ({ $shown_count } de { $total_count } a la vista)
       *[other] cargar más ({ $shown_count } de { $total_count } a la vista)
    }
   *[other] { $shown_quantity ->
        [one] cargar más ({ $shown_count } de { $total_count } a la vista)
        [many] cargar más ({ $shown_count } de { $total_count } a la vista)
       *[other] cargar más ({ $shown_count } de { $total_count } a la vista)
    }
    }

journal.window.import.history.stalled.import = estancada: sin actualizaciones en 10 minutos. id de importación: { $import_id }.

journal.window.import.journal.archive.confirm.action = fusionar con el diario

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
    [one] agrega { $days } día, personas, facetas e importaciones a este diario. esta fusión no se puede deshacer ni quitar como una sola importación. la configuración, las conexiones y la copia de seguridad de este diario quedan como están.
    [many] agrega { $days } días, personas, facetas e importaciones a este diario. esta fusión no se puede deshacer ni quitar como una sola importación. la configuración, las conexiones y la copia de seguridad de este diario quedan como están.
   *[other] agrega { $days } días, personas, facetas e importaciones a este diario. esta fusión no se puede deshacer ni quitar como una sola importación. la configuración, las conexiones y la copia de seguridad de este diario quedan como están.
}

journal.window.import.journal.archive.confirm.body.generic = agrega días, personas, facetas e importaciones a este diario. esta fusión no se puede deshacer ni quitar como una sola importación. la configuración, las conexiones y la copia de seguridad de este diario quedan como están.

journal.window.import.journal.archive.confirm.cancel = dejar por separado

journal.window.import.journal.archive.confirm.title = ¿fusionar esta exportación con tu diario?

journal.window.import.journal.archive.start.merge = iniciar fusión

journal.window.import.ox.detail.add.zip.adding = agregando las fotos de ese { $slot1 }…

journal.window.import.ox.detail.add.zip.button = agregar otro { $slot1 }

journal.window.import.ox.detail.add.zip.done = agregaste un { $slot1 } de fotos a esta importación.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } puede dividir una exportación en varios { $slot1 }. agrega aquí los que solo tienen fotos y videos antes de iniciar la importación.

journal.window.import.preview.apple.daily.totals =
    { $quantity ->
    [one] { $count } total diario
    [many] { $count } totales diarios
   *[other] { $count } totales diarios
    }

journal.window.import.preview.apple.left.out = { $quantity ->
    [one] { $count } tipo adicional omitido (ver resumen)
    [many] { $count } tipos adicionales omitidos (ver resumen)
   *[other] { $count } tipos adicionales omitidos (ver resumen)
    }

journal.window.import.preview.apple.logged =
    { $quantity ->
    [one] { $count } entrada registrada
    [many] { $count } entradas registradas
   *[other] { $count } entradas registradas
    }

journal.window.import.preview.apple.mindful =
    { $quantity ->
    [one] { $count } sesión de atención plena
    [many] { $count } sesiones de atención plena
   *[other] { $count } sesiones de atención plena
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
    [one] decir que sí puede mover hasta { $count } registro que ya aparece en la vista de actividades a la faceta de esta importación
    [many] decir que sí puede mover hasta { $count } de registros que ya aparecen en la vista de actividades a la faceta de esta importación
   *[other] decir que sí puede mover hasta { $count } registros que ya aparecen en la vista de actividades a la faceta de esta importación
}

journal.window.import.preview.apple.nights =
    { $quantity ->
    [one] { $count } noche compuesta a partir de etapas de sueño
    [many] { $count } noches compuestas a partir de etapas de sueño
   *[other] { $count } noches compuestas a partir de etapas de sueño
    }

journal.window.import.preview.apple.readings =
    { $quantity ->
    [one] { $count } medición
    [many] { $count } de mediciones
   *[other] { $count } mediciones
    }

journal.window.import.preview.apple.workouts =
    { $quantity ->
    [one] { $count } entrenamiento
    [many] { $count } entrenamientos
   *[other] { $count } entrenamientos
    }

journal.window.import.preview.archive.days =
    { $quantity ->
    [one] { $count } día
    [many] { $count } días
   *[other] { $count } días
    }

journal.window.import.preview.archive.left.out = { $quantity ->
    [one] { $count } omitido
    [many] { $count } omitidos
   *[other] { $count } omitidos
    }

journal.window.import.preview.archive.recording.bytes =
    { $quantity ->
    [one] { $count } byte de grabación
    [many] { $count } bytes de grabación
   *[other] { $count } bytes de grabación
    }

journal.window.import.preview.archive.saved =
    { $quantity ->
    [one] { $count } parte de audio ya guardada
    [many] { $count } partes de audio ya guardadas
   *[other] { $count } partes de audio ya guardadas
    }

journal.window.import.preview.archive.source.files =
    { $quantity ->
    [one] { $count } archivo fuente
    [many] { $count } archivos fuente
   *[other] { $count } archivos fuente
    }

journal.window.import.preview.date.range = { $first_date } a { $last_date }

journal.window.import.preview.skipped =
    { $quantity ->
    [one] { $count } se omitió
    [many] { $count } se omitieron
   *[other] { $count } se omitieron
    }

journal.window.import.preview.storage.available = se requieren unos { $needed } libres. hay { $free } disponibles

journal.window.import.preview.workouts.move.listed = { $quantity ->
    [one] { $count } entrenamiento que ya aparece en la vista de actividades se movería a la faceta de esta importación desde { $sources }
    [many] { $count } de entrenamientos que ya aparecen en la vista de actividades se moverían a la faceta de esta importación desde { $sources }
   *[other] { $count } entrenamientos que ya aparecen en la vista de actividades se moverían a la faceta de esta importación desde { $sources }
}

journal.window.import.progress.archive.left.out = { $quantity ->
    [one] { $count } omitido
    [many] { $count } omitidos
   *[other] { $count } omitidos
    }

journal.window.import.progress.archive.processed =
    { $quantity ->
    [one] se procesó { $count }
    [many] se procesaron { $count }
   *[other] se procesaron { $count }
    }

journal.window.import.progress.archive.processing =
    { $quantity ->
    [one] { $count } en espera del procesamiento
    [many] { $count } en espera del procesamiento
   *[other] { $count } en espera del procesamiento
    }

journal.window.import.progress.archive.remaining =
    { $quantity ->
    [one] { $count } todavía por guardar
    [many] { $count } todavía por guardar
   *[other] { $count } todavía por guardar
    }

journal.window.import.progress.archive.saved =
    { $quantity ->
    [one] { $count } parte de audio guardada
    [many] { $count } partes de audio guardadas
   *[other] { $count } partes de audio guardadas
    }

journal.window.import.progress.body.days = día { $days_done } de { $days_total }

journal.window.import.progress.completed.pages =
    { $quantity ->
    [one] se extrajo parcialmente (1 página no disponible)
    [many] se extrajo parcialmente ({ $count } páginas no disponibles)
   *[other] se extrajo parcialmente ({ $count } páginas no disponibles)
    }

journal.window.import.progress.completed.time = tardó { $elapsed_time }

journal.window.import.progress.count.entities =
    { $quantity ->
    [one] { $count } entidad
    [many] { $count } entidades
   *[other] { $count } entidades
    }

journal.window.import.progress.count.entities.found =
    { $quantity ->
    [one] { $count } entidad encontrada
    [many] { $count } entidades encontradas
   *[other] { $count } entidades encontradas
    }

journal.window.import.progress.count.entries =
    { $quantity ->
    [one] { $count } entrada
    [many] { $count } entradas
   *[other] { $count } entradas
    }

journal.window.import.progress.date.end = hasta { $last_date }

journal.window.import.progress.date.start = desde { $first_date }

journal.window.import.progress.items.ratio =
    { $total_quantity ->
    [one] { $processed }/{ $total } elemento
    [many] { $processed }/{ $total } elementos
   *[other] { $processed }/{ $total } elementos
    }

journal.window.import.progress.reading.source = leyendo { $source }…

journal.window.import.progress.repeat.document = importar otro documento

journal.window.import.progress.repeat.image = importar otra imagen

journal.window.import.progress.stage.saving = Guardando…

journal.window.import.progress.thinking.held = { $quantity ->
    [one] { $count } retenido · { $health_link_start }revisar en la página de estado{ $health_link_end }
    [many] { $count } de retenidos · { $health_link_start }revisar en la página de estado{ $health_link_end }
   *[other] { $count } retenidos · { $health_link_start }revisar en la página de estado{ $health_link_end }
}

journal.window.import.progress.thinking.ready =
    { $total_quantity ->
        [one] { $ready } de { $total } segmento disponible para buscar
        [many] { $ready } de { $total } segmentos disponibles para buscar
       *[other] { $ready } de { $total } segmentos disponibles para buscar
    }

journal.window.import.progress.thinking.unreadable =
    { $quantity ->
    [one] { $count } no se pudo revisar
    [many] { $count } no se pudieron revisar
   *[other] { $count } no se pudieron revisar
    }

journal.window.import.progress.thinking.waiting =
    { $quantity ->
    [one] { $count } en espera
    [many] { $count } en espera
   *[other] { $count } en espera
    }

journal.window.import.progress.time.elapsed = { $elapsed_time } transcurrido

journal.window.import.progress.time.hours.minutes = { $hours } h { $minutes } min

journal.window.import.progress.time.minutes.seconds = { $minutes } min { $seconds } s

journal.window.import.progress.time.seconds = { $seconds } s

journal.window.import.progress.time.stage.total = { $stage_time } ({ $total_time } en total)

journal.window.import.removal.date.imported = fecha de importación: { $day }

journal.window.import.removal.items.body.day = datos del cuerpo de { $day }

journal.window.import.removal.items.body.span = datos del cuerpo de { $first_day } a { $last_day }

journal.window.import.removal.items.originals =
    { $quantity ->
    [one] el archivo original que conservó
    [many] los { $original_count } archivos originales que conservó
   *[other] los { $original_count } archivos originales que conservó
    }

journal.window.import.removal.items.segment.day =
    { $quantity ->
    [one] { $segment_count } segmento de { $day }
    [many] { $segment_count } segmentos de { $day }
   *[other] { $segment_count } segmentos de { $day }
    }

journal.window.import.removal.items.segment.span =
    { $quantity ->
    [one] { $segment_count } segmento de { $first_day } a { $last_day }
    [many] { $segment_count } segmentos de { $first_day } a { $last_day }
   *[other] { $segment_count } segmentos de { $first_day } a { $last_day }
    }

journal.window.import.removal.items.workout.day =
    { $quantity ->
    [one] { $workout_count } entrenamiento de { $day }
    [many] { $workout_count } entrenamientos de { $day }
   *[other] { $workout_count } entrenamientos de { $day }
    }

journal.window.import.removal.items.workout.span =
    { $quantity ->
    [one] { $workout_count } entrenamiento de { $first_day } a { $last_day }
    [many] { $workout_count } entrenamientos de { $first_day } a { $last_day }
   *[other] { $workout_count } entrenamientos de { $first_day } a { $last_day }
    }

journal.window.import.removal.receipt.erased.import = importación borrada de tu diario

journal.window.import.removal.receipt.erased.imports =
    { $quantity ->
    [one] se borró { $import_count } importación de tu diario
    [many] se borraron { $import_count } importaciones de tu diario
   *[other] se borraron { $import_count } importaciones de tu diario
    }

journal.window.import.removal.receipt.gone.more =
    { $quantity ->
    [one] { $no_longer_listed } más ya no aparece.
    [many] { $no_longer_listed } más ya no aparecen.
   *[other] { $no_longer_listed } más ya no aparecen.
    }

journal.window.import.removal.receipt.import.erase.failed = no se pudo borrar esa importación

journal.window.import.removal.receipt.import.recover.failed = no se pudo recuperar esa importación

journal.window.import.removal.receipt.marked =
    { $quantity ->
    [one] { $marked_count } no se pudo mover y está marcada abajo.
    [many] { $marked_count } no se pudieron mover y están marcadas abajo.
   *[other] { $marked_count } no se pudieron mover y están marcadas abajo.
    }

journal.window.import.removal.receipt.moved.imports =
    { $quantity ->
    [one] se movió { $import_count } importación a la papelera
    [many] se movieron { $import_count } importaciones a la papelera
   *[other] se movieron { $import_count } importaciones a la papelera
    }

journal.window.import.removal.receipt.none.erased.note =
    { $quantity ->
    [one] búscala abajo o en la papelera.
    [many] búscalas abajo o en la papelera.
   *[other] búscalas abajo o en la papelera.
    }

journal.window.import.removal.receipt.none.gone =
    { $quantity ->
    [one] ya no aparece aquí.
    [many] ya no aparecen aquí.
   *[other] ya no aparecen aquí.
    }

journal.window.import.removal.receipt.none.still =
    { $quantity ->
    [one] { $still_listed } sigue en tu diario, marcada abajo.
    [many] { $still_listed } siguen en tu diario, marcadas abajo.
   *[other] { $still_listed } siguen en tu diario, marcadas abajo.
    }

journal.window.import.removal.receipt.others.gone =
    { $quantity ->
    [one] la otra ya no aparece aquí.
    [many] las otras ya no aparecen aquí.
   *[other] las otras ya no aparecen aquí.
    }

journal.window.import.removal.receipt.part.erased.note =
    { $quantity ->
    [one] la otra no se borró. búscala abajo o en la papelera.
    [many] las otras no se borraron. búscalas abajo o en la papelera.
   *[other] las otras no se borraron. búscalas abajo o en la papelera.
    }

journal.window.import.removal.receipt.part.recovered.note =
    { $quantity ->
    [one] la otra sigue en la papelera. puedes volver a intentarlo desde ahí.
    [many] las otras siguen en la papelera. puedes volver a intentarlo desde ahí.
   *[other] las otras siguen en la papelera. puedes volver a intentarlo desde ahí.
    }

journal.window.import.removal.receipt.partial.erase =
    { $quantity ->
    [one] { $completed_quantity ->
        [one] se borró { $completed_count } de { $import_count }
        [many] se borraron { $completed_count } de { $import_count }
       *[other] se borraron { $completed_count } de { $import_count }
    }
    [many] { $completed_quantity ->
        [one] se borró { $completed_count } de { $import_count }
        [many] se borraron { $completed_count } de { $import_count }
       *[other] se borraron { $completed_count } de { $import_count }
    }
   *[other] { $completed_quantity ->
        [one] se borró { $completed_count } de { $import_count }
        [many] se borraron { $completed_count } de { $import_count }
       *[other] se borraron { $completed_count } de { $import_count }
    }
    }

journal.window.import.removal.receipt.partial.move =
    { $quantity ->
    [one] { $completed_quantity ->
        [one] se movió { $completed_count } de { $import_count } a la papelera
        [many] se movieron { $completed_count } de { $import_count } a la papelera
       *[other] se movieron { $completed_count } de { $import_count } a la papelera
    }
    [many] { $completed_quantity ->
        [one] se movió { $completed_count } de { $import_count } a la papelera
        [many] se movieron { $completed_count } de { $import_count } a la papelera
       *[other] se movieron { $completed_count } de { $import_count } a la papelera
    }
   *[other] { $completed_quantity ->
        [one] se movió { $completed_count } de { $import_count } a la papelera
        [many] se movieron { $completed_count } de { $import_count } a la papelera
       *[other] se movieron { $completed_count } de { $import_count } a la papelera
    }
    }

journal.window.import.removal.receipt.partial.recover =
    { $quantity ->
    [one] { $completed_quantity ->
        [one] se recuperó { $completed_count } de { $import_count }
        [many] se recuperaron { $completed_count } de { $import_count }
       *[other] se recuperaron { $completed_count } de { $import_count }
    }
    [many] { $completed_quantity ->
        [one] se recuperó { $completed_count } de { $import_count }
        [many] se recuperaron { $completed_count } de { $import_count }
       *[other] se recuperaron { $completed_count } de { $import_count }
    }
   *[other] { $completed_quantity ->
        [one] se recuperó { $completed_count } de { $import_count }
        [many] se recuperaron { $completed_count } de { $import_count }
       *[other] se recuperaron { $completed_count } de { $import_count }
    }
    }

journal.window.import.removal.receipt.recovered.import = importación recuperada

journal.window.import.removal.receipt.recovered.imports =
    { $quantity ->
    [one] { $import_count } importación recuperada
    [many] { $import_count } importaciones recuperadas
   *[other] { $import_count } importaciones recuperadas
    }

journal.window.import.removal.receipt.still =
    { $quantity ->
    [one] { $still_listed } no se pudo mover y sigue en tu diario, marcada abajo.
    [many] { $still_listed } no se pudieron mover y siguen en tu diario, marcadas abajo.
   *[other] { $still_listed } no se pudieron mover y siguen en tu diario, marcadas abajo.
    }

journal.window.import.removal.shared.erase =
    { $quantity ->
    [one] parte de lo que trajo correspondiente a 1 día se queda y no se borra, porque una importación anterior de tu diario lo trajo primero. va con esa importación.
    [many] parte de lo que trajo correspondiente a { $shared_days } días se queda y no se borra, porque una importación anterior de tu diario lo trajo primero. va con esa importación.
   *[other] parte de lo que trajo correspondiente a { $shared_days } días se queda y no se borra, porque una importación anterior de tu diario lo trajo primero. va con esa importación.
    }

journal.window.import.removal.shared.move =
    { $quantity ->
    [one] parte de lo que trajo correspondiente a 1 día se queda, porque una importación anterior de tu diario lo trajo primero. va con esa importación.
    [many] parte de lo que trajo correspondiente a { $shared_days } días se queda, porque una importación anterior de tu diario lo trajo primero. va con esa importación.
   *[other] parte de lo que trajo correspondiente a { $shared_days } días se queda, porque una importación anterior de tu diario lo trajo primero. va con esa importación.
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
    [one] el segmento de ellas que ya estaba por separado en la papelera se borra con ellas.
    [many] los { $waiting_segments } segmentos de ellas que ya estaban por separado en la papelera se borran con ellas.
   *[other] los { $waiting_segments } segmentos de ellas que ya estaban por separado en la papelera se borran con ellas.
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
    [one] el segmento de ella que ya estaba por separado en la papelera se borra con ella.
    [many] los { $waiting_segments } segmentos de ella que ya estaban por separado en la papelera se borran con ella.
   *[other] los { $waiting_segments } segmentos de ella que ya estaban por separado en la papelera se borran con ella.
    }

journal.window.import.response.error.add.already.there = las fotos de ese { $slot1 } ya están agregadas.

journal.window.import.response.error.add.encrypted.chats = ese { $slot1 } contiene tus chats cifrados, que se descargan por separado. todavía no se pueden importar.

journal.window.import.response.error.add.holds.records = ese { $slot1 } tiene publicaciones, chats u otra actividad, así que debes importarlo por separado. las fotos que contenga y que correspondan a esta importación no se pueden agregar.

journal.window.import.response.error.add.no.space = no hay espacio suficiente en la computadora donde se ejecuta tu diario para agregar ese { $slot1 }. libera espacio y agrégalo de nuevo.

journal.window.import.response.error.add.none.wanted = ninguna de las fotos de ese { $slot1 } corresponde a las publicaciones y los chats que elegiste importar.

journal.window.import.response.error.add.not.waiting = ese { $slot1 } no se agregó porque esta importación se inició, se descartó o se modificó en otro lugar. vuelve a tus importaciones para ver qué hay ahora.

journal.window.import.response.error.add.several.folders = ese { $slot1 } contiene más de una descarga, así que no se agregó nada. agrega cada { $slot1 } tal como te lo dio { $slot2 }.

journal.window.import.response.error.add.too.large = con ese { $slot1 }, esta importación sería demasiado grande. elige aquí un período más corto y vuelve a agregar ese { $slot1 }, o inicia la importación con lo que ya hay aquí.

journal.window.import.response.error.add.unreadable = no se pudo leer ese { $slot1 } o las fotos que se necesitan de él. descárgalo de nuevo y luego agrégalo aquí.

journal.window.import.selection.additional =
    { $quantity ->
    [one] y { $additional_count } más
    [many] y { $additional_count } más
   *[other] y { $additional_count } más
    }

journal.window.import.selection.count =
    { $quantity ->
    [one] { $selected_count } seleccionada
    [many] { $selected_count } seleccionadas
   *[other] { $selected_count } seleccionadas
    }

journal.window.import.selection.file.name = seleccionar { $file_name }

journal.window.import.source.facebook.description = publicaciones, comentarios, eventos y chats de una exportación de { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = elige el { $slot2 } de tu exportación de { $slot1 }

journal.window.import.transfer.discard.action = descartar carga

journal.window.import.transfer.discard.body.device = se descartarán los { $sent } que ya se subieron a tu diario, así que tendrás que empezar la carga otra vez. nada cambia en tu { $device }.

journal.window.import.transfer.discard.body.empty = se detendrá esta carga y tendrás que iniciarla de nuevo. nada cambia en tu dispositivo.

journal.window.import.transfer.discard.body.generic = se descartarán los { $sent } que ya se subieron a tu diario, así que tendrás que empezar la carga otra vez. nada cambia en tu dispositivo.

journal.window.import.transfer.discard.keep.paused = conservar carga en pausa

journal.window.import.transfer.discard.keep.uploading = seguir subiendo

journal.window.import.transfer.discard.title = ¿descartar esta carga?

journal.window.import.upload.accepted.formats = acepta { $formats }

journal.window.import.upload.duplicate.running = esta importación ya está en curso.

journal.window.import.upload.duplicate.running.named = esta importación ya está en curso como { $import_id }.

journal.window.import.upload.duplicate.saved = este archivo ya estaba preparado.

journal.window.import.upload.duplicate.saved.named = este archivo ya estaba preparado como { $import_id }.

journal.window.import.upload.saved.named = { $name }: se guardó

journal.window.import.upload.saved.setup.unconfirmed = { $name }: se guardó, pero no se pudo confirmar la configuración de la importación. revisa tus importaciones antes de volver a elegir la carpeta.

journal.window.backup.copy.action.labels.backup.now = hacer una copia de seguridad ahora

journal.window.backup.copy.action.labels.cancel = cancelar

journal.window.backup.copy.action.labels.change.destination = cambiar destino

journal.window.backup.copy.action.labels.check.cleanup = revisar de nuevo

journal.window.backup.copy.action.labels.cleanup.blocked = no se confirmó que una tarea del diario haya terminado de detenerse. debe detenerse para continuar con la copia de seguridad.

journal.window.backup.copy.action.labels.cleanup.checking = revisando la disponibilidad de la copia de seguridad

journal.window.backup.copy.action.labels.cleanup.contended = vuelve a revisar en un momento.

journal.window.backup.copy.action.labels.cleanup.waiting = las acciones de copia de seguridad están en espera

journal.window.backup.copy.action.labels.enable = activar la copia de seguridad

journal.window.backup.copy.action.labels.finish.cleanup = terminar de detener la copia de seguridad

journal.window.backup.copy.action.labels.finish.task = terminar de detener la tarea

journal.window.backup.copy.action.labels.finishing.cleanup = deteniendo la copia de seguridad…

journal.window.backup.copy.action.labels.finishing.task = deteniendo la tarea…

journal.window.backup.copy.action.labels.pause = pausar la copia de seguridad

journal.window.backup.copy.action.labels.resume = reanudar la copia de seguridad

journal.window.backup.copy.action.labels.rotate.key = reemplazar la clave de recuperación

journal.window.backup.copy.action.labels.save.destination = guardar destino

journal.window.backup.copy.action.labels.save.retention = guardar estos números

journal.window.backup.copy.action.labels.start = empezar

journal.window.backup.copy.action.labels.teardown = desactivar y eliminar la copia de seguridad

journal.window.backup.copy.action.labels.try.again = reintentar

journal.window.backup.copy.action.labels.understand = entiendo

journal.window.backup.copy.action.labels.view.key = ver la clave de recuperación

journal.window.backup.copy.brand.lock = tu diario es siempre privado, solo tuyo.

journal.window.backup.copy.confirm.escape = ver la clave otra vez

journal.window.backup.copy.confirm.prompt = escribe la clave de recuperación que acabas de anotar.

journal.window.backup.copy.destination.edit.checking = revisando el destino…

journal.window.backup.copy.destination.edit.confirm.action = usar el nuevo destino

journal.window.backup.copy.destination.edit.confirm.days.unavailable = ahora no se puede revisar cuántos días de tu diario existen solo en esa copia de seguridad.

journal.window.backup.copy.destination.edit.confirm.lead = tu copia de seguridad actual queda intacta donde está. al cambiar, tu diario ya no guardará copias ahí ni restaurará desde ahí.

journal.window.backup.copy.destination.edit.confirm.title = ¿hacer una copia de seguridad en otro lugar?

journal.window.backup.copy.destination.edit.keep.hint = deja las dos vacías para conservar las credenciales que usas ahora.

journal.window.backup.copy.destination.edit.lead = cambia el repositorio, las credenciales o las dos cosas. tu clave de recuperación sigue igual.

journal.window.backup.copy.destination.edit.no.change = ese ya es tu destino.

journal.window.backup.copy.destination.edit.partial.credentials = escribe las dos, o deja las dos vacías para conservar las credenciales que usas ahora.

journal.window.backup.copy.destination.edit.refusals.auth.failed = el destino rechazó las credenciales, así que no se guardó nada. revísalas y vuelve a intentarlo.

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = estas credenciales no pueden abrir un bucket con ese nombre, así que no se guardó nada. revisa el nombre del bucket en el repositorio.

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = ese ya es tu destino.

journal.window.backup.copy.destination.edit.refusals.locked = la copia de seguridad está ocupada. no se guardó nada. vuelve a intentarlo en un momento.

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = ya hay una copia de seguridad ahí que tu clave de recuperación no puede abrir, así que no se guardó nada. elige otro destino.

journal.window.backup.copy.destination.edit.refusals.timeout = el destino no respondió a tiempo, así que no se guardó nada. revisa el repositorio y las credenciales, y vuelve a intentarlo.

journal.window.backup.copy.destination.edit.refusals.unreachable = no se pudo abrir el destino, así que no se guardó nada. revisa el repositorio y las credenciales, y vuelve a intentarlo.

journal.window.backup.copy.destination.edit.saved.credentials = guardado. las nuevas credenciales abren tu copia de seguridad.

journal.window.backup.copy.destination.edit.saved.existing = guardado. tu diario puede abrir el almacenamiento de copias de seguridad que ya está ahí, así que usará ese. guardar no revisa si hay una copia completa adentro, así que conserva cualquier otra copia que tengas.

journal.window.backup.copy.destination.edit.saved.new = guardado. todavía no había una copia de seguridad ahí, así que tu diario configuró una nueva.

journal.window.backup.copy.destination.field.labels.access.key.id = id de clave de acceso

journal.window.backup.copy.destination.field.labels.b2.application.key = clave de aplicación

journal.window.backup.copy.destination.field.labels.b2.key.id = id de clave

journal.window.backup.copy.destination.field.labels.backend = tipo de almacenamiento

journal.window.backup.copy.destination.field.labels.repository = repositorio

journal.window.backup.copy.destination.field.labels.secret.access.key = clave de acceso secreta

journal.window.backup.copy.destination.modes.byo.desc = tu bucket, tus credenciales. lo predeterminado.

journal.window.backup.copy.destination.modes.byo.note = { $slot1 } nunca interviene en el proceso.

journal.window.backup.copy.destination.modes.byo.title = tuyo

journal.window.backup.copy.destination.modes.hosted.cta = configurar la copia de seguridad →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } opera por ti la parte fuera del dispositivo.

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } solo guarda una copia que se cifra en tu dispositivo antes de enviarse.

journal.window.backup.copy.destination.modes.hosted.title = operado por { $slot1 }

journal.window.backup.copy.destination.object.lock.summary = notas de configuración del bucket

journal.window.backup.copy.destination.object.lock.warning = no actives Object Lock en modo Compliance en el bucket. choca con la depuración de la copia de seguridad y la limpieza del bloqueo. si necesitas inmutabilidad, usa el modo Governance.

journal.window.backup.copy.destination.reason.labels.auth.failed = el destino rechazó la clave o las credenciales. revisa los detalles del destino y vuelve a intentarlo.

journal.window.backup.copy.destination.reason.labels.bucket.not.found = estas credenciales no pueden abrir un bucket con ese nombre. revisa que el repositorio use el nombre del bucket, no el de tu clave de almacenamiento. si el bucket todavía no existe, créalo primero con tu proveedor de almacenamiento.

journal.window.backup.copy.destination.reason.labels.locked = el destino está ocupado. vuelve a intentarlo en un momento.

journal.window.backup.copy.destination.reason.labels.repo.exists = se puede conectar con el destino y ya está configurado.

journal.window.backup.copy.destination.reason.labels.repo.missing = se puede conectar con el destino y falta configurarlo.

journal.window.backup.copy.destination.reason.labels.timeout = el destino tardó demasiado en responder. vuelve a intentarlo en un momento.

journal.window.backup.copy.destination.reason.labels.unreachable = no se pudo conectar con el destino. revisa la ubicación de la copia de seguridad y vuelve a intentarlo.

journal.window.backup.copy.destination.repository.hint = el repositorio de restic para tu bucket, por ejemplo { $slot1 }

journal.window.backup.copy.educate.stakes = para restaurar necesitas tu clave de recuperación y una de dos cosas: tus datos de almacenamiento o iniciar sesión en el portal de servicios. si pierdes la clave, nadie puede restaurar tu copia de seguridad. ni { $slot1 }.

journal.window.backup.copy.error.intro = no se pudo terminar. vuelve a intentarlo y, si vuelve a pasar, pide ayuda.

journal.window.backup.copy.hosted.location.detail.summary = ubicación exacta del almacenamiento

journal.window.backup.copy.hosted.location.label = almacenamiento que opera { $slot1 }

journal.window.backup.copy.hosted.manage.label = administrar tu copia de seguridad en el portal de servicios →

journal.window.backup.copy.hosted.setup.hint = esto configura la copia de seguridad cifrada, operada por { $slot1 }. termina de activarla en el portal de servicios que se abre y vuelve aquí. tu diario se queda en tu dispositivo; solo la copia cifrada va al almacenamiento que opera { $slot2 }, y { $slot3 } nunca puede leerla.

journal.window.backup.copy.intro.bullets.item1 = cifrada en tu dispositivo antes de salir

journal.window.backup.copy.intro.bullets.item2 = opcional, siempre

journal.window.backup.copy.intro.bullets.item3 = eliminar en cualquier momento

journal.window.backup.copy.intro.optional = tu diario vive en tu dispositivo; la copia de seguridad es opcional.

journal.window.backup.copy.intro.steps = vas a guardar una clave de recuperación y luego eliges dónde vive tu copia de seguridad cifrada. restaurar requiere esa clave y una cosa más: los detalles de tu almacenamiento, o un inicio de sesión en el portal de servicios si { $slot1 } opera tu almacenamiento.

journal.window.backup.copy.intro.subtitle = haz una copia cifrada de tu diario en un lugar seguro. solo tú puedes leerla.

journal.window.backup.copy.intro.title = copia de seguridad cifrada

journal.window.backup.copy.key.clipboard.caveat = copiar pone tu clave de recuperación en el portapapeles. límpialo después de guardarla.

journal.window.backup.copy.key.continue = continuar

journal.window.backup.copy.key.copy.failed = no se pudo copiar tu clave de recuperación. guárdala en un archivo o anótala antes de continuar.

journal.window.backup.copy.key.copy.label = copiar

journal.window.backup.copy.key.pm.caution = guarda tu clave de recuperación solo en un gestor de contraseñas en el que confíes. { $slot1 } no recomienda uno en particular.

journal.window.backup.copy.key.save.failed = no se pudo guardar tu clave de recuperación. cópiala o anótala antes de continuar.

journal.window.backup.copy.key.save.key = guardar la clave de recuperación

journal.window.backup.copy.key.theft.honesty = cualquiera con tu clave de recuperación puede leer todo en tu copia de seguridad. guárdala como una contraseña maestra.

journal.window.backup.copy.management.destructive.action = desactivar y eliminar la copia de seguridad

journal.window.backup.copy.management.destructive.caption = esto elimina tu copia de seguridad cifrada y deja de crear copias nuevas. tu diario queda intacto.

journal.window.backup.copy.management.pause.caption = detiene las copias de seguridad, las revisiones por muestreo, la limpieza y el traslado de contenido multimedia hasta que reanudes. tu copia, tus claves y el historial quedan intactos.

journal.window.backup.copy.management.pause.title = pausar la copia de seguridad

journal.window.backup.copy.management.paused.body = no se ejecuta ninguna copia de seguridad hasta que reanudes. tu copia de seguridad queda como estaba.

journal.window.backup.copy.management.paused.hosted.note = pausar no desactiva la copia de seguridad cifrada en el portal de servicios.

journal.window.backup.copy.management.paused.title = la copia de seguridad está en pausa

journal.window.backup.copy.management.retention.hint = tu diario conserva la copia más reciente de cada hora, día, semana y mes, hasta estos números. la limpieza puede quitar el resto.

journal.window.backup.copy.management.retention.labels.daily = diaria

journal.window.backup.copy.management.retention.labels.hourly = por hora

journal.window.backup.copy.management.retention.labels.monthly = mensual

journal.window.backup.copy.management.retention.labels.weekly = semanal

journal.window.backup.copy.management.rotate.key.caption = una vez que reemplaces tu clave, la anterior deja de restaurar tu copia de seguridad. no la necesitas para crear una nueva aquí. tu copia de seguridad queda intacta y la siguiente solo agrega lo nuevo. si dejaste una en un almacenamiento anterior, conserva la clave que tenías entonces.

journal.window.backup.copy.management.rotate.key.summary = reemplazar tu clave de recuperación

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = no se conoce el último intento de copia de seguridad.

journal.window.backup.copy.management.status.labels.backup.history.note = este es un resultado anterior. no confirma qué hay guardado en el destino actual de tu copia de seguridad ni si se ha verificado.

journal.window.backup.copy.management.status.labels.backup.history.unknown = no se conoce la última copia de seguridad exitosa.

journal.window.backup.copy.management.status.labels.destination = dónde se guarda tu copia de seguridad

journal.window.backup.copy.management.status.labels.disabled = desactivada

journal.window.backup.copy.management.status.labels.enabled = activada

journal.window.backup.copy.management.status.labels.last.backup = último intento de copia de seguridad

journal.window.backup.copy.management.status.labels.last.prune = última limpieza

journal.window.backup.copy.management.status.labels.last.successful.backup = última copia de seguridad exitosa

journal.window.backup.copy.management.status.labels.last.verification = última revisión por muestreo

journal.window.backup.copy.management.status.labels.not.available = todavía no está disponible

journal.window.backup.copy.management.status.labels.not.yet = todavía no

journal.window.backup.copy.management.status.labels.retention = cuántas copias conservar

journal.window.backup.copy.management.status.labels.setup = configurar tu clave de recuperación

journal.window.backup.copy.management.teardown.confirm.prompt = escribe delete para confirmar

journal.window.backup.copy.management.teardown.gate.unavailable.lead = tu diario no pudo revisar si hay originales anteriores solo en esta copia de seguridad. antes de eliminar nada, volverá a revisar y se detendrá si encuentra alguno que podría estar solo ahí o si sigue sin poder revisar. si no, esto elimina tu copia de seguridad cifrada y detiene las copias nuevas, aunque versiones anteriores o copias bloqueadas pueden quedarse con tu proveedor de almacenamiento hasta que las quites ahí. tu diario queda intacto.

journal.window.backup.copy.management.teardown.gate.zero.lead = esto elimina tu copia de seguridad cifrada y deja de crear copias nuevas. es posible que tu proveedor de almacenamiento conserve versiones anteriores o copias bloqueadas hasta que las elimines allí. tu diario queda intacto.

journal.window.backup.copy.management.teardown.restore.first.action = restaurar primero los originales antiguos

journal.window.backup.copy.offload.action.error = el traslado de contenido multimedia no pudo terminar eso. vuelve a intentarlo y pide ayuda si vuelve a pasar.

journal.window.backup.copy.offload.actions.check.preparation = revisar la preparación

journal.window.backup.copy.offload.actions.disable = desactivar el traslado de contenido multimedia

journal.window.backup.copy.offload.actions.enable = activar el traslado de contenido multimedia

journal.window.backup.copy.offload.actions.prepare = preparar copias

journal.window.backup.copy.offload.actions.restore.day = restaurar este día

journal.window.backup.copy.offload.actions.review.originals = revisar los originales

journal.window.backup.copy.offload.actions.save = guardar límites

journal.window.backup.copy.offload.backup.only.label = conservado solo en la copia de seguridad

journal.window.backup.copy.offload.disable.note = deja de mostrar los originales antiguos que se pueden quitar. los originales antiguos que ya están en la copia de seguridad se quedan donde están.

journal.window.backup.copy.offload.enable.hint = elige cuánto contenido multimedia anterior puede salir de la computadora de tu diario una vez que pase una revisión por muestreo de la copia de seguridad.

journal.window.backup.copy.offload.invalid.limits = escribe un número positivo para cada límite y luego vuelve a guardar.

journal.window.backup.copy.offload.labels.budget.gb = límite de contenido multimedia original

journal.window.backup.copy.offload.labels.budget.short = límite

journal.window.backup.copy.offload.labels.days = días trasladados

journal.window.backup.copy.offload.labels.device.free = espacio libre

journal.window.backup.copy.offload.labels.device.total = espacio total

journal.window.backup.copy.offload.labels.floor.gb = mínimo de espacio libre

journal.window.backup.copy.offload.labels.floor.short = mínimo

journal.window.backup.copy.offload.labels.known = contado hasta ahora

journal.window.backup.copy.offload.labels.last.completed = última finalización

journal.window.backup.copy.offload.labels.last.offload = último traslado

journal.window.backup.copy.offload.labels.last.restore = última restauración

journal.window.backup.copy.offload.labels.last.verify = última revisión por muestreo

journal.window.backup.copy.offload.labels.raw.media = contenido multimedia original en la computadora de tu diario

journal.window.backup.copy.offload.labels.under.one.mib = menos de 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = no se pudo leer parte del registro de lo que hay en tu copia de seguridad. estos días pueden guardar más de lo que se muestra.

journal.window.backup.copy.offload.messages.empty.days = todavía no hay contenido multimedia trasladado.

journal.window.backup.copy.offload.messages.incomplete = algunos totales de contenido multimedia no están disponibles.

journal.window.backup.copy.offload.messages.saved = guardado

journal.window.backup.copy.offload.not.ready = activa la copia de seguridad cifrada y confirma tu clave de recuperación antes de usar el traslado de contenido multimedia.

journal.window.backup.copy.offload.paused.enable.note = reanuda la copia de seguridad para activar el traslado de contenido multimedia.

journal.window.backup.copy.offload.paused.note = el traslado de contenido multimedia está en pausa junto con la copia de seguridad. no sale contenido multimedia de la computadora de tu diario hasta que reanudes.

journal.window.backup.copy.offload.preparation.checking = revisando la preparación…

journal.window.backup.copy.offload.preparation.failed = la preparación necesita atención. mira el último resultado del traslado.

journal.window.backup.copy.offload.preparation.finished = mira el último resultado del traslado y los originales propuestos.

journal.window.backup.copy.offload.preparation.pending = no hay un resultado final disponible. revisa de nuevo.

journal.window.backup.copy.offload.preparation.unavailable = ahora no se puede confirmar la preparación. revisa de nuevo antes de empezar otra.

journal.window.backup.copy.offload.prepare.hint = prepara copias cifradas para revisar. elige qué originales quitar en la vista de originales.

journal.window.backup.copy.offload.reason.unavailable = la razón no está disponible aquí.

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = tu diario no puede saber en qué copia de seguridad están algunos archivos, así que no los restauró.

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = la clave que usa tu diario no pudo abrir tu copia de seguridad.

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = tu copia de seguridad no está configurada, así que no se puede restaurar nada.

journal.window.backup.copy.offload.restore.reason.labels.failed = la restauración multimedia se detuvo antes de terminar.

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = falta espacio libre en la computadora de tu diario para restaurar contenido multimedia.

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = no se pudo leer parte del registro de lo que hay en tu copia de seguridad, así que tu diario no puede saber qué restaurar.

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = no se pudo leer la copia de seguridad del contenido multimedia trasladado por una versión anterior de tu diario, así que no se restauró.

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = no se pudo revisar en tu copia de seguridad el contenido multimedia que trasladó una versión anterior de tu diario. por eso no se restauró.

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = la copia de seguridad del contenido multimedia trasladado por una versión anterior de tu diario no coincidió con su registro, así que no se restauró.

journal.window.backup.copy.offload.restore.reason.labels.locked = tu diario o tu copia de seguridad estaban ocupados, así que se detuvo la restauración del contenido multimedia. vuelve a intentarlo en unos minutos y, si vuelve a pasar, pide ayuda.

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = la restauración del contenido multimedia terminó, pero todavía faltaba un archivo.

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = no hay nada que restaurar de ese día.

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = tu diario no pudo encontrar tu copia de seguridad en su destino.

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = ya hay un archivo distinto donde va parte de este contenido multimedia, así que se conservó ese archivo y no se restauró el de la copia de seguridad.

journal.window.backup.copy.offload.restore.reason.labels.restore.held = tu diario no pudo seguir con la restauración del contenido multimedia.

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = esta vez no se pudo devolver parte del contenido multimedia a tu diario y no se puso nada en su lugar, así que vuelve a intentarlo más tarde.

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = la grabación a la que pertenecen algunos archivos ya no está en tu diario, así que no se restauraron.

journal.window.backup.copy.offload.restore.reason.labels.timeout = tu copia de seguridad tardó demasiado en responder, así que se detuvo la restauración.

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = el contenido multimedia restaurado no coincidió con la suma de verificación de la copia de seguridad.

journal.window.backup.copy.offload.restore.report.dispositions.already.present = ya está en tu diario

journal.window.backup.copy.offload.restore.report.dispositions.conflict = se conservó el archivo existente

journal.window.backup.copy.offload.restore.report.dispositions.published = restaurado

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = no se intentó

journal.window.backup.copy.offload.restore.report.dispositions.unverified = resultado no confirmado

journal.window.backup.copy.offload.restore.report.files = resultados de archivos

journal.window.backup.copy.offload.restore.report.held = todavía necesita atención

journal.window.backup.copy.offload.result.labels.error = falló

journal.window.backup.copy.offload.result.labels.ok = completado

journal.window.backup.copy.offload.result.labels.partial = completado en parte

journal.window.backup.copy.offload.result.labels.skipped = no se ejecutó

journal.window.backup.copy.offload.result.labels.stalled = no se pudo terminar

journal.window.backup.copy.offload.result.labels.unknown = resultado no disponible

journal.window.backup.copy.offload.stakes = tras esto, tu copia de seguridad guarda la única copia de tus días más antiguos. si pierdes tu clave de recuperación, nadie puede recuperarlos. ni siquiera { $slot1 }.

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = el traslado de contenido multimedia no pudo agregar originales antiguos a tu copia.

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = el traslado de contenido multimedia requiere una copia de seguridad cifrada reciente y completa.

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = la copia de seguridad cifrada tiene que terminar la configuración inicial antes de que el traslado de contenido multimedia pueda ejecutarse.

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = el traslado de contenido multimedia no pudo confirmar qué hay en tu copia.

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = el traslado de contenido multimedia no pudo leer tu copia de seguridad.

journal.window.backup.copy.offload.stall.reason.labels.locked = el traslado de contenido multimedia está en espera de que termine el mantenimiento de la copia de seguridad.

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = algo inesperado detuvo el traslado de contenido multimedia.

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = falló la última revisión por muestreo de la copia. el traslado de contenido multimedia esperará una exitosa.

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = falta una revisión por muestreo exitosa para iniciar el traslado de contenido multimedia.

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = hay una revisión por muestreo atrasada. el traslado de contenido multimedia esperará una nueva.

journal.window.backup.copy.offload.stalled.lead = no se pudo terminar el traslado.

journal.window.backup.copy.offload.title = traslado de contenido multimedia

journal.window.backup.copy.offload.unavailable.lead = ahora no se puede leer el estado del traslado.

journal.window.backup.copy.offload.unsupported = el traslado de contenido multimedia no está disponible para este diario.

journal.window.backup.copy.offload.verification.integrity.failed = la copia guardada no pasó la revisión de integridad y podría estar dañada.

journal.window.backup.copy.operation.reason.labels.auth.failed = esa clave de recuperación no desbloqueó la copia de seguridad. revisa primero la clave y luego los detalles del destino.

journal.window.backup.copy.operation.reason.labels.backup.busy = otra tarea de copia de seguridad ya está en curso. vuelve a intentarlo en un momento.

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = confirma tu clave de recuperación antes de activar la copia de seguridad.

journal.window.backup.copy.operation.reason.labels.backup.only.held = tu copia de seguridad guarda la única copia de parte de tu contenido multimedia. quedó intacta. restaura todo y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = tu copia de seguridad guarda la única copia de contenido multimedia anterior que no coincide con ninguna grabación de tu diario, así que no se puede restaurar y esa copia de seguridad no cambió. si tu diario se movió o se copió, trae los días faltantes y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = no se pudo terminar. vuelve a intentarlo y, si vuelve a pasar, pide ayuda.

journal.window.backup.copy.operation.reason.labels.backup.paused = la copia de seguridad está en pausa. reanúdala y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.backup.unavailable = no se pudo conectar con el servicio de copia de seguridad. inícialo y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = se restauró tu diario, pero no se pudo reconstruir tu historial del cuerpo a partir de él. la restauración no se finalizó.

journal.window.backup.copy.operation.reason.labels.broker.error = la copia de seguridad cifrada no devolvió configuración válida. inténtalo de nuevo en breve.

journal.window.backup.copy.operation.reason.labels.broker.unreachable = no se pudo conectar con la copia de seguridad cifrada. revisa tu conexión y luego vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.cleanup.pending = no se pudo confirmar que se detuviera la tarea de copia de seguridad. las demás acciones quedan en espera.

journal.window.backup.copy.operation.reason.labels.destination.unsupported = la configuración de tu copia de seguridad está incompleta, así que tu diario no puede conectarse a la copia, y no se hicieron cambios en ella. pide ayuda con esto.

journal.window.backup.copy.operation.reason.labels.expired = la aprobación tardó demasiado. vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.failed = no se pudo terminar. vuelve a intentarlo y, si vuelve a pasar, pide ayuda.

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = activa la copia de seguridad cifrada en el portal de servicios y luego vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.incomplete = la acción de copia de seguridad no terminó. puedes volver a intentarlo.

journal.window.backup.copy.operation.reason.labels.integrity.failed = se restauró tu diario, pero la copia de seguridad no pasó su revisión de integridad y puede estar dañada.

journal.window.backup.copy.operation.reason.labels.integrity.unverified = se restauró tu diario, pero la revisión posterior no pudo confirmar que la copia de seguridad esté intacta.

journal.window.backup.copy.operation.reason.labels.invalid.config.value = usa números enteros no negativos y luego vuelve a guardar.

journal.window.backup.copy.operation.reason.labels.invalid.key = esa clave de recuperación no abrió la copia de seguridad. vuelve a escribir la clave de tu copia guardada.

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = termina el paso actual de la configuración inicial de la copia de seguridad y luego vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.invalid.request.value = revisa los detalles del destino y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.locked = el destino está ocupado. vuelve a intentarlo en breve.

journal.window.backup.copy.operation.reason.labels.malformed = no se pudo leer la respuesta. actualiza tu diario y luego vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.missing.required.field = completa los campos obligatorios y luego vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.network.error = no se pudo conectar con el portal de servicios. revisa tu conexión y luego vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = el registro del contenido multimedia que se trasladó a tu copia de seguridad falta o no se puede leer. por eso no se cambió nada en la copia de seguridad. si tu diario se movió o se copió, recupera su carpeta health y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = eso no coincidió con tu clave de recuperación. vuelve a escribir la clave de tu copia guardada.

journal.window.backup.copy.operation.reason.labels.repo.missing = no se encontró un repositorio de copia de seguridad en ese destino.

journal.window.backup.copy.operation.reason.labels.repository.unsupported = el repositorio tiene que empezar con { $slot1 } o { $slot2 }, y coincidir con el tipo de almacenamiento elegido (por ejemplo { $slot3 } o { $slot4 }).

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = la aprobación tardó demasiado. vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.storage.unreached = se detuvo la desactivación y eliminación de tu copia de seguridad, y este intento no eliminó nada. vuelve a intentarlo y, si sigue deteniéndose, revisa tu conexión y el almacenamiento de tu copia de seguridad.

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = no se puede usar el programa de copia de seguridad que viene con tu diario, así que no se hicieron cambios en la copia. reinicia la computadora de tu diario y vuelve a intentarlo. si eso no ayuda, reinstala tu diario.

journal.window.backup.copy.operation.reason.labels.timeout = el destino tardó demasiado en responder. vuelve a intentarlo en breve.

journal.window.backup.copy.phase.labels.cleanup.pending = la copia de seguridad necesita atención

journal.window.backup.copy.phase.labels.degraded = restaurado, pero sin verificar

journal.window.backup.copy.phase.labels.done = listo

journal.window.backup.copy.phase.labels.empty = todavía sin configurar

journal.window.backup.copy.phase.labels.error = no se pudo terminar

journal.window.backup.copy.phase.labels.loading = cargando…

journal.window.backup.copy.phase.labels.refused = la restauración no estaba disponible

journal.window.backup.copy.phase.labels.restoring = restaurando tu diario…

journal.window.backup.copy.phase.labels.rotating = creando una clave de recuperación nueva…

journal.window.backup.copy.phase.labels.setting.up = configurando tu copia de seguridad…

journal.window.backup.copy.phase.labels.tearing.down = revisando primero y luego desactivando…

journal.window.backup.copy.restore.expectation = una restauración grande puede tardar un rato. puedes dejar esta página abierta mientras se ejecuta.

journal.window.backup.copy.restore.hosted.byo.desc = tu propio almacenamiento, con las credenciales que proporciones.

journal.window.backup.copy.restore.hosted.choose.lane = ¿dónde está la copia cifrada desde la que estás restaurando?

journal.window.backup.copy.restore.hosted.errors.auth.failed = esa clave de recuperación no abrió la copia de seguridad. revisa la clave y luego intenta iniciar sesión otra vez.

journal.window.backup.copy.restore.hosted.errors.cancelled = se canceló la restauración. puedes volver a intentarlo.

journal.window.backup.copy.restore.hosted.key.label = tu clave de recuperación

journal.window.backup.copy.restore.hosted.key.reassurance = este diario usa tu clave y nunca la envía a { $slot1 }.

journal.window.backup.copy.restore.hosted.operated.desc = almacenamiento que opera { $slot1 }, accesible desde el portal de servicios.

journal.window.backup.copy.restore.hosted.popup.preflight.failed = no se abrió la ventana de inicio de sesión. vuelve a intentarlo y revisa si tu navegador la bloqueó.

journal.window.backup.copy.restore.hosted.primary = iniciar sesión para restaurar →

journal.window.backup.copy.restore.hosted.state.b = en espera de que apruebes la restauración en el portal de servicios…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } eliminó esa copia 30 días después de que se detuvo la copia de seguridad cifrada.

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } no guarda una copia cifrada para el acceso que usaste.

journal.window.backup.copy.restore.hosted.status.retryable = algo salió mal. puedes volver a intentarlo.

journal.window.backup.copy.service.name = copia de seguridad cifrada

journal.window.backup.copy.status.last.backup.never.run = no consta ninguna copia completada en la computadora de tu diario

journal.window.backup.link.label.backup.details.in.health = detalles de la copia de seguridad en estado →

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = no se puede iniciar una copia de seguridad porque el servicio en segundo plano de tu diario no se ejecuta. reinicia la computadora de tu diario y vuelve a intentarlo. si sigue igual, pide ayuda.

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = no se pudo configurar una copia de seguridad ahí. no se guardó nada.

journal.window.backup.response.backup.refusal.a.required.field.is.missing = falta un campo obligatorio.

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = la copia de seguridad no se puede activar hasta que confirmes tu clave de recuperación.

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = la copia de seguridad está deshabilitada

journal.window.backup.response.backup.refusal.detail.backup.is.off = la copia de seguridad está desactivada

journal.window.backup.response.backup.refusal.detail.backup.is.paused = la copia de seguridad está en pausa

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = faltan las claves de la copia de seguridad

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = configura un destino primero

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = la copia de seguridad alojada no tiene destino que cambiar

journal.window.backup.response.backup.refusal.detail.invalid.region = región no válida

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = el traslado de contenido multimedia no está disponible para este diario

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = todavía no hay clave de recuperación

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = no se guardó nada

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = la copia de seguridad en tu almacenamiento está desactivada

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = el repositorio debe empezar con el nombre del tipo de almacenamiento

journal.window.backup.response.backup.refusal.detail.unsupported.backend = tipo de almacenamiento no admitido

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.backup.response.backup.refusal.restore.couldn.t.start = no se pudo iniciar la restauración.

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = esa acción no está disponible en el estado actual.

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = eso no coincidió con tu clave de recuperación.

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = esa solicitud no terminó.

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = ese es un repositorio distinto. confirma el cambio para usarlo.

journal.window.backup.response.backup.refusal.that.s.already.your.destination = ese ya es tu destino.

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = no se pudo guardar esa configuración porque un valor no era válido.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = no se pudo preparar la restauración desde la copia de seguridad cifrada.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = la restauración desde la copia de seguridad cifrada no terminó.

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = este diario ya está vinculado a la copia de seguridad cifrada, operada por sol pbc.

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = una copia de seguridad ahí no se abre con la clave de este diario

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = el destino de la copia de seguridad responde y falta configurarlo

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = se puede conectar con el repositorio de copia de seguridad

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = no se pudo conectar con el destino de la copia de seguridad

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = el repositorio está bloqueado; vuelve a intentarlo en breve

journal.window.backup.response.destination.result.message.repository.password.was.rejected = se rechazó la contraseña del repositorio

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = el destino rechazó las credenciales

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = estas credenciales no pueden abrir un bucket con ese nombre

journal.window.backup.response.detail.missing.field = falta{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = falta el cuerpo de la solicitud

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = Ya se está preparando un traspaso de restauración alojada.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = El permiso para el traspaso de restauración alojada venció.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = El permiso para el traspaso de restauración alojada no es válido.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = Ese traspaso de restauración alojada no está listo para este paso.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = El traspaso de restauración alojada ya no es el actual.

journal.window.backup.response.offload.change.partial = no se pudo terminar el cambio del traslado de contenido multimedia; recarga antes de volver a intentarlo.

journal.window.backup.response.pause.message = la copia de seguridad está en pausa. reanúdala primero.

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = tu bucket de B2 solo oculta los archivos eliminados, a menos que una regla de ciclo de vida de todo el bucket los quite, así que las copias de esta copia de seguridad siguen ahí hasta que agregues esa regla o las elimines tú.

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = tu bucket puede bloquear archivos para que no se eliminen. la copia de seguridad sigue ahí hasta que venza el bloqueo y elimines esas versiones o las quiten las reglas de tu proveedor.

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = tu diario no pudo revisar si el almacenamiento conserva archivos eliminados. revisa las versiones, el ciclo de vida y el bloqueo de tu bucket para confirmar que ya no queda la copia de seguridad.

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = tu almacenamiento conserva versiones anteriores de los archivos eliminados, así que las copias de esta copia de seguridad se quedan en tu bucket hasta que elimines esas versiones o las propias reglas de tu proveedor las quiten.

journal.window.backup.response.tool.manifest.invalid = parte de la instalación de tu diario está dañada; vuelve a instalar tu diario.

journal.window.backup.response.tool.manifest.missing = parte de la instalación de tu diario falta; vuelve a instalar tu diario.

journal.window.backup.response.tool.member.unreadable = no se pudo leer parte de la instalación de tu diario; si sigue pasando, vuelve a instalar tu diario.

journal.window.backup.response.tool.package.mismatch = la instalación de tu diario no coincide; si acabas de actualizar, reinicia tu diario, y si no, vuelve a instalarlo.

journal.window.backup.response.tool.restart.update = reinicia tu diario para terminar la actualización.

journal.window.backup.response.tool.screen.ocr.unavailable = la lectura de texto de pantalla no está disponible en esta computadora.

journal.window.backup.response.tool.unsafe.path = parte de la instalación de tu diario no es lo que debería ser; vuelve a instalar tu diario.

journal.window.backup.response.tool.unsupported.location = esta copia del diario no se está ejecutando desde un paquete instalado, así que no se pueden revisar sus archivos.

journal.window.backup.response.tool.wrong.product = lo que está instalado aquí no es el diario; vuelve a instalar tu diario.

journal.window.backup.response.tool.wrong.target = tu diario se hizo para otro tipo de computadora; vuelve a instalar la versión para esta.

journal.window.backup.status.backup.off = la copia de seguridad está desactivada.

journal.window.backup.status.fact.last.check = última revisión por muestreo

journal.window.backup.status.fact.last.success = última copia exitosa

journal.window.backup.status.fact.latest.attempt = último intento

journal.window.backup.status.fact.name = copia de seguridad

journal.window.backup.status.fact.off = desactivada

journal.window.backup.status.fact.on = activada

journal.window.backup.status.fact.operation = operación

journal.window.backup.status.outcome.unknown = no se conoce

journal.window.backup.status.visible.text.technical.details = detalles técnicos

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = otra copia de tu diario se hizo cargo de la copia de seguridad cifrada.

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = la copia de seguridad está activada. no se conoce el último intento.

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = el estado de la copia de seguridad no está disponible ahora mismo.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = desde la computadora de tu diario, la copia cifrada no conecta con el almacenamiento.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = la copia cifrada no se puede ejecutar en la computadora de tu diario.

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = no se pudo conectar con la copia de seguridad cifrada.

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = tu diario no pudo obtener la configuración para hacer la copia de seguridad.

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = la copia de seguridad cifrada no está activada en el portal de servicios.

journal.window.backup.status.window.explanation.it.ran.out.of.time = se quedó sin tiempo.

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = en pausa por ti, no se conoce la fecha

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = no se pudo leer parte de tu diario, así que la copia que se guardó está incompleta.

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = la clave de la copia de seguridad no pudo abrir el destino.

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = tu copia de seguridad estaba bloqueada por otra tarea de copia o por una que se interrumpió.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = la herramienta de copia de seguridad se detuvo por un motivo que no dio.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = la herramienta de copia de seguridad se detuvo con un error.

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = falló la última revisión por muestreo registrada de la copia de seguridad.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = falló el último intento de copia de seguridad registrado.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = la última copia de seguridad registrada está incompleta.

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = el motivo no quedó registrado.

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = el repositorio no empieza con { $slot1 } o { $slot2 } según el tipo de almacenamiento. la copia de seguridad se detuvo. cambia el destino a un repositorio que empiece con { $slot3 } o { $slot4 }

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = esto es lo que registró tu diario, no una nueva revisión de tu copia de seguridad.

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = la computadora de tu diario no puede configurar ni restaurar la copia cifrada.

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = se rechazó el enlace de tu diario con la copia de seguridad cifrada.

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = pausaste la copia de seguridad. no se conoce la fecha.

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = no se pudo encontrar el destino de tu copia de seguridad.

journal.window.backup.visible.text.checking.backup.status = revisando el estado de la copia de seguridad…

journal.window.backup.visible.text.loading.backup.settings = cargando la configuración de la copia de seguridad…

journal.window.backup.visible.text.older.files.moved.off.this.computer = los archivos más antiguos se movieron fuera de la computadora de tu diario. tu copia de seguridad completa también incluye los archivos que siguen ahí.

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = una copia de seguridad espera hasta que esto termine. puedes salir de esta página.

journal.window.handoff.sme.already.enabled.detail = solstone.me ya está en funcionamiento

journal.window.handoff.sme.consent.link.prepare.failed.detail = no se pudo empezar a activar solstone.me. vuelve a intentarlo.

journal.window.handoff.sme.outcome.guidance.expired = la solicitud no se permitió dentro de unos quince minutos. vuelve a activar solstone.me cuando quieras.

journal.window.handoff.sme.outcome.guidance.local.error = esta computadora no pudo terminar de activar solstone.me. vuelve a intentarlo.

journal.window.handoff.sme.outcome.guidance.malformed = services.solstone.app respondió de una forma que esta computadora no esperaba. vuelve a intentarlo en un rato.

journal.window.handoff.sme.outcome.guidance.needs.subscription = termina de activarlo en el portal de servicios, luego vuelve y activa solstone.me otra vez.

journal.window.handoff.sme.outcome.guidance.network.error = no se pudo conectar con services.solstone.app. revisa la conexión de esta computadora y vuelve a intentarlo.

journal.window.handoff.sme.outcome.guidance.revoked = vuelve a intentarlo cuando quieras.

journal.window.handoff.spl.outcome.guidance.expired = Este enlace de activación ya no está activo. Vuelve a iniciar la activación.

journal.window.handoff.spl.outcome.guidance.local.error = No se pudo escribir el estado del servicio local. Revisa los permisos del diario y vuelve a intentarlo.

journal.window.handoff.spl.outcome.guidance.malformed = No se entendió la respuesta del servicio. Actualiza solstone y vuelve a intentarlo.

journal.window.handoff.spl.outcome.guidance.network.error = No se pudo conectar con el servicio. Revisa el acceso a la red y vuelve a intentarlo.

journal.window.handoff.spl.outcome.guidance.pending = mantén abierta la página de aprobación mientras termina la solicitud.

journal.window.handoff.spl.outcome.guidance.relay.identity.conflict = este diario ya está configurado con otra identidad. contacta a soporte para restablecer esa identidad y luego vuelve a intentarlo.

journal.window.handoff.spl.outcome.guidance.relay.rotation.unsupported = la clave de seguridad de este diario cambió y todavía no se puede volver a registrar automáticamente. contacta a soporte.

journal.window.handoff.spl.outcome.guidance.relay.unavailable = el servicio de red privada no está disponible ahora. vuelve a intentarlo en un rato.

journal.window.handoff.spl.outcome.guidance.revoked = no se concedió el consentimiento. empieza a configurar de nuevo cuando quieras.

journal.window.handoff.spl.private.link.already.enabled.detail = tu red privada ya está activada

journal.window.handoff.spl.private.link.consent.link.prepare.failed.detail = no se pudo preparar el enlace de consentimiento

journal.window.handoff.spp.expired = el procesamiento confidencial no está activado. el enlace para activarlo venció antes de que terminaras en tu navegador. vuelve a activarlo para empezar de nuevo.

journal.window.handoff.spp.local.error = el procesamiento confidencial no está activado. tu diario no pudo guardar la configuración. vuelve a activarlo.

journal.window.handoff.spp.malformed = el procesamiento confidencial no está activado. el portal de servicios envió una respuesta que tu diario no pudo leer. vuelve a activarlo. si sigue pasando, actualiza tu diario.

journal.window.handoff.spp.network.error = el procesamiento confidencial no está activado. tu diario no pudo conectar con el portal de servicios. revisa la conexión de la computadora en la que está tu diario y luego vuelve a activarlo.

journal.window.handoff.spp.not.verified = La atestación de hardware todavía no está verificada. El razonamiento sigue bloqueado hasta que termine la verificación.

journal.window.handoff.spp.pending = termina de activarlo en tu navegador.

journal.window.handoff.spp.revoked = el procesamiento confidencial no está activado. vuelve a activarlo cuando quieras.

journal.window.link.absent = no está en tu diario.

journal.window.link.back = ← atrás

journal.window.link.heading = no se puede abrir esta fuente

journal.window.link.invalid = tu diario no va a seguir este enlace.

journal.window.link.open.journal = abrir tu diario

journal.window.link.read.error = tu diario no pudo revisar esta fuente.

journal.window.link.try.again = reintentar

journal.window.link.unsupported = tu diario no puede mostrar este tipo de fuente.

journal.window.link.wrong.journal.detail = puede ser para otro diario, o el enlace puede haber cambiado.

journal.window.link.wrong.journal.heading = este enlace no se puede abrir aquí.

journal.window.import.accessible.label.notebook = cuaderno

journal.window.import.accessible.name.choose.file.to.upload = elegir archivo para subir

journal.window.import.accessible.name.close = cerrar

journal.window.import.accessible.name.filter.by.month = filtrar por mes

journal.window.import.answer.yes = sí

journal.window.import.apple.export.too.large = esta exportación es más grande que 4.3 { $slot1 }, lo máximo que sube esta página. en su lugar, ejecuta: { $slot2 }

journal.window.import.apple.words.cancel.cancel = cancelar

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = esto sigue ejecutándose si cierras esta página. un historial largo puede tardar una hora o más.

journal.window.import.apple.words.reading.reading.your.export = leyendo tu exportación…

journal.window.import.body.facet.apple.ask.make.body = ¿crear una faceta del cuerpo para tus entrenamientos, tu sueño y otros datos del cuerpo?

journal.window.import.body.facet.apple.ask.unmute = tu faceta del cuerpo está silenciada. ¿la vuelves a activar para tus entrenamientos, tu sueño y otros datos del cuerpo?

journal.window.import.body.facet.apple.no.means = si dices que no, los nuevos entrenamientos y datos de sueño no aparecen en la vista de actividades, y los agentes limitados a algunas facetas no los verán. la búsqueda y la vista del cuerpo sí los muestran.

journal.window.import.body.facet.apple.none.hint = los entrenamientos y datos de sueño nuevos de esta importación no aparecen en la vista de actividades, y los agentes limitados a algunas facetas no los verán. la búsqueda y la vista del cuerpo sí los muestran.

journal.window.import.body.facet.shared.answer.failed = no se pudo guardar tu respuesta. vuelve a intentarlo.

journal.window.import.body.facet.shared.ask.make.body = ¿crear una faceta del cuerpo para tus entrenamientos?

journal.window.import.body.facet.shared.ask.unmute = tu faceta del cuerpo está silenciada. ¿la vuelves a activar para tus entrenamientos?

journal.window.import.body.facet.shared.heading = faceta

journal.window.import.body.facet.shared.no = no

journal.window.import.body.facet.shared.no.means = si dices que no, los nuevos entrenamientos no aparecen en la vista de actividades, no se extraen personas ni cosas de ellos y los agentes limitados a algunas facetas no los verán. la búsqueda y la vista del cuerpo sí los muestran.

journal.window.import.body.facet.shared.none.hint = los nuevos entrenamientos de esta importación no aparecen en la vista de actividades, no se extraen personas ni cosas de ellos y los agentes limitados a algunas facetas no los verán. la búsqueda y la vista del cuerpo sí los muestran.

journal.window.import.body.facet.shared.none.option = sin faceta

journal.window.import.body.facet.shared.offer.changed = la pregunta sobre la faceta cambió desde que la viste y tu respuesta no se guardó. la tarjeta muestra cómo quedó.

journal.window.import.body.facet.shared.this.import = faceta para esta importación

journal.window.import.body.facet.shared.unanswered = responde primero la pregunta sobre la faceta y vuelve a abrir la vista previa.

journal.window.import.body.facet.shared.yes = sí

journal.window.import.body.history.busy = { $reason }{ $slot1 }cuando termine, importa la exportación otra vez.

journal.window.import.body.history.carried = se detuvo antes de terminar. tu importación del{ $slot1 }{ $time } retomó el trabajo.

journal.window.import.body.history.carried.running = se detuvo antes de terminar. tu importación del{ $slot1 }{ $time } retomó el trabajo y sigue en curso.

journal.window.import.body.history.followed.done = se detuvo antes de terminar. tu importación del{ $slot1 }{ $time }{ $slot2 }se ejecutó después.

journal.window.import.body.history.followed.running = se detuvo antes de terminar. tu importación del{ $slot1 }{ $time }{ $slot2 }está en curso ahora.

journal.window.import.body.history.partly.saved.many = quedaron sin guardar { $count }{ $slot1 }partes de tu diario. vuelve a importar cualquier exportación de { $slot2 } para reintentar.

journal.window.import.body.history.partly.saved.one = quedó sin guardar 1 parte de tu diario. vuelve a importar cualquier exportación de { $slot1 } para reintentar.

journal.window.import.body.history.partly.saved.unknown = quedaron sin guardar partes de tu diario. vuelve a importar cualquier exportación de { $slot1 } para reintentar.

journal.window.import.body.history.stopped.default = se detuvo antes de terminar. importa la exportación otra vez para terminar.

journal.window.import.body.history.time.label = { $day } de{ $slot1 }{ $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = no se inició

journal.window.import.body.label.failed = no se trajo

journal.window.import.body.label.partly.saved = guardado en parte

journal.window.import.body.label.saved = guardado

journal.window.import.body.label.stopped = detenido

journal.window.import.body.phase.words.place.sorting.what.it.read = ordenando lo que leyó

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = revisando lo que dejó una importación anterior

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = reintentando lo que no se guardó

journal.window.import.body.phase.words.scan.reading.your.export = leyendo tu exportación

journal.window.import.body.phase.words.write.saving = guardando

journal.window.import.body.status.reason.busy = otra importación de { $slot1 } estaba en curso, así que esta no empezó.

journal.window.import.body.status.reason.disk.full = el disco de la computadora donde corre tu diario se llenó antes de terminar.

journal.window.import.body.status.reason.export.incomplete = esta exportación parece incompleta, así que no se guardó nada. expórtala otra vez desde { $slot1 } e importa la copia nueva.

journal.window.import.body.status.reason.export.too.large = al descomprimirla, esta exportación supera los 68.7 { $slot1 }, el límite por importación.

journal.window.import.body.status.reason.export.unreadable = no se pudo leer esta exportación. expórtala otra vez desde { $slot1 } e importa la copia nueva.

journal.window.import.body.status.reason.facet = la faceta elegida está silenciada o ya no existe, así que no se importó nada.

journal.window.import.body.status.reason.go.ahead = no autorizaste esta importación, así que no se importó nada.

journal.window.import.body.status.reason.no.room = no había espacio en la computadora donde corre tu diario para empezarla, así que no se trajo nada. libera espacio y luego importa la exportación otra vez.

journal.window.import.body.status.reason.not.started = no empezó, así que no se trajo nada.

journal.window.import.body.status.reason.not.this.import = esta importación no contiene esa exportación, así que no se importó nada.

journal.window.import.body.status.reason.other = se detuvo antes de terminar.

journal.window.import.body.status.reason.permission = al diario no se le permitió abrir la exportación.

journal.window.import.body.status.reason.preview.again = la faceta, la zona horaria o la exportación cambió después de su vista previa, así que no se trajo nada. importa la exportación otra vez desde la tarjeta de { $slot1 }.

journal.window.import.body.status.reason.whole.export = una importación de { $slot1 } siempre lee la exportación completa, así que no se trajo nada.

journal.window.import.body.status.reason.windows.not.saving = no se pudieron guardar demasiadas partes de tu diario seguidas, así que se detuvo.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }libera espacio y luego importa la exportación otra vez.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }importa la exportación otra vez para terminar.

journal.window.import.body.status.upload.limit.mac = esta exportación es más grande que 4.3 { $slot1 }, lo máximo que sube esta página. en su lugar, en el menú journal de la app del diario, elige abrir la terminal de administración y ejecuta: { $slot2 }

journal.window.import.body.status.upload.limit.other = esta exportación es más grande que 4.3 { $slot1 }, lo máximo que sube esta página. en su lugar, desde una terminal en la computadora donde corre tu diario, ejecuta: { $slot2 }

journal.window.import.button.label.check.status = revisar el estado

journal.window.import.button.label.choose.folder = elegir carpeta

journal.window.import.button.label.next = siguiente

journal.window.import.button.label.prev = anterior

journal.window.import.button.label.preview.import = previsualizar la importación

journal.window.import.button.label.validate = validar

journal.window.import.column.heading.entries = entradas

journal.window.import.column.heading.file = archivo

journal.window.import.column.heading.imported.at = fecha de importación

journal.window.import.column.heading.imported.to = día en el diario

journal.window.import.column.heading.source = fuente

journal.window.import.column.heading.status = estado

journal.window.import.consent.import.removal.erasenow.erase.now = borrar ahora

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = las entidades detectadas se desvinculan de la importación y se quitan de tus voces conocidas las muestras de esa importación. las entidades que cuidas quedan. tu diario todavía puede mencionarla en lo que escribió sobre ellas.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = las entidades detectadas se desvinculan de la importación y se quitan de tus voces conocidas las muestras de esa importación. las entidades que cuidas no se borran. tu diario todavía puede mencionarla en lo que escribió sobre ellas.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = las entidades detectadas pierden el vínculo y se quitan sus muestras de voz de tus voces conocidas. las entidades que cuidas se quedan, y lo que tu diario escribió sobre ellas puede seguir mencionándolas.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = las entidades detectadas pierden el vínculo y se quitan sus muestras de voz de tus voces conocidas. las entidades que cuidas no se borran, y lo que tu diario escribió sobre ellas puede seguir mencionándolas.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = se borra lo que pertenece solo a esta importación:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = se mueve lo que pertenece solo a esta importación:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = mover a la papelera

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = esto borra los segmentos propios de cada importación, cualquier archivo original que haya conservado y su fila en tu historial de importación.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = esto mueve los segmentos propios de cada importación, cualquier archivo original que haya conservado y su fila en tu historial de importación.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = sale de tu diario ahora y no se puede recuperar.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = sale de tu diario ahora y se queda en la papelera. después se borra. puedes recuperarla hasta entonces.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = salen de tu diario ahora y no se pueden recuperar.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = salen de tu diario ahora y se quedan en la papelera. después se borran. puedes recuperar cada una hasta entonces.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = parte de lo que trajeron puede quedarse, porque una importación anterior de tu diario lo trajo primero. queda con esa importación.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = parte de lo que trajeron puede quedarse y no borrarse, porque una importación anterior de tu diario lo trajo primero. queda con esa importación.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = parte de lo que trajo puede quedarse, porque una importación anterior de tu diario lo trajo primero. queda con esa importación.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = parte de lo que trajo puede quedarse y no borrarse, porque una importación anterior de tu diario lo trajo primero. queda con esa importación.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = las actividades derivadas se desvinculan de la importación. los textos diarios y semanales correspondientes salen de la búsqueda. tu diario los reescribe con lo que queda y el razonamiento que elegiste.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = las actividades, los resúmenes y las entidades hechos a partir de esto en otra parte de tu diario no se borran y todavía pueden mencionarlo.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = las actividades, los resúmenes y las entidades hechos a partir de esto en otra parte de tu diario se quedan donde están y todavía pueden mencionarlo.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = las actividades, los resúmenes y las entidades hechos a partir de ellas en otra parte de tu diario no se borran y pueden seguir mencionándolas.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = las actividades, los resúmenes y las entidades hechos a partir de ellas en otra parte de tu diario se quedan donde están y pueden seguir mencionándolas.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = las actividades derivadas se desvinculan de estas importaciones. los textos diarios y semanales correspondientes salen de la búsqueda. tu diario los reescribe con lo que queda y el razonamiento que elegiste.

journal.window.import.consent.import.removal.title.delete.this.import = ¿eliminar esta importación?

journal.window.import.consent.import.removal.title.erase.this.import.now = ¿borrar esta importación ahora?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = todo lo que trajo se queda y no se borra, porque una importación anterior de tu diario lo trajo primero. queda con esa importación.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = todo lo que trajo se queda, porque una importación anterior de tu diario lo trajo primero. queda con esa importación.

journal.window.import.content.month.heading.count = { $quantity ->
    [one] { $month } de { $year }, { $count } elemento
    [many] { $month } de { $year }, { $count } de elementos
   *[other] { $month } de { $year }, { $count } elementos
    }

journal.window.import.content.type.audio = audio

journal.window.import.content.type.conversation = chat

journal.window.import.content.type.event = evento

journal.window.import.content.type.highlight.group = destacados

journal.window.import.content.type.image = imagen

journal.window.import.content.type.note = nota

journal.window.import.content.type.pdf = pdf

journal.window.import.field.label.context = contexto

journal.window.import.field.label.date = fecha

journal.window.import.field.label.keep.originals = conservar originales

journal.window.import.field.label.manifest.filename = nombre del archivo de manifiesto

journal.window.import.field.label.source = fuente

journal.window.import.field.label.time.zone.in.recording.filenames = zona horaria en los nombres de las grabaciones

journal.window.import.field.placeholder.e.g.paste.from.notes.app = p. ej. pegar desde la app de notas

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = p. ej. rae almuerzo con joe

journal.window.import.field.placeholder.e.g.weekly.planning = p. ej. planificación semanal

journal.window.import.field.placeholder.paste.text.here = pega texto aquí…

journal.window.import.field.placeholder.search.items = buscar elementos…

journal.window.import.guide.apple.health.line1 = obtén tu exportación de { $slot1 }

journal.window.import.guide.apple.health.line11 = antes de importar

journal.window.import.guide.apple.health.line13 = esta importación lee entrenamientos, sueño, tiempo de atención plena, frecuencia cardíaca y otras mediciones, totales diarios como pasos y distancia, y datos registrados como comidas y síntomas. el resumen enumera los demás tipos de datos que se omiten. los datos importados se guardan en la carpeta de tu diario. si copias la carpeta o usas una copia de seguridad cifrada, se incluyen. el archivo de exportación no se conserva después de importar.

journal.window.import.guide.apple.health.line15 = importar la misma exportación de nuevo solo vuelve a traer lo que eliminaste, y una exportación más nueva también agrega lo nuevo. un día que ocultaste en la vista del cuerpo sigue oculto.

journal.window.import.guide.apple.health.line3.v2 = en tu iphone, abre la app **Salud**

journal.window.import.guide.apple.health.line4.v2 = toca **Resumen** y luego tu foto o tus iniciales, arriba a la derecha

journal.window.import.guide.apple.health.line5.v2 = toca **Exportar todos los datos** y luego **Exportar**. un historial largo puede tardar un rato, así que deja la app abierta hasta que termine

journal.window.import.guide.apple.health.line6 = envía { $slot1 } al dispositivo desde el que subes. { $slot2 } a una mac, o guardarlo en Archivos y copiarlo hasta allá, las dos sirven

journal.window.import.guide.apple.health.line7 = súbelo aquí

journal.window.import.guide.apple.health.line9 = si la exportación termina casi al instante y el archivo es muy pequeño, no funcionó. expórtala otra vez.

journal.window.import.guide.chatgpt.line1 = exporta tu historial de { $slot1 }

journal.window.import.guide.chatgpt.line3 = abre [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = haz clic en el ícono de tu perfil, en la esquina inferior izquierda

journal.window.import.guide.chatgpt.line5 = selecciona { $slot1 }

journal.window.import.guide.chatgpt.line6 = ve a { $slot1 }

journal.window.import.guide.chatgpt.line7 = haz clic en { $slot1 }

journal.window.import.guide.chatgpt.line8 = vas a recibir un correo electrónico con un enlace de descarga. puede tardar unos minutos

journal.window.import.guide.chatgpt.line9 = descarga el archivo { $slot1 } del correo electrónico

journal.window.import.guide.claude.line1 = exporta tu historial de { $slot1 }

journal.window.import.guide.claude.line3 = abre [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = haz clic en el ícono de tu perfil, en la esquina inferior izquierda

journal.window.import.guide.claude.line5 = selecciona { $slot1 }

journal.window.import.guide.claude.line6 = selecciona { $slot1 } en la barra lateral y luego baja a la sección { $slot2 }

journal.window.import.guide.claude.line7 = haz clic en { $slot1 }

journal.window.import.guide.claude.line8 = vas a recibir un correo electrónico con un enlace de descarga

journal.window.import.guide.claude.line9 = descarga el archivo { $slot1 } del correo electrónico

journal.window.import.guide.gemini.line1 = exporta tu historial de { $slot1 }

journal.window.import.guide.gemini.line10 = descarga el archivo { $slot1 } cuando esté listo

journal.window.import.guide.gemini.line3 = ve a [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = haz clic en { $slot1 }

journal.window.import.guide.gemini.line5 = baja y selecciona solo { $slot1 }

journal.window.import.guide.gemini.line6 = haz clic en { $slot1 } y luego quita la selección de todo excepto { $slot2 }

journal.window.import.guide.gemini.line7 = haz clic en { $slot1 }, luego baja y haz clic en { $slot2 }

journal.window.import.guide.gemini.line8 = elige { $slot1 }, tipo de archivo { $slot2 }, y el tamaño que prefieras

journal.window.import.guide.gemini.line9 = haz clic en { $slot1 }. puede tardar de minutos a horas, según tu historial

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = selecciona en la barra lateral el calendario que quieres exportar

journal.window.import.guide.ics.line11 = ve a { $slot1 }

journal.window.import.guide.ics.line12 = guarda el archivo { $slot1 }

journal.window.import.guide.ics.line13 = súbelo aquí

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = abre [Calendario de { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line18 = ve a { $slot1 }

journal.window.import.guide.ics.line19 = selecciona { $slot1 }

journal.window.import.guide.ics.line20 = bajo { $slot1 }, selecciona el calendario y elige { $slot2 }

journal.window.import.guide.ics.line21 = haz clic en el enlace { $slot1 } para descargar

journal.window.import.guide.ics.line22 = sube aquí el archivo { $slot1 }

journal.window.import.guide.ics.line3 = abre [Configuración de { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line4 = haz clic en { $slot1 }. esto descarga un archivo { $slot2 } con archivos { $slot3 } de cada calendario

journal.window.import.guide.ics.line5 = sube aquí el archivo { $slot1 }

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = abre la app { $slot1 } en tu Mac

journal.window.import.guide.journal.archive.line1 = mover un diario

journal.window.import.guide.journal.archive.line3 = abre la pantalla de importación del diario que quieres mover.

journal.window.import.guide.journal.archive.line4 = elige { $slot1 } y selecciona { $slot2 }.

journal.window.import.guide.journal.archive.line5 = trae el { $slot1 } descargado a este diario.

journal.window.import.guide.journal.archive.line6 = sube el { $slot1 } aquí, selecciona { $slot2 } para revisar los días que contiene y luego selecciona { $slot3 } para fusionarlo.

journal.window.import.guide.journal.archive.line8 = si el otro diario está en otra máquina, primero descarga su { $slot1 } desde la pantalla de importación de ese diario y luego súbelo aquí.

journal.window.import.guide.strava.line1 = consigue tu descarga de { $slot1 }

journal.window.import.guide.strava.line10 = la descarga puede ser grande, porque guarda tus fotos y más. esta importación abre solo la lista de tus entrenamientos que está adentro, { $slot1 }. si prefieres no subir el resto, descomprímelo y sube solo ese archivo.

journal.window.import.guide.strava.line12 = antes de importar

journal.window.import.guide.strava.line14 = los entrenamientos quedan en la carpeta de tu diario. se copian con la carpeta y se incluyen si usas una copia de seguridad cifrada. el archivo que descargaste de { $slot1 } no se conserva después de importar.

journal.window.import.guide.strava.line3 = inicia sesión en strava.com en una computadora. { $slot1 } solo ofrece la descarga en su sitio web, no en su app

journal.window.import.guide.strava.line4 = pasa el cursor sobre tu nombre, arriba a la derecha, y elige { $slot1 }

journal.window.import.guide.strava.line5 = elige { $slot1 }, luego { $slot2 } bajo { $slot3 }

journal.window.import.guide.strava.line6 = elige { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } te manda un enlace por correo electrónico. puede tardar unas horas. descarga el archivo { $slot2 }

journal.window.import.guide.strava.line8 = súbelo aquí

journal.window.import.import.delete.copy.back.back = atrás

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = los datos del cuerpo que trajo

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = esto ya se está moviendo o borrando. recarga en un minuto para revisar.

journal.window.import.import.delete.copy.cancel.cancel = cancelar

journal.window.import.import.delete.copy.delete.delete = eliminar

journal.window.import.import.delete.copy.done.done = listo

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = esto no se borró porque todavía se está importando. vuelve a intentarlo cuando termine.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = esto no se borró. vuelve a intentarlo.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = un día que ocultas en la vista del cuerpo sigue oculto cuando lo importas o lo sincronizas de nuevo.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = esto no se movió porque todavía se está importando. vuelve a intentarlo cuando termine.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = puede que ya haya vuelto a tu diario. recarga para revisar.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = puede que ya se haya borrado. recarga para revisar.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = puede que ya esté en la papelera. recarga para revisar.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = volvió a tu diario.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = está en la papelera. puedes volver a intentarlo desde ahí.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = sigue en la papelera. puedes volver a intentarlo desde ahí.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = sigue en tu diario.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = puede que ya hayan vuelto a tu diario. recarga para revisar.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = puede que ya se hayan borrado. recarga para revisar.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = puede que ya estén en la papelera. recarga para revisar.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = volvieron a tu diario.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = siguen en la papelera. puedes volver a intentarlo desde ahí.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = si alguno de sus segmentos ya estaba por separado en la papelera, también se borra.

journal.window.import.import.delete.copy.opentrash.open.trash = abrir la papelera

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = cualquier archivo original que conservó

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = esto no se movió. vuelve a intentarlo.

journal.window.import.import.delete.copy.recover.recover = recuperar

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = su fila en tu historial de importaciones

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = los segmentos que trajo

journal.window.import.import.delete.copy.select.select = seleccionar

journal.window.import.import.delete.copy.selectall.select.all = seleccionar todo

journal.window.import.import.delete.copy.title.couldn.t.erase.those = no se pudieron borrar estas importaciones

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = no se pudo mover la importación a la papelera

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = no se pudieron mover las importaciones a la papelera

journal.window.import.import.delete.copy.title.couldn.t.recover.those = no se pudieron recuperar estas importaciones

journal.window.import.import.delete.copy.title.moved.to.the.trash = se movió a la papelera

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = tu diario no respondió

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = los entrenamientos que trajo

journal.window.import.import.source.names.audio.archive.audio.archive = colección de audio

journal.window.import.import.source.names.audio.audio.folder = carpeta de audio

journal.window.import.import.source.names.document.document = documento

journal.window.import.import.source.names.ics.calendar = calendario

journal.window.import.import.source.names.image.image = imagen

journal.window.import.import.source.names.journal.archive.journal = diario

journal.window.import.import.source.names.quick.quick.import = importación rápida

journal.window.import.import.source.names.recording.meeting.audio = audio de reunión

journal.window.import.import.source.names.text.text = texto

journal.window.import.import.view.choose.the.time.zone.in.the = elige la zona horaria en los nombres de las grabaciones, o escribe el nombre del archivo de manifiesto.

journal.window.import.import.view.could.not.read.the.archive.size = no se pudo leer el tamaño del archivo comprimido

journal.window.import.import.view.could.not.read.the.import.size = no se pudo leer el tamaño de la importación

journal.window.import.import.view.import.failed = no se pudo importar

journal.window.import.import.view.import.status.unavailable = estado de la importación no disponible

journal.window.import.import.view.import.unconfirmed = importación sin confirmar

journal.window.import.import.view.nothing.new = nada nuevo

journal.window.import.import.view.path.not.found = No se encontró la ruta

journal.window.import.import.view.please.enter.the.path.to.your = Por favor, ingresa la ruta de tu carpeta.

journal.window.import.import.view.please.select.a.file.to.import = Por favor, selecciona un archivo para importar.

journal.window.import.import.view.recordings.saved = importación guardada

journal.window.import.import.view.recordings.saved.processing.continues = grabaciones guardadas; el procesamiento continúa

journal.window.import.import.view.validation.failed = Falló la validación

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← volver a las importaciones

journal.window.import.link.label.back.to.sources = ← volver a las fuentes

journal.window.import.link.label.browse.what.was.imported = explorar lo que se importó →

journal.window.import.link.label.choose.a.source = elige una fuente →

journal.window.import.link.label.download.this.journal = descargar este diario

journal.window.import.link.label.import.another.source = importar otra fuente

journal.window.import.link.label.see.it.in.the.body.app = verlo en la vista del cuerpo →

journal.window.import.link.label.see.when.your.devices.last.added.something = ver cuándo tus dispositivos agregaron algo por última vez →

journal.window.import.link.label.view.imported.content = ver el contenido importado

journal.window.import.option.label.all.months = todos los meses

journal.window.import.option.label.all.sources = todas las fuentes

journal.window.import.option.label.choose.a.time.zone = elige una zona horaria

journal.window.import.owner.desc.import.from.any.source.above = importa desde cualquier fuente de arriba.

journal.window.import.owner.heading.couldn.t.load.your.import.history = no se pudo cargar tu historial de importaciones

journal.window.import.owner.heading.no.imports.match.this.filter = ninguna importación coincide con este filtro

journal.window.import.owner.heading.no.imports.yet = todavía no hay importaciones

journal.window.import.owner.message.check.your.import.history.before.trying = revisa tu historial de importaciones antes de volver a intentarlo.

journal.window.import.owner.title.upload.interrupted = subida interrumpida

journal.window.import.response.apple.insufficient.space = esta importación necesita unos{ $slot1 }{ $need }{ $slot2 }libres, y este disco tiene{ $slot3 }{ $free }{ $slot4 }libres, como lo informa el sistema. libera unos{ $slot5 }{ $difference } y luego iníciala.

journal.window.import.response.error.a.required.field.is.missing = falta un campo obligatorio.

journal.window.import.response.error.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.import.response.error.something.changed.so.choose.the.source = algo cambió, así que elige la fuente otra vez.

journal.window.import.response.error.that.action.isn.t.available.in = esa acción no está disponible en el estado actual.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = no se pudo abrir la vista previa del archivo comprimido.

journal.window.import.response.error.that.delete.couldn.t.be.read = no se pudo leer la solicitud de eliminación. no se eliminó nada.

journal.window.import.response.error.that.file.is.too.large.to = ese archivo es demasiado grande para importarlo.

journal.window.import.response.error.that.file.isn.t.available = ese archivo no está disponible.

journal.window.import.response.error.that.import.couldn.t.be.moved = no se pudo mover esa importación, así que no se eliminó nada.

journal.window.import.response.error.that.import.couldn.t.be.started = no se pudo iniciar esa importación porque ya existe.

journal.window.import.response.error.that.import.isn.t.in.your = esa importación no está en tu diario.

journal.window.import.response.error.that.import.metadata.couldn.t.be = no se pudieron actualizar los metadatos de esa importación.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = no se pudieron leer los metadatos de esa importación.

journal.window.import.response.error.that.imported.content.couldn.t.be = no se pudo leer ese contenido importado.

journal.window.import.response.error.the.import.could.not.be.prepared = no se pudo preparar la importación.

journal.window.import.response.error.there.are.no.files.to.bring = no hay archivos para importar.

journal.window.import.response.error.there.is.nothing.new.in.this = no hay nada nuevo para importar en esta fuente.

journal.window.import.response.error.there.s.nothing.to.browse.for = no hay nada que explorar en esta importación.

journal.window.import.response.error.this.export.is.over.gb.in = esta exportación tiene más de 2 { $slot1 }. en { $slot2 }, expórtala de nuevo en partes más pequeñas.

journal.window.import.response.error.this.import.can.t.be.deleted = esta importación no se puede eliminar aquí.

journal.window.import.response.error.this.import.has.already.started = esta importación ya se inició.

journal.window.import.response.error.this.import.or.its.source.wasn = no se encontró esta importación o su fuente, así que elige la fuente otra vez.

journal.window.import.response.error.this.import.s.source.or.date = la fuente o la fecha de esta importación no es válida.

journal.window.import.response.error.this.journal.couldn.t.be.exported = no se pudo exportar este diario.

journal.window.import.response.error.this.looks.like.a.strava.download = parece una descarga de { $slot1 }, por eso tu diario no la conservó. usa la tarjeta de { $slot2 } para que el diario solo lea tus entrenamientos.

journal.window.import.response.error.your.journal.can.t.open.heic = tu diario no puede abrir fotos { $slot1 } o { $slot2 } directamente. agrégala con la app de solstone en tu teléfono o computadora, o conviértela primero a { $slot3 }.

journal.window.import.response.error.your.journal.couldn.t.finish.that = tu diario no pudo terminar esa eliminación. recarga para revisar.

journal.window.import.response.error.your.journal.couldn.t.move.that = tu diario no pudo mover eso a la papelera, así que no se eliminó nada.

journal.window.import.response.error.your.journal.s.background.service.isn = el servicio en segundo plano de tu diario no está en ejecución. inícialo y luego vuelve a intentarlo.

journal.window.import.response.evernote.empty = esta exportación no tiene notas.

journal.window.import.response.evernote.ended.empty = esta exportación terminó antes de tiempo. entraron 0 notas.

journal.window.import.response.evernote.notebook = las notas que comparten este nombre siguen juntas.

journal.window.import.response.evernote.type = este archivo no es una exportación de { $slot1 }.

journal.window.import.response.originals.read = no se pudo cargar esta opción.

journal.window.import.response.originals.unknown.source = fuente de importación desconocida

journal.window.import.response.originals.write = no se pudo guardar esta opción. vuelve a intentarlo.

journal.window.import.response.preview.apple.go.ahead = para guardar una exportación de { $slot1 } hace falta tu autorización. aún no se importó nada de ese archivo.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = registros de { $slot1 }

journal.window.import.response.preview.archive.other.files = otros archivos del paquete

journal.window.import.response.preview.embedded.body = un diario en una computadora importa las exportaciones de { $slot1 } y los datos de { $slot2 }. no se importó nada aquí.

journal.window.import.response.preview.force.day = aviso: archivo del{ $slot1 }{ $fileday }. antes se importó con{ $slot2 }{ $previous }. con { $slot3 } se usará{ $slot4 }{ $planned }. los segmentos existentes no se mueven.{ $slot5 }

journal.window.import.response.removal.set.failed = tu diario no pudo moverla a la papelera.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = esta importación no se puede eliminar aquí.

journal.window.import.response.removal.set.unreadable = no se pudo leer una parte de esta importación, así que no se eliminó nada de ella

journal.window.import.section.heading.confirm.import.details = confirmar los detalles de la importación

journal.window.import.section.heading.import.history = historial de importación

journal.window.import.section.heading.quick.import = importación rápida

journal.window.import.section.heading.sync.sources = fuentes de sincronización

journal.window.import.source.apple.health.description = importa tus entrenamientos, datos de sueño y mediciones de una exportación de { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = sube export.zip de la app Salud de tu iphone

journal.window.import.source.audio.archive.description = importa grabaciones { $slot1 } con la hora original de cada una

journal.window.import.source.audio.archive.name = colección de audio

journal.window.import.source.audio.archive.upload.prompt = pega la ruta completa de tu carpeta de grabaciones

journal.window.import.source.chatgpt.description = importa tu historial de conversaciones desde { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = sube el archivo { $slot2 } de tu exportación de { $slot1 }

journal.window.import.source.claude.description = importa tu historial de conversaciones desde { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = sube el archivo { $slot2 } de tu exportación de { $slot1 }

journal.window.import.source.document.description = importa un documento { $slot1 }

journal.window.import.source.document.name = documento

journal.window.import.source.document.upload.prompt = sube un archivo { $slot1 }

journal.window.import.source.evernote.description = importa notas de una exportación de { $slot1 }

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = sube una exportación de { $slot1 }

journal.window.import.source.gemini.description = importa tu historial de actividad desde Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = sube tu archivo { $slot1 } { $slot2 }

journal.window.import.source.ics.description = importa eventos de { $slot1 }, { $slot2 } o { $slot3 }

journal.window.import.source.ics.name = calendario

journal.window.import.source.ics.upload.prompt = sube tu archivo { $slot1 } o tu exportación { $slot2 }

journal.window.import.source.image.description = agrega una foto o una captura de pantalla y deja que un modelo describa lo que hay en ella

journal.window.import.source.image.name = imagen

journal.window.import.source.image.upload.prompt = sube una imagen ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = importa la exportación completa de otro diario

journal.window.import.source.journal.archive.name = diario

journal.window.import.source.journal.archive.upload.prompt = sube el archivo { $slot1 } de la exportación de tu diario

journal.window.import.source.quick.description = pega texto o suelta cualquier archivo para una importación rápida

journal.window.import.source.quick.name = importación rápida

journal.window.import.source.quick.upload.prompt = pega texto o arrastra y suelta un archivo

journal.window.import.source.recording.description = importa audio de reuniones o conversaciones

journal.window.import.source.recording.name = audio de reunión

journal.window.import.source.recording.upload.prompt = sube un archivo de audio, video o imagen

journal.window.import.source.strava.description = importa tus entrenamientos desde una descarga de { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = sube tu descarga { $slot2 } de { $slot1 } o solo el archivo { $slot3 } que contiene

journal.window.import.stage.names.audio.segmenting.splitting.audio = dividiendo el audio…

journal.window.import.stage.names.cleanup.finishing.up = terminando…

journal.window.import.stage.names.detection.detecting.content.type = detectando el tipo de contenido…

journal.window.import.stage.names.entities.merging.entities = fusionando entidades…

journal.window.import.stage.names.execution.reading.the.import = leyendo la importación…

journal.window.import.stage.names.facets.merging.facets = fusionando facetas…

journal.window.import.stage.names.importing.reading.the.import = leyendo la importación…

journal.window.import.stage.names.imports.copying.prior.imports = copiando importaciones anteriores…

journal.window.import.stage.names.indexing.building.search.index = construyendo el índice de búsqueda…

journal.window.import.stage.names.initialization.preparing = preparando…

journal.window.import.stage.names.processing.processing.entries = procesando entradas…

journal.window.import.stage.names.segmenting.preparing.segments = preparando segmentos…

journal.window.import.stage.names.segments.merging.segments = fusionando segmentos…

journal.window.import.stage.names.transcribing.transcribing.audio = transcribiendo el audio…

journal.window.import.stage.names.transcription.transcribing.audio = transcribiendo el audio…

journal.window.import.stage.names.writing.writing.to.journal = escribiendo en el diario…

journal.window.import.status.completed = completado

journal.window.import.status.conflict.already.imported = ya importaste este archivo. si eliminaste una parte, recupérala desde la papelera, o elimina toda la importación y vuelve a importar el archivo.

journal.window.import.status.conflict.already.started = esta importación ya se inició. revisa su avance en tus importaciones.

journal.window.import.status.conflict.changed = esta importación cambió. actualiza la página y vuelve a intentarlo.

journal.window.import.status.failed = falló

journal.window.import.status.pending = pendiente

journal.window.import.status.running = en ejecución

journal.window.import.status.status.unavailable = estado no disponible

journal.window.import.status.stopped = detenido

journal.window.import.status.text.any.supported.file = cualquier archivo compatible

journal.window.import.status.text.failed = falló

journal.window.import.status.text.paste.the.full.path.to.your = pega la ruta completa de tu carpeta

journal.window.import.status.text.please.provide.a.file.or.paste = Por favor, proporciona un archivo o pega texto

journal.window.import.status.text.select.a.file.to.import = selecciona un archivo para importar

journal.window.import.status.text.the.date.is.required.before.starting = la fecha es obligatoria antes de iniciar la importación.

journal.window.import.status.text.unknown.error = error desconocido

journal.window.import.status.text.validation.failed = Falló la validación

journal.window.import.status.unconfirmed = sin confirmar

journal.window.import.strings.activities.activities = actividades

journal.window.import.strings.artifact.paths.artifact.paths = rutas de artefactos

journal.window.import.strings.body.didnt.start.didn.t.start = no se inició

journal.window.import.strings.body.failed.not.brought.in = no se importó

journal.window.import.strings.body.partly.saved.partly.saved = guardado en parte

journal.window.import.strings.body.stopped.stopped = detenido

journal.window.import.strings.check.status.check.status = revisar el estado

journal.window.import.strings.checking.status.checking.status = revisando el estado…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = la identidad del propietario no coincide entre los diarios

journal.window.import.strings.completed.at.completed.at = completado el

journal.window.import.strings.completed.completed = completado

journal.window.import.strings.created.files.created.files = archivos creados

journal.window.import.strings.date.range.date.range = intervalo de fechas

journal.window.import.strings.date.source.date.source = fuente de la fecha

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = hora de la importación (sin fecha en la foto)

journal.window.import.strings.date.source.owner.chosen.by.you = elegida por ti

journal.window.import.strings.date.source.photo.from.photo = de la foto

journal.window.import.strings.decisions.decisions = decisiones

journal.window.import.strings.delete.import.delete.this.import = eliminar esta importación

journal.window.import.strings.detected.time.detected.time = hora detectada

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = no se pueden mostrar los detalles de la importación

journal.window.import.strings.entities.entities = entidades

journal.window.import.strings.entries.entries = entradas

journal.window.import.strings.error.error = error

journal.window.import.strings.facets.facets = facetas

journal.window.import.strings.failed.at.failed.at = falló el

journal.window.import.strings.failed.failed = falló

journal.window.import.strings.failed.line.failed.while.processing = falló durante el procesamiento

journal.window.import.strings.failed.stage.failed.stage = etapa fallida

journal.window.import.strings.file.file = archivo

journal.window.import.strings.file.size.file.size = tamaño del archivo

journal.window.import.strings.files.created.files.created = archivos creados

journal.window.import.strings.files.files = archivos

journal.window.import.strings.has.gaps.contains.gaps = contiene huecos

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = imagen guardada sin descripción visual

journal.window.import.strings.import.time.import.time = hora de la importación

journal.window.import.strings.imports.imports = importaciones

journal.window.import.strings.merge.highlights.merge.highlights = lo más relevante de la fusión

journal.window.import.strings.merge.summary.merge.summary = resumen de la fusión

journal.window.import.strings.mime.type.mime.type = tipo mime

journal.window.import.strings.not.started.not.started = sin iniciar

journal.window.import.strings.nothing.to.import.nothing.to.import = nada que importar

journal.window.import.strings.original.file.original.file = archivo original

journal.window.import.strings.pending.pending = pendiente

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = sin fecha en la foto · colocada a la hora de la importación

journal.window.import.strings.preparing.preview.preparing.preview = preparando la vista previa…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = no se pudo preparar una vista previa. vuelve a intentarlo.

journal.window.import.strings.preview.import.preview.import = previsualizar la importación

journal.window.import.strings.processing.facts.processing.facts = detalles del procesamiento

journal.window.import.strings.processing.processing = procesando…

journal.window.import.strings.profile.link.review.profile.settings = revisar la configuración del perfil

journal.window.import.strings.raw.payload.raw.payload = carga útil en bruto

journal.window.import.strings.running.running = en ejecución

journal.window.import.strings.saved.saved = guardado

journal.window.import.strings.segments.segments = segmentos

journal.window.import.strings.setting.setting = contexto

journal.window.import.strings.source.source = fuente

journal.window.import.strings.staged.entities.staged.entities = entidades retenidas, no agregadas

journal.window.import.strings.staging.staging = preparación

journal.window.import.strings.start.import.start.import = iniciar la importación

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = no se pudo confirmar si la importación se inició. revisa el estado antes de hacer cualquier otra cosa.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = este archivo está guardado, pero su historial no confirma si la importación se inició.

journal.window.import.strings.start.unknown.start.status.unknown = estado de inicio desconocido

journal.window.import.strings.starting.starting = iniciando…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = no se pudo cargar el estado de la importación. revisa de nuevo.

journal.window.import.strings.status.unavailable.import.status.unavailable = estado de la importación no disponible

journal.window.import.strings.summary.errors.summary.errors = errores del resumen

journal.window.import.strings.target.day.target.day = día de destino

journal.window.import.strings.unavailable.pages.unavailable.pages = páginas no disponibles

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = no se pudo confirmar que esta importación terminó.

journal.window.import.strings.unconfirmed.import.unconfirmed = importación sin confirmar

journal.window.import.strings.untimed.transcript = no se encontraron tiempos de turno en este archivo, así que entró como un solo segmento a la hora de inicio de la importación, con cada línea tal como está escrita. si tus transcripciones marcan los tiempos de una manera que el diario todavía no lee, { $ask_start }pídenos que la agreguemos{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = detalles de la subida

journal.window.import.strings.uploaded.at.uploaded.at = subido el

journal.window.import.strings.view.day.view.that.day = ver ese día

journal.window.import.unit.record = registro

journal.window.import.unit.records = registros

journal.window.import.visible.text.a.short.note.about.what.this = una nota breve sobre qué es esto, para encontrarlo más fácil después

journal.window.import.visible.text.checking.import = revisando la importación…

journal.window.import.visible.text.completed = completado

journal.window.import.visible.text.configure.and.start = opciones

journal.window.import.visible.text.contains.gaps = contiene huecos

journal.window.import.visible.text.content = contenido

journal.window.import.visible.text.couldn.t.check.status.reload.to = no se pudo revisar el estado. recarga para volver a intentarlo.

journal.window.import.visible.text.couldn.t.load.import.details = no se pudieron cargar los detalles de la importación.

journal.window.import.visible.text.couldn.t.load.more.imports = no se pudieron cargar más importaciones.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = no se pudo cargar esta opción. reabre la importación para volver a intentarlo.

journal.window.import.visible.text.couldn.t.save.this.choice.try = no se pudo guardar esta opción. vuelve a intentarlo.

journal.window.import.visible.text.date.range = intervalo de fechas:

journal.window.import.visible.text.drop.a.file.here.or.choose = suelta un archivo aquí o elige uno

journal.window.import.visible.text.duration = duración:

journal.window.import.visible.text.entities.seeded = entidades creadas al inicio:

journal.window.import.visible.text.entries.written = entradas escritas:

journal.window.import.visible.text.error = error:

journal.window.import.visible.text.error.loading.content = error al cargar el contenido

journal.window.import.visible.text.error.loading.content.variant2 = Error al cargar el contenido

journal.window.import.visible.text.folder.saved.but.import.setup.could = carpeta guardada, pero no se pudo confirmar la configuración de importación. revisa tus importaciones antes de elegirla otra vez.

journal.window.import.visible.text.import.id = id de la importación:

journal.window.import.visible.text.leave.this.empty.to.use.recording = deja el campo vacío para usar los nombres de las grabaciones. pon el manifiesto y las grabaciones en la misma carpeta seleccionada. el manifiesto puede indicar sus propias horas.

journal.window.import.visible.text.loading = cargando…

journal.window.import.visible.text.loading.content = cargando el contenido…

journal.window.import.visible.text.loading.imports = cargando importaciones…

journal.window.import.visible.text.no.content.available = No hay contenido disponible

journal.window.import.visible.text.no.creation.date.was.found.in = no se encontró una fecha de creación en este archivo. elige su fecha, o conserva la fecha de subida.

journal.window.import.visible.text.no.items.found = no se encontraron elementos

journal.window.import.visible.text.optional = (opcional)

journal.window.import.visible.text.original.saved.description.unavailable = original guardado (descripción no disponible)

journal.window.import.visible.text.overview = resumen

journal.window.import.visible.text.overview.unavailable = resumen no disponible

journal.window.import.visible.text.paste.text.or.drop.a.file = pega texto o suelta un archivo. confirmarás la fecha antes de que se importe.

journal.window.import.visible.text.preparing.preview = preparando la vista previa…

journal.window.import.visible.text.preview.import = previsualizar la importación

journal.window.import.visible.text.preview.then.merge.your.archive = previsualiza y luego fusiona tu archivo comprimido

journal.window.import.visible.text.preview.your.recordings = previsualiza tus grabaciones

journal.window.import.visible.text.progress = progreso

journal.window.import.visible.text.ready.to.sync.recordings.into.your = ya se pueden sincronizar las grabaciones en tu diario.

journal.window.import.visible.text.saving.folder.this.can.take.a = guardando la carpeta… esto puede tardar un rato con una carpeta grande.

journal.window.import.visible.text.select.this.tab.to.browse.imported = selecciona esta pestaña para explorar el contenido importado

journal.window.import.visible.text.stalled = sin avance

journal.window.import.visible.text.stalled.no.updates.in.minutes = sin avance: van 10 minutos sin actualizaciones.

journal.window.import.visible.text.start.import = iniciar la importación

journal.window.import.visible.text.starting = iniciando

journal.window.import.visible.text.status.unavailable = estado no disponible

journal.window.import.visible.text.still.working = todavía en curso…

journal.window.import.visible.text.the.zip.includes.your.settings.and = el ZIP incluye tu configuración y tus credenciales. omite registros de procesamiento, índices y cachés reconstruibles, bloqueos y archivos temporales. la fusión conserva los ajustes y conexiones del diario de destino.

journal.window.import.visible.text.this.import.could.not.be.confirmed = no se pudo confirmar esta importación. revisa tus importaciones antes de elegirla otra vez.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = no se pudo confirmar que esta importación terminó.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = este { $slot1 } usa sus propias fechas. puedes elegir una fecha para este archivo.

journal.window.import.visible.text.turn.this.on.if.you.want = se aplica a esta importación y a las próximas del mismo tipo. con la opción desactivada, el diario retira las copias subidas después de leerlas. las importaciones anteriores quedan como están.

journal.window.import.visible.text.unconfirmed = sin confirmar

journal.window.import.visible.text.unknown.import.source = fuente de importación desconocida

journal.window.import.visible.text.upload.your.file = sube tu archivo

journal.window.import.visible.text.uploading.your.file.keep.this.page = subiendo tu archivo… mantén esta página abierta hasta que termine.

journal.window.import.visible.text.validate = validar

journal.window.import.visible.text.validating = validando

journal.window.import.window.explanation.could.not.preview.this.import = no se pudo previsualizar esta importación

journal.window.import.window.explanation.failed.to.save.import = No se pudo guardar la importación

journal.window.import.window.explanation.failed.to.save.import.settings = No se pudo guardar la configuración de la importación

journal.window.import.window.explanation.failed.to.start.import = No se pudo iniciar la importación

journal.window.import.window.explanation.malformed.import.history.response = Respuesta mal formada del historial de importación

journal.window.import.window.explanation.stalled.no.updates.in.minutes = sin avance: van 10 minutos sin actualizaciones

journal.window.import.window.explanation.thinking.progress.is.unavailable = el progreso del razonamiento no está disponible

journal.window.import.handoff.origin.browser = de tu navegador

journal.window.import.handoff.origin.cli = desde la línea de comandos

journal.window.import.handoff.origin.linux = desde la app de solstone para linux

journal.window.import.handoff.origin.macos = desde la app de solstone para mac

journal.window.import.handoff.origin.windows = desde la app de solstone para windows

journal.window.import.handoff.origin.ios = desde la app de solstone para iphone y ipad

journal.window.import.handoff.origin.android = desde la app de solstone para android

journal.window.import.handoff.origin.desktop = desde una computadora

journal.window.import.handoff.origin.mobile = desde un dispositivo móvil

journal.window.import.handoff.device = desde { $device }

journal.window.import.handoff.waiting = en espera de enviar { $name }

journal.window.import.handoff.sending = enviando { $name }

journal.window.import.handoff.delivered = { $name } llegó a tu diario

journal.window.import.handoff.busy = la app todavía está agregando archivos. vuelve a intentarlo en un momento.

journal.window.import.handoff.cancelled = ningún archivo elegido

journal.window.import.handoff.refused = la app no pudo agregar este archivo. vuelve a intentarlo.

journal.window.import.handoff.health.review = revisar la importación de Apple Health

journal.window.import.handoff.health.expiry = revisa esta exportación en menos de una hora, antes de que tu diario quite la copia en espera.

journal.window.import.handoff.date = elige una fecha, o déjala en blanco para que tu diario elija.

journal.window.import.handoff.notebook = nombre del cuaderno (opcional)

journal.window.import.handoff.health.unavailable = no se pudo abrir esta exportación. elígela otra vez para revisarla.

journal.window.backup.notice.title.raised = la copia de seguridad ha estado fallando

journal.window.backup.notice.title.cleared = la copia de seguridad vuelve a funcionar

journal.window.backup.notice.failure.auth.failed = la clave de tu diario no pudo abrir la copia en el destino de la copia de seguridad. abre esa sección para revisarlo.

journal.window.backup.notice.failure.repo.missing = no se encontró una copia en el destino. abre la sección de copia de seguridad para revisarlo.

journal.window.backup.notice.failure.broker.unreachable = no se pudo conectar con la copia de seguridad cifrada. abre la copia de seguridad para ver detalles.

journal.window.backup.notice.failure.rclone.unavailable = falta un componente de la copia de seguridad cifrada donde se ejecuta tu diario. abre esa sección para ver detalles.

journal.window.backup.notice.failure.restic.unavailable = la copia de seguridad cifrada no puede funcionar donde corre tu diario. abre esa sección para ver detalles.

journal.window.backup.notice.failure.hosted.entitlement.inactive = la copia de seguridad cifrada está desactivada en el portal de servicios. abre esa sección para ver detalles.

journal.window.backup.notice.failure.binding.invalid = se rechazó el enlace de tu diario con la copia de seguridad cifrada. abre esa sección para ver detalles.

journal.window.backup.notice.failure.repository.unsupported = el repositorio configurado no coincide con su almacenamiento. abre la sección de copia de seguridad para cambiarlo.

journal.window.backup.notice.failure.timeout = el último intento se quedó sin tiempo. abre la copia de seguridad para ver detalles.

journal.window.backup.notice.failure.locked = el destino estaba ocupado con el mantenimiento. abre la sección de copia de seguridad para ver detalles.

journal.window.backup.notice.failure.unknown = el último intento se detuvo con un error. abre la copia de seguridad para ver detalles.

journal.window.backup.notice.recovery.incomplete = el último intento de copia de seguridad terminó, pero no se pudo leer parte de tu diario. abre la copia de seguridad para ver detalles.

journal.window.backup.notice.recovery.complete = el último intento de copia de seguridad terminó. abre la copia de seguridad para ver detalles.

journal.window.backup.detail.path.line.break = la ruta del diario contiene un salto de línea

journal.window.backup.detail.bin.parent = el ejecutable actual no tiene directorio padre

journal.window.backup.detail.bin.directory = el ejecutable actual no está en un directorio { $bin_directory }

journal.window.backup.detail.package.root = no se encontró el directorio raíz del paquete

journal.window.ingest.notice.app.newer = la app de solstone de ese dispositivo es más nueva que tu diario. actualiza tu diario.

journal.window.ingest.notice.app.older = la app de solstone de ese dispositivo es demasiado antigua para tu diario. actualiza la app de solstone en ese dispositivo.

journal.window.ingest.notice.cleared.named = tu diario vuelve a aceptar subidas de { $device_name }

journal.window.ingest.notice.cleared.unnamed = tu diario vuelve a aceptar subidas de uno de tus dispositivos

journal.window.ingest.notice.raised.named = tu diario está rechazando subidas de { $device_name }

journal.window.ingest.notice.raised.unnamed = tu diario está rechazando subidas de uno de tus dispositivos

journal.window.ingest.notice.tmux.newer = solstone para tmux en ese dispositivo es más nuevo que tu diario. actualiza tu diario.

journal.window.ingest.notice.tmux.older = solstone para tmux en ese dispositivo es demasiado antiguo para tu diario. actualiza solstone para tmux.

journal.window.import.ox.tray.heading = desde este dispositivo

journal.window.import.ox.tray.review.heading = en espera de tu revisión

journal.window.import.ox.tray.waiting = en espera en la app de solstone

journal.window.import.ox.tray.sending.device = enviando desde tu { $device }…

journal.window.import.ox.tray.sending.generic = enviando a tu diario…

journal.window.import.ox.tray.review.detail = se guardó en tu diario. previsualiza y confirma para empezar.

journal.window.import.ox.tray.review.action = revisar y confirmar

journal.window.import.ox.tray.in.journal.stage = en tu diario · { $stage }

journal.window.import.ox.tray.in.journal = en tu diario

journal.window.import.ox.tray.completed.summary = completada · { $summary }

journal.window.import.ox.tray.view.import = ver la importación

journal.window.import.ox.tray.attention.badge = necesita atención

journal.window.import.ox.tray.attention.retryable = abre la importación en la app de solstone para volver a intentarlo o quitarla.

journal.window.import.ox.tray.attention.remove = abre la importación en la app de solstone para quitarla.

journal.window.import.ox.status.ready.to.review = lista para revisar

journal.window.import.ox.history.review.link = revisar y confirmar

journal.window.import.ox.detail.checking = revisando qué hay en { $name }…

journal.window.import.ox.detail.try.preview.again = reintentar la vista previa

journal.window.import.ox.detail.found.heading = lo que tu diario encontró

journal.window.import.ox.detail.space.available = se necesitan unos { $need } · hay { $free } libres donde está tu diario

journal.window.import.ox.detail.space.insufficient = falta espacio donde está tu diario para hacer esta importación. libera espacio ahí y vuelve a intentarlo.

journal.window.import.ox.detail.nothing.new = nada nuevo para traer de este archivo.

journal.window.import.ox.detail.facet.label = ¿en qué faceta deben ir?

journal.window.import.ox.detail.context.label = contexto (opcional)

journal.window.import.ox.detail.context.hint = una nota breve sobre qué es esto, para encontrarlo más fácil después

journal.window.import.ox.detail.expiry.note = si sales sin empezar, tu diario quita la copia en espera después de una hora.

journal.window.import.ox.detail.discard.button = descartar la copia en espera

journal.window.import.ox.detail.discard.title = ¿descartar esta copia en espera?

journal.window.import.ox.detail.discard.body = se quita de tu diario el archivo en espera. todavía no se ha importado nada.

journal.window.import.ox.detail.discard.confirm = descartar

journal.window.import.ox.detail.discard.cancel = cancelar

journal.window.import.ox.detail.expired.badge = vencida

journal.window.import.ox.detail.expired.body = se quitó la copia en espera porque pasó una hora sin iniciar la importación.

journal.window.import.ox.detail.expired.recovery = si lo agregaste desde una app de solstone, abre la importación ahí para enviarlo de nuevo, o vuelve a las importaciones para elegir el archivo otra vez.

journal.window.import.ox.detail.back.to.imports = volver a las importaciones

journal.window.import.ox.detail.keep.originals.hint = se aplica a esta importación y a las próximas del mismo tipo. si desactivas esta opción, las copias que subas se quitan de tu diario después de leerlas. las importaciones anteriores quedan como están.

journal.window.import.ox.discard.journal.busy = el diario está ocupado

journal.window.import.ox.discard.import.locked = la importación está bloqueada

journal.window.import.ox.discard.import.active = la importación está activa ahora

journal.window.import.ox.discard.metadata.unverified = no se pueden verificar los metadatos de la importación

journal.window.import.ox.discard.not.waiting = la importación ya no está en espera de empezar

journal.window.import.ox.discard.already.started = la importación ya se inició o ya se procesó

journal.window.import.ox.detail.no.facet = sin faceta

journal.window.import.preview.apple.workouts.label =
    { $quantity ->
    [one] entrenamiento
    [many] entrenamientos
   *[other] entrenamientos
    }

journal.window.import.preview.apple.nights.label =
    { $quantity ->
    [one] noche compuesta a partir de etapas de sueño
    [many] noches compuestas a partir de etapas de sueño
   *[other] noches compuestas a partir de etapas de sueño
    }

journal.window.import.preview.apple.readings.label =
    { $quantity ->
    [one] medición
    [many] mediciones
   *[other] mediciones
    }

journal.window.import.preview.apple.mindful.label =
    { $quantity ->
    [one] sesión de atención plena
    [many] sesiones de atención plena
   *[other] sesiones de atención plena
    }

journal.window.import.preview.apple.daily.totals.label =
    { $quantity ->
    [one] total diario
    [many] totales diarios
   *[other] totales diarios
    }

journal.window.import.preview.apple.logged.label =
    { $quantity ->
    [one] entrada registrada
    [many] entradas registradas
   *[other] entradas registradas
    }

journal.window.import.content.type.document = documento

journal.window.stored.document.type = **Tipo:** Documento

journal.window.stored.document.pages = **Páginas:** { $count }

journal.window.stored.document.date = **Fecha:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = desconocido

journal.window.stored.document.pages.count =
    { $quantity ->
    [one] 1 página
    [many] { $count } páginas
   *[other] { $count } páginas
    }

journal.window.stored.document.calls.count =
    { $quantity ->
    [one] 1 llamada al modelo
    [many] { $count } llamadas al modelo
   *[other] { $count } llamadas al modelo
    }

journal.window.stored.document.extraction = **Extracción:** { $engine } ({ $pages }). de la capa de texto: { $text_layer }, extraídas por el modelo: { $model_extracted }, no disponibles: { $unavailable }, con descripción de imagen: { $image_described }. { $model_calls }.

journal.window.stored.document.extraction.recognized = **Extracción:** { $engine } · { $pages }; con capa de texto: { $text_layer }, con texto reconocido: { $recognized }, extraídas por el modelo: { $model_extracted }, no disponibles: { $unavailable }, con descripción de imagen: { $image_described }; { $model_calls }

journal.window.stored.document.worker.warnings = **Advertencias del extractor:**

journal.window.stored.document.page.heading = ## Página { $page }

journal.window.stored.document.marker.model.extracted.raster = > [extraído por el modelo de la imagen de la página — puede contener errores; original: { $path }]

journal.window.stored.document.marker.model.extracted = > [extraído por el modelo de la imagen de la página — puede contener errores]

journal.window.stored.document.marker.image.description.raster = > [descripción de la imagen — generada por el modelo; original: { $path }]

journal.window.stored.document.marker.image.description = > [descripción de la imagen — generada por el modelo]

journal.window.stored.document.marker.page.text.unavailable.raster = > [texto de la página no disponible — { $reason }; imagen de la página conservada en { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [texto de la página no disponible — { $reason }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [texto de la página no disponible — { $reason }; no se pudo producir una imagen de la página]

journal.window.stored.document.marker.image.description.unavailable.raster = > [descripción de la imagen no disponible — { $reason }; imagen de la página conservada en { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [descripción de la imagen no disponible — { $reason }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [descripción de la imagen no disponible — { $reason }; no se pudo producir una imagen de la página]

journal.window.stored.image.type = **Tipo:** Imagen

journal.window.stored.image.format = **Formato:** { $format }

journal.window.stored.image.dimensions = **Dimensiones:** { $width }×{ $height }

journal.window.stored.image.date = **Fecha:** { $date }

journal.window.stored.image.caption = **Pie de foto:**

journal.window.stored.image.description.header = > [descripción de la imagen — derivada del modelo]

journal.window.stored.image.description.unavailable = > no disponible — { $reason }

journal.window.stored.event.all.day.single = **{ $date }** (todo el día)

journal.window.stored.event.all.day.multi =
    { $quantity ->
    [one] **{ $date }** ({ $days } día)
    [many] **{ $date }** ({ $days } días)
   *[other] **{ $date }** ({ $days } días)
    }

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } min)

journal.window.stored.event.preview.all.day = todo el día

journal.window.stored.event.preview.days =
    { $quantity ->
    [one] { $days } día
    [many] { $days } días
   *[other] { $days } días
    }

journal.window.stored.event.repeats = Se repite: { $rule }

journal.window.stored.event.where = Dónde: { $location }

journal.window.stored.event.with = Con: { $names }

journal.window.stored.event.rrule.daily = diariamente

journal.window.stored.event.rrule.weekly = semanalmente

journal.window.stored.event.rrule.monthly = Mensualmente

journal.window.stored.event.rrule.yearly = Anualmente

journal.window.stored.event.rrule.every.days = Cada { $interval } días

journal.window.stored.event.rrule.every.weeks = Cada { $interval } semanas

journal.window.stored.event.rrule.every.months = Cada { $interval } meses

journal.window.stored.event.rrule.every.years = Cada { $interval } años

journal.window.stored.event.rrule.on.days = { $base }, días: { $days }

journal.window.stored.event.rrule.on.monthday = { $base } el día { $days }

journal.window.stored.event.rrule.in.months = { $base } en { $months }

journal.window.stored.event.rrule.count =
    { $quantity ->
    [one] { $base }, 1 vez
    [many] { $base }, { $count } veces
   *[other] { $base }, { $count } veces
    }

journal.window.stored.event.rrule.until = { $base }, hasta { $until }

journal.window.stored.event.rrule.weekday.mon = lun

journal.window.stored.event.rrule.weekday.tue = mar

journal.window.stored.event.rrule.weekday.wed = mié

journal.window.stored.event.rrule.weekday.thu = jue

journal.window.stored.event.rrule.weekday.fri = vie

journal.window.stored.event.rrule.weekday.sat = sáb

journal.window.stored.event.rrule.weekday.sun = dom

journal.window.stored.event.rrule.month.jan = ene

journal.window.stored.event.rrule.month.feb = feb

journal.window.stored.event.rrule.month.mar = mar

journal.window.stored.event.rrule.month.apr = abr

journal.window.stored.event.rrule.month.may = may

journal.window.stored.event.rrule.month.jun = jun

journal.window.stored.event.rrule.month.jul = jul

journal.window.stored.event.rrule.month.aug = ago

journal.window.stored.event.rrule.month.sep = sep

journal.window.stored.event.rrule.month.oct = oct

journal.window.stored.event.rrule.month.nov = nov

journal.window.stored.event.rrule.month.dec = dic

journal.window.import.response.evernote.preview.dated = { $notes }, de { $first } a { $last }. { $attachments }.

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted =
    { $quantity ->
    [one] 1 nota tiene una parte cifrada que quedará fuera.
    [many] { $count } notas tienen una parte cifrada que quedará fuera.
   *[other] { $count } notas tienen una parte cifrada que quedará fuera.
    }

journal.window.import.response.evernote.count.note =
    { $quantity ->
    [one] 1 nota
    [many] { $count } notas
   *[other] { $count } notas
    }

journal.window.import.response.evernote.count.attachment =
    { $quantity ->
    [one] 1 adjunto
    [many] { $count } adjuntos
   *[other] { $count } adjuntos
    }

journal.window.import.response.evernote.finish.brought.in =
    { $quantity ->
    [one] trajo 1 nota.
    [many] trajo { $count } notas.
   *[other] trajo { $count } notas.
    }

journal.window.import.response.evernote.finish.brought.in.changed =
    { $quantity ->
    [one] trajo cambios en 1 nota que ya estaba aquí.
    [many] trajo cambios en { $count } notas que ya estaban aquí.
   *[other] trajo cambios en { $count } notas que ya estaban aquí.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.attachments.single.note =
    { $quantity ->
    [one] 1 adjunto entró con ella.
    [many] { $count } adjuntos entraron con ella.
   *[other] { $count } adjuntos entraron con ella.
    }

journal.window.import.response.evernote.finish.attachments =
    { $quantity ->
    [one] 1 adjunto entró con ellas.
    [many] { $count } adjuntos entraron con ellas.
   *[other] { $count } adjuntos entraron con ellas.
    }

journal.window.import.response.evernote.finish.dated.after.today =
    { $quantity ->
    [one] 1 nota está fechada después de hoy y quedó fuera.
    [many] { $count } notas están fechadas después de hoy y quedaron fuera.
   *[other] { $count } notas están fechadas después de hoy y quedaron fuera.
    }

journal.window.import.response.evernote.finish.no.date =
    { $quantity ->
    [one] 1 nota no tiene fecha y quedó fuera.
    [many] { $count } notas no tienen fecha y quedaron fuera.
   *[other] { $count } notas no tienen fecha y quedaron fuera.
    }

journal.window.import.response.evernote.finish.ended.early =
    { $quantity ->
    [one] esta exportación terminó antes de tiempo. entró 1 nota.
    [many] esta exportación terminó antes de tiempo. entraron { $count } notas.
   *[other] esta exportación terminó antes de tiempo. entraron { $count } notas.
    }

journal.window.import.response.evernote.finish.already.in.journal = estas notas ya están en tu diario.

journal.window.stored.evernote.encrypted = una parte de esta nota está cifrada en Evernote. esa parte no se importó.

journal.window.stored.evernote.attachment.missing = falta un archivo adjunto en esta exportación.

journal.window.stored.evernote.attachment.unmatched = un archivo adjunto no coincidió con esta nota, así que se dejó fuera.

journal.window.stored.evernote.attachment.oversized = un adjunto supera los 25 MB y quedó fuera.

journal.window.stored.evernote.tags = etiquetas: { $tags }

journal.window.stored.evernote.author = autor: { $author }

journal.window.stored.evernote.url = url: { $url }

journal.window.stored.evernote.task.due = { $title }, vence el { $due }

journal.window.import.content.fallback.note = Nota

journal.window.import.content.fallback.conversation.numbered = Conversación { $number }

journal.window.import.content.fallback.activity.numbered = Actividad { $number }

journal.window.import.content.fallback.conversation.segment = Segmento de conversación

journal.window.import.content.fallback.image = Importación de imagen

journal.window.import.content.fallback.audio = Importación de audio

journal.window.import.content.fallback.event.untitled = Evento sin título

journal.window.import.content.speaker.you = Tú

journal.window.import.content.speaker.human = Humano

journal.window.import.content.speaker.assistant = Asistente

journal.window.import.content.speaker.unknown = Desconocido

journal.window.import.status.error.failed = no se pudo importar

journal.window.import.status.error.unconfirmed = no se pudo confirmar que esta importación terminó.

journal.window.import.status.error.unavailable = estado de la importación no disponible

journal.window.import.status.error.never.completed = La importación nunca se completó

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.stage.storage = revisando el estado guardado

journal.window.import.status.stage.timeout = tiempo de espera agotado

journal.window.import.status.stage.publication = guardando en tu diario

journal.window.import.status.stage.finalization = terminando

journal.window.import.status.stage.interrupted = interrumpido

journal.window.import.status.stage.execution = procesando el archivo

journal.window.import.response.error.could.not.read.progress = no se pudo leer el avance de la importación

journal.window.stored.body.summary.heading = # importación de { $source }

journal.window.stored.body.summary.windows.count =

    { $quantity ->
        [one] 1 parte de tu diario
        [many] { $count } partes de tu diario
       *[other] { $count } partes de tu diario
    }

journal.window.stored.body.summary.counts.base = se escribió en { $written }, sin cambios: { $unchanged }, ilegibles y sin tocar: { $unreadable }.

journal.window.stored.body.summary.counts.stayed = se escribió en { $written }, sin cambios: { $unchanged }, siguen eliminadas: { $stayed_deleted }, ilegibles y sin tocar: { $unreadable }.

journal.window.stored.body.summary.held.back.reading = { $quantity ->
        [one] 1 medición no se agregó, porque no se pudo leer la parte del diario a la que pertenece.
        [many] { $count } de mediciones no se agregaron, porque no se pudo leer la parte del diario a la que pertenecen.
       *[other] { $count } mediciones no se agregaron, porque no se pudo leer la parte del diario a la que pertenecen.
    }

journal.window.stored.body.summary.placed.zone = Se usó { $zone } para asignar los días y las horas.

journal.window.stored.body.summary.facet.chosen = las entradas nuevas se archivan bajo la faceta { $facet }.

journal.window.stored.body.summary.facet.none = no se eligió una faceta para esta importación. solo los agentes con acceso a todo tu diario pueden leer las entradas sin faceta. un agente con acceso a facetas específicas no puede leerlas.

journal.window.stored.body.summary.split.rows =

    { $quantity ->
        [one] 1 entrada nueva se guardó por separado de entradas anteriores en el mismo lapso de tiempo, así que cada una conserva su propia faceta.
        [many] { $count } entradas nuevas se guardaron por separado de entradas anteriores en el mismo lapso de tiempo, así que cada una conserva su propia faceta.
       *[other] { $count } entradas nuevas se guardaron por separado de entradas anteriores en el mismo lapso de tiempo, así que cada una conserva su propia faceta.
    }

journal.window.stored.body.summary.retained.revisions =

    { $quantity ->
        [one] 1 entrada actualizada se quedó bajo { $facets }, donde ya estaba archivada.
        [many] { $count } entradas actualizadas se quedaron bajo { $facets }, donde ya estaban archivadas.
       *[other] { $count } entradas actualizadas se quedaron bajo { $facets }, donde ya estaban archivadas.
    }

journal.window.stored.body.summary.kept.unfiled = algunas entradas anteriores se quedaron sin faceta. solo un agente que puede leer todo tu diario puede leerlas.

journal.window.stored.body.summary.took.facet =

    { $quantity ->
        [one] 1 parte de tu diario tomó la faceta de la entrada que Oura movió a ella, así que lo que hay en ella es legible bajo esa faceta.
        [many] { $count } partes de tu diario tomaron cada una la faceta de la entrada que Oura movió a ella, así que lo que hay en ellas es legible bajo esa faceta.
       *[other] { $count } partes de tu diario tomaron cada una la faceta de la entrada que Oura movió a ella, así que lo que hay en ellas es legible bajo esa faceta.
    }

journal.window.stored.body.summary.kept.facet =

    { $quantity ->
        [one] 1 parte de tu diario ya lleva una faceta de una importación anterior, así que lo que agregó esta importación también es legible bajo esa faceta.
        [many] { $count } partes de tu diario ya llevan una faceta de una importación anterior, así que lo que agregó esta importación también es legible bajo esa faceta.
       *[other] { $count } partes de tu diario ya llevan una faceta de una importación anterior, así que lo que agregó esta importación también es legible bajo esa faceta.
    }

journal.window.stored.body.summary.refiled =

    { $quantity ->
        [one] 1 parte de tu diario ya guardaba registros, y esos ahora están archivados bajo esta faceta en lugar de la que tenían.
        [many] { $count } partes de tu diario ya guardaban registros, y esos ahora están archivados bajo esta faceta en lugar de la que tenían.
       *[other] { $count } partes de tu diario ya guardaban registros, y esos ahora están archivados bajo esta faceta en lugar de la que tenían.
    }

journal.window.stored.body.summary.listed.moved = { $quantity ->
    [one] 1 registro que ya aparece en la vista de actividades pasó a la faceta de esta importación, desde { $facets }.
    [many] { $count } de registros que ya aparecen en la vista de actividades pasaron a la faceta de esta importación, desde { $facets }.
   *[other] { $count } registros que ya aparecen en la vista de actividades pasaron a la faceta de esta importación, desde { $facets }.
}

journal.window.stored.body.summary.listed.over.some.none.shown =

    { $quantity ->
        [one] el resto de lo ya listado se quedó donde estaba: en total se habría movido 1 registro, y no se te mostró ninguno.
        [many] el resto de lo ya listado se quedó donde estaba: en total se habrían movido { $count } registros, y no se te mostró ninguno.
       *[other] el resto de lo ya listado se quedó donde estaba: en total se habrían movido { $count } registros, y no se te mostró ninguno.
    }

journal.window.stored.body.summary.listed.over.some.shown =

    { $quantity ->
        [one] el resto de lo ya listado se quedó donde estaba: en total se habría movido 1 registro, y se te dijo { $shown }.
        [many] el resto de lo ya listado se quedó donde estaba: en total se habrían movido { $count } registros, y se te dijo { $shown }.
       *[other] el resto de lo ya listado se quedó donde estaba: en total se habrían movido { $count } registros, y se te dijo { $shown }.
    }

journal.window.stored.body.summary.listed.over.none.none.shown =

    { $quantity ->
        [one] nada de lo ya listado se movió: se habría movido 1 registro, y no se te mostró ninguno.
        [many] nada de lo ya listado se movió: se habrían movido { $count } registros, y no se te mostró ninguno.
       *[other] nada de lo ya listado se movió: se habrían movido { $count } registros, y no se te mostró ninguno.
    }

journal.window.stored.body.summary.listed.over.none.shown =

    { $quantity ->
        [one] nada de lo ya listado se movió: se habría movido 1 registro, y se te dijo { $shown }.
        [many] nada de lo ya listado se movió: se habrían movido { $count } registros, y se te dijo { $shown }.
       *[other] nada de lo ya listado se movió: se habrían movido { $count } registros, y se te dijo { $shown }.
    }

journal.window.stored.body.summary.joined.hidden =

    { $quantity ->
        [one] 1 registro se unió a un entrenamiento que habías ocultado, así que también queda oculto.
        [many] { $count } registros se unieron a un entrenamiento que habías ocultado, así que también quedan ocultos.
       *[other] { $count } registros se unieron a un entrenamiento que habías ocultado, así que también quedan ocultos.
    }

journal.window.stored.body.summary.earlier.waiting =

    { $quantity ->
        [one] 1 entrenamiento anterior de Strava todavía no se pudo actualizar, así que puede aparecer dos veces junto a lo que agregó esta importación hasta que se actualice.
        [many] { $count } entrenamientos anteriores de Strava todavía no se pudieron actualizar, así que pueden aparecer dos veces junto a lo que agregó esta importación hasta que se actualicen.
       *[other] { $count } entrenamientos anteriores de Strava todavía no se pudieron actualizar, así que pueden aparecer dos veces junto a lo que agregó esta importación hasta que se actualicen.
    }

journal.window.stored.body.summary.activities.shown =

    { $quantity ->
        [one] 1 entrenamiento, noche de sueño o sesión de atención plena ahora se muestra en su día.
        [many] { $count } de los entrenamientos, las noches de sueño y las sesiones de atención plena ahora se muestran en sus días.
       *[other] { $count } de los entrenamientos, las noches de sueño y las sesiones de atención plena ahora se muestran en sus días.
    }

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
    [one] 1 entrenamiento, noche de sueño o sesión de atención plena no aparece en la vista de actividades, porque esa parte de tu diario no tiene faceta.
    [many] { $count } de los entrenamientos, las noches de sueño y las sesiones de atención plena no aparecen en la vista de actividades, porque esas partes de tu diario no tienen faceta.
   *[other] { $count } de los entrenamientos, las noches de sueño y las sesiones de atención plena no aparecen en la vista de actividades, porque esas partes de tu diario no tienen faceta.
}

journal.window.stored.body.summary.activities.refreshed =

    { $quantity ->
        [one] 1 entrenamiento, noche de sueño o sesión de atención plena ahora muestra el horario o tipo que cambió en esta importación.
        [many] { $count } de los entrenamientos, las noches de sueño y las sesiones de atención plena ahora muestran los cambios de horario o tipo de esta importación.
       *[other] { $count } de los entrenamientos, las noches de sueño y las sesiones de atención plena ahora muestran los cambios de horario o tipo de esta importación.
    }

journal.window.stored.body.summary.activities.refused = No se pudieron mostrar algunos entrenamientos, noches de sueño o sesiones de atención plena en { $facets }. El diario volverá a intentarlo en la próxima importación.

journal.window.stored.body.summary.overlapping.nights = { $count } de las noches de Oura en esta importación se superponen con otra. cada una se conserva como Oura la dio, así que si Oura archivó una noche cambiada como una nueva, aparecen las dos.

journal.window.stored.body.summary.entries.stayed.deleted =

    { $quantity ->
        [one] 1 entrada no se agregó, porque eliminaste la parte del diario a la que pertenece.
        [many] { $count } entradas no se agregaron, porque eliminaste la parte del diario a la que pertenecen.
       *[other] { $count } entradas no se agregaron, porque eliminaste la parte del diario a la que pertenecen.
    }

journal.window.stored.body.summary.deferred =

    { $quantity ->
        [one] { $source } movió 1 entrada a una hora del día anterior o siguiente. tu diario conserva la hora que guardó originalmente.
        [many] { $source } movió { $count } entradas a horas del día anterior o siguiente. tu diario conserva las horas que guardó originalmente.
       *[other] { $source } movió { $count } entradas a horas del día anterior o siguiente. tu diario conserva las horas que guardó originalmente.
    }

journal.window.stored.body.summary.moved.far =

    { $quantity ->
        [one] { $source } movió 1 entrada más de un día; tu diario la conserva donde se guardó primero.
        [many] { $source } movió { $count } entradas más de un día; tu diario las conserva donde se guardaron primero.
       *[other] { $source } movió { $count } entradas más de un día; tu diario las conserva donde se guardaron primero.
    }

journal.window.stored.body.summary.moved =

    { $quantity ->
        [one] { $source } ha cambiado desde entonces la hora de 1 entrada; el diario ahora la muestra en la hora nueva.
        [many] { $source } ha cambiado desde entonces las horas de { $count } entradas; el diario ahora las muestra en las horas nuevas.
       *[other] { $source } ha cambiado desde entonces las horas de { $count } entradas; el diario ahora las muestra en las horas nuevas.
    }

journal.window.stored.body.summary.section.held.back = ## Sin agregar por ahora

journal.window.stored.body.summary.section.held.back.intro = Todavía sin agregar: puede que cada uno ya esté en una parte del diario que no se pudo leer. La próxima importación intenta otra vez.

journal.window.stored.body.summary.section.read = ## leído

journal.window.stored.body.summary.section.not.read = ## sin leer

journal.window.stored.body.summary.section.couldnt.be.read = ## no se pudo leer

journal.window.stored.body.summary.section.not.saved.yet = ## todavía sin guardar

journal.window.stored.body.summary.section.from.oura = ## De Oura

journal.window.stored.body.summary.section.not.written.in.full = ## No escrito por completo

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura devolvió estos datos, pero el diario no pudo guardarlos completos.

journal.window.stored.body.summary.unsure.bullet =

    { $quantity ->
        [one] - { $endpoint }: 1 sin agregar; el diario no puede saber si estaba en lo que eliminaste de { $days }
        [many] - { $endpoint }: { $count } sin agregar; el diario no puede saber si estaban en lo que eliminaste de { $days }
       *[other] - { $endpoint }: { $count } sin agregar; el diario no puede saber si estaban en lo que eliminaste de { $days }
    }

journal.window.stored.body.summary.replaced = Esta importación fue reemplazada por una posterior antes de que terminara.

journal.window.stored.body.summary.metric.heartrate = frecuencia cardíaca

journal.window.stored.body.summary.metric.daily.spo2 = oxígeno en sangre

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.daily.readiness = disposición

journal.window.stored.body.summary.metric.daily.sleep = puntuaciones de sueño

journal.window.stored.body.summary.metric.daily.activity = actividad diaria

journal.window.stored.body.summary.metric.daily.stress = estrés

journal.window.stored.body.summary.metric.daily.resilience = resiliencia

journal.window.stored.body.summary.metric.daily.cardiovascular.age = edad cardiovascular

journal.window.stored.body.summary.metric.sleep.time = horas sugeridas para acostarte

journal.window.stored.body.summary.metric.rest.mode.period = periodos de descanso

journal.window.stored.body.summary.metric.ring.configuration = detalles del anillo

journal.window.stored.body.summary.metric.tags = etiquetas

journal.window.stored.body.summary.metric.session = sesiones

journal.window.stored.body.summary.metric.workout = entrenamientos

journal.window.stored.body.summary.stage.end.before.start = terminó antes de empezar

journal.window.stored.body.summary.stage.row.too.large = demasiado grande para conservar

journal.window.stored.body.summary.stage.time = sin una hora que el diario pudiera leer

journal.window.stored.body.summary.stage.span.too.long = cubre un tramo de tiempo demasiado largo

journal.window.stored.body.summary.stage.type = sin un tipo que el diario pudiera leer

journal.window.stored.body.summary.facets.another = otra faceta

journal.window.stored.body.summary.facets.one = tu faceta { $facet }

journal.window.stored.body.summary.facets.many = tus facetas { $rest } y { $last }

journal.window.stored.body.summary.facets.earlier.only = un archivado anterior

journal.window.stored.body.summary.facets.with.earlier = { $named } y un archivado anterior

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura movió esto a una hora del día anterior o siguiente; tu diario conserva la hora que guardó primero

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura movió esto más de un día; tu diario conserva esto donde se guardó primero

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: todavía no se agregó. puede que ya esté en una parte del diario que no se pudo leer. si vuelves a importar ese día, el diario lo intenta de nuevo

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: no se pudo leer la parte del diario a la que corresponde. si vuelves a importar ese día, el diario lo intenta de nuevo

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: no se pudo mostrar en su día. si vuelves a importar ese día, el diario lo intenta de nuevo

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: los datos cambiaron en Oura y el diario todavía no termina de pasarlos a la nueva hora. si vuelves a importar ese día, el diario termina el cambio

journal.window.stored.body.summary.oura.days.heartrate = { $from } a { $to }

journal.window.stored.body.summary.oura.days.other = los días de Oura { $from } a { $to }

journal.window.stored.body.summary.oura.through.day = el día de Oura { $day }

journal.window.stored.body.summary.oura.read.heartrate =

    { $quantity ->
        [one] - { $endpoint }: se leyó 1 medición para { $days }
        [many] - { $endpoint }: se leyeron { $count } mediciones para { $days }
       *[other] - { $endpoint }: se leyeron { $count } mediciones para { $days }
    }

journal.window.stored.body.summary.oura.read.entries =

    { $quantity ->
        [one] - { $endpoint }: se leyó 1 entrada para { $days }
        [many] - { $endpoint }: se leyeron { $count } entradas para { $days }
       *[other] - { $endpoint }: se leyeron { $count } entradas para { $days }
    }

journal.window.stored.body.summary.oura.empty = - { $endpoint }: vacío: nada para { $days }

journal.window.stored.body.summary.oura.refusal.named = Oura indica que hace falta el permiso { $scopes }. para importar estos datos, vuelve a conectar Oura y concédelo

journal.window.stored.body.summary.oura.refusal.documented = hace falta el permiso "{ $scope }". para importar estos datos, vuelve a conectar Oura y concede ese permiso

journal.window.stored.body.summary.oura.refusal.not.named = Oura no dijo qué permiso necesita esto

journal.window.stored.body.summary.oura.refusal.said = Oura dijo: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: solicitud rechazada: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: Oura rechazó la solicitud a mitad de la lectura. se leyó todo hasta { $through }. luego, { $why }

journal.window.stored.body.summary.oura.failed = - { $endpoint }: falló: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: la lectura se interrumpió. se leyó todo hasta { $through }. luego, { $error }

journal.window.stored.body.summary.strava.added.none = ningún entrenamiento nuevo.

journal.window.stored.body.summary.strava.added.only =

    { $quantity ->
        [one] 1 entrenamiento agregado.
        [many] { $count } entrenamientos agregados.
       *[other] { $count } entrenamientos agregados.
    }

journal.window.stored.body.summary.strava.updated.only =

    { $quantity ->
        [one] ningún entrenamiento nuevo, 1 entrenamiento cambió desde la última importación y quedó al día.
        [many] ningún entrenamiento nuevo, { $updated } entrenamientos cambiaron desde la última importación y quedaron al día.
       *[other] ningún entrenamiento nuevo, { $updated } entrenamientos cambiaron desde la última importación y quedaron al día.
    }

journal.window.stored.body.summary.strava.added.count =

    { $quantity ->
        [one] 1 entrenamiento agregado
        [many] { $count } entrenamientos agregados
       *[other] { $count } entrenamientos agregados
    }

journal.window.stored.body.summary.strava.added.and.updated =

    { $quantity ->
        [one] { $added }, 1 entrenamiento cambió desde la última importación y quedó al día.
        [many] { $added }, { $updated } entrenamientos cambiaron desde la última importación y quedaron al día.
       *[other] { $added }, { $updated } entrenamientos cambiaron desde la última importación y quedaron al día.
    }

journal.window.stored.body.summary.strava.replaced =

    { $quantity ->
        [one] 1 entrenamiento se volvió a colocar en el momento correcto, porque una versión anterior de tu diario le había asignado una hora incorrecta.
        [many] { $count } entrenamientos se volvieron a colocar en el momento correcto, porque una versión anterior de tu diario les había asignado una hora incorrecta.
       *[other] { $count } entrenamientos se volvieron a colocar en el momento correcto, porque una versión anterior de tu diario les había asignado una hora incorrecta.
    }

journal.window.stored.body.summary.strava.section.facet = ## faceta

journal.window.stored.body.summary.strava.facet.chosen = elegiste la faceta { $facet } para esta importación.

journal.window.stored.body.summary.strava.listed.moved =

    { $quantity ->
        [one] 1 entrenamiento pasó a la faceta de esta importación, desde { $facets }.
        [many] { $count } entrenamientos pasaron a la faceta de esta importación, desde { $facets }.
       *[other] { $count } entrenamientos pasaron a la faceta de esta importación, desde { $facets }.
    }

journal.window.stored.body.summary.strava.listed.over.none.shown =

    { $quantity ->
        [one] nada de lo ya archivado se movió: se habría movido 1 entrenamiento, y no se te mostró ninguno.
        [many] nada de lo ya archivado se movió: se habrían movido { $count } entrenamientos, y no se te mostró ninguno.
       *[other] nada de lo ya archivado se movió: se habrían movido { $count } entrenamientos, y no se te mostró ninguno.
    }

journal.window.stored.body.summary.strava.listed.over.shown =

    { $quantity ->
        [one] nada de lo ya archivado se movió: se habría movido 1 entrenamiento, y se te dijo { $shown }.
        [many] nada de lo ya archivado se movió: se habrían movido { $count } entrenamientos, y se te dijo { $shown }.
       *[other] nada de lo ya archivado se movió: se habrían movido { $count } entrenamientos, y se te dijo { $shown }.
    }

journal.window.stored.body.summary.strava.facet.default = los entrenamientos nuevos se archivan bajo la faceta { $facet }, la que elegiste para las importaciones de Strava.

journal.window.stored.body.summary.strava.facet.chosen.none = no elegiste una faceta para esta importación: un entrenamiento sin faceta no aparece en la vista de actividades, no se extraen personas ni cosas de él y los agentes limitados a algunas facetas no lo verán. la búsqueda y la vista del cuerpo sí lo muestran.

journal.window.stored.body.summary.strava.facet.unset = los entrenamientos nuevos no tienen faceta, porque no se eligió ninguna para esta importación ni hay una configurada para importaciones de Strava, o la que está configurada está silenciada o ya no existe: un entrenamiento sin faceta no aparece en la vista de actividades, no se extraen personas ni cosas de él y los agentes limitados a algunas facetas no lo verán. la búsqueda y la vista del cuerpo sí lo muestran.

journal.window.stored.body.summary.strava.filed =

    { $quantity ->
        [one] 1 entrenamiento ahora está archivado bajo { $facet }.
        [many] { $count } entrenamientos ahora están archivados bajo { $facet }.
       *[other] { $count } entrenamientos ahora están archivados bajo { $facet }.
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 entrenamiento ahora está archivado bajo { $facet }. se movió desde otra faceta.

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
        [one] 1 entrenamiento ahora está archivado bajo { $facet }. { $moved } de ellos se movió desde otra faceta.
        [many] { $count } entrenamientos ahora están archivados bajo { $facet }. número de entrenamientos movidos desde otra faceta: { $moved }.
       *[other] { $count } entrenamientos ahora están archivados bajo { $facet }. número de entrenamientos movidos desde otra faceta: { $moved }.
    }

journal.window.stored.body.summary.strava.kept.filed =

    { $quantity ->
        [one] 1 entrenamiento se quedó bajo { $facet }, donde ya estaba archivado.
        [many] { $count } entrenamientos se quedaron bajo { $facet }, donde ya estaban archivados.
       *[other] { $count } entrenamientos se quedaron bajo { $facet }, donde ya estaban archivados.
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
    [one] 1 entrenamiento se dejó donde estaba, porque ya aparece en la vista de actividades.
    [many] { $count } de entrenamientos se dejaron donde estaban, porque ya aparecen en la vista de actividades.
   *[other] { $count } entrenamientos se dejaron donde estaban, porque ya aparecen en la vista de actividades.
}

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
    [one] 1 entrenamiento se dejó donde estaba, porque tu diario no pudo leer lo que aparece en la vista de actividades de su día. si importas de nuevo, se vuelve a intentar.
    [many] { $count } de entrenamientos se dejaron donde estaban, porque tu diario no pudo leer lo que aparece en la vista de actividades de sus días. si importas de nuevo, se vuelve a intentar.
   *[other] { $count } entrenamientos se dejaron donde estaban, porque tu diario no pudo leer lo que aparece en la vista de actividades de sus días. si importas de nuevo, se vuelve a intentar.
}

journal.window.stored.body.summary.strava.section.activities = ## actividades

journal.window.stored.body.summary.strava.records.written = { $quantity ->
    [one] 1 entrenamiento aparece recién listado en la vista de actividades de su día.
    [many] { $count } de entrenamientos aparecen recién listados en la vista de actividades de sus días.
   *[other] { $count } entrenamientos aparecen recién listados en la vista de actividades de sus días.
}

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
    [one] 1 entrenamiento no tiene faceta, así que no aparece en la vista de actividades.
    [many] { $count } de entrenamientos no tienen faceta, así que no aparecen en la vista de actividades.
   *[other] { $count } entrenamientos no tienen faceta, así que no aparecen en la vista de actividades.
}

journal.window.stored.body.summary.strava.records.refused = no todos los entrenamientos pudieron incluirse en la vista de actividades esta vez. si importas de nuevo, se vuelve a intentar.

journal.window.stored.body.summary.strava.conversion.waiting = algunos entrenamientos anteriores todavía no se pudieron actualizar. tu diario intenta otra vez la próxima vez que inicia.

journal.window.stored.body.summary.strava.conversion.no.workout =

    { $quantity ->
        [one] 1 registro anterior se dejó sin cambios porque tu diario no pudo confirmar a qué entrenamiento pertenecía.
        [many] { $count } registros anteriores se dejaron sin cambios porque tu diario no pudo confirmar a qué entrenamientos pertenecían.
       *[other] { $count } registros anteriores se dejaron sin cambios porque tu diario no pudo confirmar a qué entrenamientos pertenecían.
    }

journal.window.stored.body.summary.strava.conversion.moves.open =

    { $quantity ->
        [one] todavía no se pudo terminar de mover 1 registro. tu diario intenta otra vez la próxima vez que inicia, y puedes editarlo después.
        [many] todavía no se pudieron terminar de mover { $count } registros. tu diario intenta otra vez la próxima vez que inicia, y puedes editarlos después.
       *[other] todavía no se pudieron terminar de mover { $count } registros. tu diario intenta otra vez la próxima vez que inicia, y puedes editarlos después.
    }

journal.window.stored.body.summary.strava.section.people.and.gear = ## personas y equipo

journal.window.stored.body.summary.strava.names.store.unavailable = tu diario no pudo abrir o guardar lo que anotó de tus entrenamientos. por eso, esta vez quedaron personas o piezas de equipo sin leer o sin agregar. si vuelves a importar, el diario lo intenta de nuevo.

journal.window.stored.body.summary.strava.names.read =

    { $quantity ->
        [one] se leyó el texto de 1 entrenamiento para identificar las personas y el equipo que menciona.
        [many] se leyó el texto de { $count } entrenamientos para identificar las personas y el equipo que menciona.
       *[other] se leyó el texto de { $count } entrenamientos para identificar las personas y el equipo que menciona.
    }

journal.window.stored.body.summary.strava.names.cached =

    { $quantity ->
        [one] las palabras de 1 entrenamiento se leyeron en una importación anterior.
        [many] las palabras de { $count } entrenamientos se leyeron en una importación anterior.
       *[other] las palabras de { $count } entrenamientos se leyeron en una importación anterior.
    }

journal.window.stored.body.summary.strava.names.failed =

    { $quantity ->
        [one] no se pudo leer 1 entrenamiento, y el diario volverá a intentarlo si importas de nuevo.
        [many] no se pudieron leer { $count } entrenamientos, y el diario volverá a intentarlo si importas de nuevo.
       *[other] no se pudieron leer { $count } entrenamientos, y el diario volverá a intentarlo si importas de nuevo.
    }

journal.window.stored.body.summary.strava.names.waiting.window =

    { $quantity ->
        [one] esta vez no se leyeron las palabras de 1 entrenamiento: se leen cuando importas durante tu ventana de procesamiento.
        [many] esta vez no se leyeron las palabras de { $count } entrenamientos: se leen cuando importas durante tu ventana de procesamiento.
       *[other] esta vez no se leyeron las palabras de { $count } entrenamientos: se leen cuando importas durante tu ventana de procesamiento.
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition =

    { $quantity ->
        [one] esta vez no se leyeron las palabras de 1 entrenamiento: tu diario espera una ventana de procesamiento, y no hay ninguna configurada, así que se leen cuando haya una y vuelvas a importar.
        [many] esta vez no se leyeron las palabras de { $count } entrenamientos: tu diario espera una ventana de procesamiento, y no hay ninguna configurada, así que se leen cuando haya una y vuelvas a importar.
       *[other] esta vez no se leyeron las palabras de { $count } entrenamientos: tu diario espera una ventana de procesamiento, y no hay ninguna configurada, así que se leen cuando haya una y vuelvas a importar.
    }

journal.window.stored.body.summary.strava.names.waiting.lane =

    { $quantity ->
        [one] esta vez no se leyeron las palabras de 1 entrenamiento: no hay un razonamiento configurado que tenga permiso para leerlas. se leerán cuando lo configures y vuelvas a importar.
        [many] esta vez no se leyeron las palabras de { $count } entrenamientos: no hay un razonamiento configurado que tenga permiso para leerlas. se leerán cuando lo configures y vuelvas a importar.
       *[other] esta vez no se leyeron las palabras de { $count } entrenamientos: no hay un razonamiento configurado que tenga permiso para leerlas. se leerán cuando lo configures y vuelvas a importar.
    }

journal.window.stored.body.summary.strava.names.waiting.settings =

    { $quantity ->
        [one] esta vez no se leyeron las palabras de 1 entrenamiento: no se pudo leer la configuración de tu diario, así que se leen cuando vuelves a importar.
        [many] esta vez no se leyeron las palabras de { $count } entrenamientos: no se pudo leer la configuración de tu diario, así que se leen cuando vuelves a importar.
       *[other] esta vez no se leyeron las palabras de { $count } entrenamientos: no se pudo leer la configuración de tu diario, así que se leen cuando vuelves a importar.
    }

journal.window.stored.body.summary.strava.names.waiting.stopped =

    { $quantity ->
        [one] esta vez no se leyeron las palabras de 1 entrenamiento: se leen cuando vuelves a importar.
        [many] esta vez no se leyeron las palabras de { $count } entrenamientos: se leen cuando vuelves a importar.
       *[other] esta vez no se leyeron las palabras de { $count } entrenamientos: se leen cuando vuelves a importar.
    }

journal.window.stored.body.summary.strava.names.elsewhere =

    { $quantity ->
        [one] no se leyeron las palabras de 1 entrenamiento, porque otra importación está leyendo las palabras de los entrenamientos ahora mismo. se leen cuando vuelves a importar.
        [many] no se leyeron las palabras de { $count } entrenamientos, porque otra importación está leyendo las palabras de los entrenamientos ahora mismo. se leen cuando vuelves a importar.
       *[other] no se leyeron las palabras de { $count } entrenamientos, porque otra importación está leyendo las palabras de los entrenamientos ahora mismo. se leen cuando vuelves a importar.
    }

journal.window.stored.body.summary.strava.names.set.aside =

    { $quantity ->
        [one] no se leyeron las palabras de 1 entrenamiento, porque está archivado bajo una faceta silenciada o que ya no está. se leen cuando esa faceta vuelve a estar activada, o una importación las archiva bajo otra.
        [many] no se leyeron las palabras de { $count } entrenamientos, porque están archivados bajo una faceta silenciada o que ya no está. se leen cuando esa faceta vuelve a estar activada, o una importación las archiva bajo otra.
       *[other] no se leyeron las palabras de { $count } entrenamientos, porque están archivados bajo una faceta silenciada o que ya no está. se leen cuando esa faceta vuelve a estar activada, o una importación las archiva bajo otra.
    }

journal.window.stored.body.summary.strava.names.promotion.unavailable = esta vez no se pudieron agregar personas ni cosas, porque tu diario no pudo leer tus facetas. el diario volverá a intentarlo si importas de nuevo.

journal.window.stored.body.summary.strava.names.created =

    { $quantity ->
        [one] se agregó 1 persona o cosa a partir de tus entrenamientos.
        [many] se agregaron { $count } personas y cosas a partir de tus entrenamientos.
       *[other] se agregaron { $count } personas y cosas a partir de tus entrenamientos.
    }

journal.window.stored.body.summary.strava.names.none.created = esta vez no se agregaron personas ni cosas.

journal.window.import.switcher.lede = archivos y exportaciones que elegiste agregar.

journal.window.import.switcher.review.sr = ({ $count } por revisar)

journal.window.backup.link.label.backup.details.in.status = detalles de la copia de seguridad en la página de estado →

journal.window.import.progress.thinking.held.status = { $quantity ->
    [one] { $count } retenido · { $health_link_start }revisar en la página de estado{ $health_link_end }
    [many] { $count } retenidos · { $health_link_start }revisar en la página de estado{ $health_link_end }
   *[other] { $count } retenidos · { $health_link_start }revisar en la página de estado{ $health_link_end }
}

journal.window.import.transfer.receiving.device = recibiendo desde tu { $device }

journal.window.import.transfer.receiving.generic = recibiendo desde un dispositivo vinculado

journal.window.import.transfer.sending.this.browser = enviando desde este navegador

journal.window.import.transfer.receiving.browser = recibiendo desde un navegador

journal.window.import.transfer.detail.progress = { $filename } · { $sent } de { $total } ({ $percent } %)

journal.window.import.transfer.browser.note = mantén abierta esta página hasta que termine. si se detiene, vuelve a elegir el mismo archivo en este navegador para continuar desde donde quedó.

journal.window.import.transfer.checking = { $filename } · revisando el archivo completo

journal.window.import.transfer.paused.device.heading = en pausa · desde tu { $device }

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } de { $total } · continuará desde aquí cuando se reanude el envío desde tu { $device }

journal.window.import.transfer.paused.generic.heading = en pausa · desde un dispositivo vinculado

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } de { $total } · continuará desde aquí cuando se reanude el envío

journal.window.import.transfer.paused.this.browser.heading = en pausa · desde este navegador

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } de { $total } · vuelve a elegir el mismo archivo en este navegador para continuar desde aquí

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } de { $total } · seguirá intentando mientras esta página esté abierta

journal.window.import.transfer.paused.other.browser.heading = en pausa · desde un navegador

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } de { $total } · vuelve a elegir el mismo archivo en ese navegador para continuar desde aquí

journal.window.import.transfer.action.cancel = cancelar

journal.window.import.transfer.error.no.space = ahora no hay espacio suficiente para este archivo de { $total }. libera espacio donde está tu diario o cancela las importaciones sin terminar y vuelve a intentarlo.

journal.window.import.transfer.error.integrity = el archivo no llegó intacto. intenta enviarlo de nuevo.

journal.window.import.transfer.error.expired = esta importación sin terminar ya no está abierta. vuelve a intentarlo para empezar de nuevo.

journal.window.backup.status.attempt.earlier.setup = el intento más reciente registrado usó otro destino u otras credenciales para guardar copias de seguridad.

journal.window.backup.status.copy.setup = { $state ->
    [current] esta copia usó tu destino y tus credenciales actuales para guardar copias de seguridad.
    [earlier] esta copia usó otro destino u otras credenciales para guardar copias de seguridad.
   *[unknown] tu diario no puede determinar si esta copia usó tu destino y tus credenciales actuales.
}

journal.window.backup.status.schedule.configuration = { $state ->
    [scheduled] hay copias de seguridad automáticas programadas.
    [off] no hay copias de seguridad automáticas programadas.
   *[unknown] no se conoce el horario de las copias de seguridad automáticas.
}

journal.window.backup.visible.text.need.a.one.time.portable.zip = ¿necesitas un ZIP portátil por única vez en lugar de copias de seguridad periódicas?

journal.window.backup.link.label.open.export = abrir exportación

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = para sacar una copia de este diario, prepárala en la página de exportación.

journal.window.import.link.label.open.export = abrir exportación

journal.window.export.title = exportar

journal.window.export.subtitle = prepara un ZIP portátil de tu diario para conservarlo o moverlo a otra computadora.

journal.window.export.disambig.summary = ¿exportar, hacer una copia de seguridad o fusionar?

journal.window.export.disambig.export = exportación: un ZIP portátil de este diario que se crea una vez e incluye tu configuración y tus credenciales.

journal.window.export.disambig.backup = copia de seguridad: copias cifradas programadas de forma periódica. configúralas o restáuralas en la página de copia de seguridad.

journal.window.export.disambig.merge = fusión: combina los días, entidades, facetas e importaciones de otro diario en este sin cambiar la configuración ni las conexiones de este. empieza en la vista de importaciones.

journal.window.export.measuring.initial = contando tu diario. si es grande, puede tardar un rato.

journal.window.export.check.again = revisar de nuevo

journal.window.export.days.count = { $count ->
    [one] { $count } día
    [many] { $count } días
   *[other] { $count } días
}

journal.window.export.files.count = { $count ->
    [one] { $count } archivo
    [many] { $count } archivos
   *[other] { $count } archivos
}

journal.window.export.mode.group.label = modo de copia

journal.window.export.mode.full.label = copia completa

journal.window.export.mode.full.summary = todo lo que está en este diario: días, resúmenes, entidades, facetas, transcripciones, audio y video originales, fotos, importaciones, configuración y credenciales.

journal.window.export.mode.full.restore = restaurar esta copia recupera tu diario tal como está ahora, incluida la posibilidad de reproducir y volver a procesar sus grabaciones.

journal.window.export.mode.light.label = sin contenido multimedia procesado

journal.window.export.mode.light.summary = deja fuera el audio y el video que tu diario ya procesó. todo lo demás se conserva, incluidas tu configuración y tus credenciales.

journal.window.export.mode.light.restore = no podrás reproducir ni volver a procesar lo que queda fuera, a menos que también esté en tu copia de seguridad.

journal.window.export.mode.savings = deja fuera { $size } de audio y video procesados

journal.window.export.mode.needs.space = requiere más espacio

journal.window.export.breakdown.summary = qué se incluye y qué queda fuera

journal.window.export.breakdown.intro = una grabación puede quedar fuera solo cuando tu diario tiene una transcripción o descripción de ella, o confirmó que está vacía.

journal.window.export.breakdown.col.category = categoría

journal.window.export.breakdown.col.size = tamaño

journal.window.export.breakdown.col.status = en esta copia

journal.window.export.breakdown.counting = contando…

journal.window.export.breakdown.processed.title = audio y video procesados

journal.window.export.breakdown.processed.note = { $files }, incluido el audio importado · las transcripciones y descripciones se conservan

journal.window.export.breakdown.offloaded.title = ya está solo en la copia de seguridad

journal.window.export.breakdown.offloaded.note = no se guarda en este diario. el registro de traslado y la configuración de la copia de seguridad quedan en el ZIP

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.unprocessed.title = otro audio y video

journal.window.export.breakdown.unprocessed.note = { $files } · todavía sin procesar, con fallas o que tu diario conservó tras sus verificaciones

journal.window.export.breakdown.rest.title = todo lo demás

journal.window.export.breakdown.rest.note = { $files } · transcripciones, resúmenes, fotos, originales de importaciones que conservaste, configuración y credenciales

journal.window.export.breakdown.status.included = incluido

journal.window.export.breakdown.status.omitted = fuera de la copia

journal.window.export.breakdown.status.backup = solo en la copia de seguridad

journal.window.export.breakdown.status.unreadable = no se pudo leer el registro

journal.window.export.breakdown.status.none = ninguno

journal.window.export.breakdown.unknown = desconocido

journal.window.export.breakdown.always.excluded = quedan fuera los registros de procesamiento, los índices de búsqueda que se pueden reconstruir, las cachés, los archivos de bloqueo y los archivos temporales.

journal.window.export.breakdown.external.note = en las fuentes donde elegiste no conservar los originales, queda lo que extrajo tu diario junto con las referencias.

journal.window.export.offload.healthy.title = tu copia de seguridad guarda la única copia de { $days } de grabaciones anteriores

journal.window.export.offload.healthy.body = { $size } de grabaciones trasladadas no están en este diario ni estarán en este ZIP. se incluyen la configuración de la copia de seguridad y el registro de traslado, así que un diario restaurado podrá recuperar esos días si tienes tu copia de seguridad y tu clave de recuperación.

journal.window.export.offload.healthy.link = restaurar días de la copia de seguridad primero

journal.window.export.offload.paused.title = tu copia de seguridad en pausa guarda la única copia de { $days } de grabaciones anteriores

journal.window.export.offload.paused.body = { $size } de grabaciones trasladadas no están en este diario ni estarán en este ZIP. tu copia de seguridad está en pausa. reanúdala o revísala antes de dejar de usar este diario.

journal.window.export.offload.unreachable.title = tu copia de seguridad inaccesible guarda la única copia de { $days } de grabaciones anteriores

journal.window.export.offload.unreachable.body = { $size } de grabaciones trasladadas no están en este diario ni estarán en este ZIP. no se puede acceder a tu copia de seguridad en este momento. revísala antes de dejar de usar este diario.

journal.window.export.offload.degraded.title = no se pudo leer el registro completo de lo que movió el traslado de contenido multimedia

journal.window.export.offload.degraded.body = es posible que algunas grabaciones anteriores estén solo en tu copia de seguridad y no en este ZIP. conserva tu copia de seguridad y pide ayuda antes de dejar de usar este diario.

journal.window.export.open.backup = abrir copia de seguridad

journal.window.export.space.ok = { $drive }: { $free } libres · se necesitan aprox. { $needed } para preparar esta copia

journal.window.export.space.tight.title = no hay espacio libre suficiente en { $drive } para una copia completa

journal.window.export.space.tight.macos = para preparar una copia completa se necesitan aprox. { $needed } en { $drive }, y hay { $free } libres. puedes preparar aquí una copia sin contenido multimedia procesado ({ $light }) o guardar una copia completa directamente en una unidad externa desde la terminal de administración de la app del diario en tu mac.

journal.window.export.space.tight.other = para preparar una copia completa se necesitan aprox. { $needed } en { $drive }, y hay { $free } libres. puedes preparar aquí una copia sin contenido multimedia procesado ({ $light }) o guardar una copia completa directamente en una unidad externa desde una terminal en la computadora de tu diario.

journal.window.export.space.switch.light = cambiar a sin contenido multimedia procesado

journal.window.export.space.cli.summary = exportar directamente a una unidad externa

journal.window.export.space.cli.macos = en el menú journal de la app del diario en la mac donde funciona tu diario, elige abrir la terminal de administración y ejecuta lo siguiente (se escribe directamente en la unidad externa sin preparar una segunda copia en la computadora de tu diario):

journal.window.export.space.cli.other = en una terminal de la computadora donde funciona tu diario, ejecuta lo siguiente (se escribe directamente en la unidad externa sin preparar una segunda copia en la computadora de tu diario):

journal.window.export.space.both.title = no hay espacio libre suficiente en { $drive }

journal.window.export.space.both.macos = { $drive } tiene { $free } libres. incluso para preparar la copia más pequeña se necesitan aprox. { $light }. libera espacio en { $drive } o exporta directamente a una unidad externa desde la terminal de administración de la app del diario en tu mac.

journal.window.export.space.both.other = { $drive } tiene { $free } libres. incluso para preparar la copia más pequeña se necesitan aprox. { $light }. libera espacio en { $drive } o exporta directamente a una unidad externa desde una terminal en la computadora de tu diario.

journal.window.export.space.device.mobile.title = no hay espacio libre suficiente en este dispositivo

journal.window.export.space.device.mobile.body = esta copia ocupa { $needed } y el dispositivo tiene { $free } libres. elige una copia sin contenido multimedia procesado ({ $light }), guarda en una unidad externa o descarga desde una computadora.

journal.window.export.space.device.desktop.title = no hay espacio libre suficiente en la unidad elegida

journal.window.export.space.device.desktop.body = esta copia ocupa { $needed } y esa unidad tiene { $free } libres. elige otra unidad o prepara una copia sin contenido multimedia procesado ({ $light }).

journal.window.export.space.choose.another = elegir otra ubicación

journal.window.export.browser.hint = necesitas aprox. { $size } libres donde guardes esta copia.

journal.window.export.action.prepare.full = preparar copia completa

journal.window.export.action.prepare.light = preparar copia sin contenido multimedia procesado

journal.window.export.preparing.full = preparando tu copia completa

journal.window.export.preparing.light = preparando tu copia sin contenido multimedia procesado

journal.window.export.preparing.scanning = revisando tu diario antes de comprimirlo…

journal.window.export.preparing.verifying = revisando la copia preparada…

journal.window.export.preparing.progress = { $done } de { $total } en el archivo · { $files_done } de { $files_total }

journal.window.export.preparing.background = tu diario prepara esto en segundo plano. puedes cerrar esta ventana o salir de esta página y volver cuando esté listo.

journal.window.export.preparing.cancel = cancelar preparación

journal.window.export.preparing.cancelling = cancelando y liberando espacio…

journal.window.export.cancelled.title = se canceló la preparación

journal.window.export.cancelled.body = se quitó la copia parcial y se liberó espacio en { $drive }.

journal.window.export.busy.other = otro dispositivo está preparando o descargando una copia de tu diario. vuelve a intentarlo cuando termine.

journal.window.export.ready.title = copia lista

journal.window.export.ready.meta = { $mode } · { $size } · preparada { $when }

journal.window.export.ready.credentials = esta copia incluye tu configuración y tus credenciales. trata el archivo guardado como una clave privada y descarta la copia preparada cuando lo hayas guardado. una copia sin usar se quita automáticamente después de 24 horas de inactividad.

journal.window.export.ready.changed.title = tu diario cambió desde que se preparó esta copia

journal.window.export.ready.changed.body = todavía puedes descargar esta copia o descartarla y preparar una nueva.

journal.window.export.ready.contents.summary = revisar qué contiene esta copia

journal.window.export.ready.contents.full = incluye { $days }, { $files }, el audio y video originales de este diario, fotos, importaciones conservadas, configuración y credenciales.

journal.window.export.ready.contents.light = incluye { $days }, { $files }, transcripciones, resúmenes, fotos, importaciones conservadas, contenido multimedia sin procesar, configuración y credenciales. quedan fuera { $omitted_size } de audio y video procesados ({ $omitted_files }).

journal.window.export.ready.checksum.copy = copiar suma de verificación

journal.window.export.ready.checksum.copied = copiado

journal.window.export.ready.download = descargar copia

journal.window.export.ready.save = guardar copia…

journal.window.export.ready.discard = descartar copia

journal.window.export.ready.discard.prompt = ¿descartar esta copia preparada y liberar { $size } en { $drive }?

journal.window.export.ready.discard.keep = conservar

journal.window.export.ready.discarded.title = se descartó la copia preparada

journal.window.export.ready.discarded.body = se liberaron { $size } en { $drive }.

journal.window.export.ready.discard.active = hay una descarga en curso. detén la transferencia primero o espera a que termine antes de descartar la copia.

journal.window.export.browser.started.title = se inició la descarga

journal.window.export.browser.started.body = tu navegador o app se encarga de dónde se guarda el archivo y de cuándo termina. si la descarga se detiene, reanúdala ahí o vuelve a seleccionar descargar copia mientras esta copia siga lista.

journal.window.export.transfer.saving.mac = guardando en esta mac

journal.window.export.transfer.saving.computer = guardando en esta computadora

journal.window.export.transfer.saving.device = guardando en este dispositivo

journal.window.export.transfer.destination = destino: { $dest }

journal.window.export.transfer.progress.lan = { $done } de { $total } · { $rate } · por la red local

journal.window.export.transfer.progress.relay = { $done } de { $total } · { $rate } · por el servidor de retransmisión

journal.window.export.transfer.progress.plain = { $done } de { $total }

journal.window.export.transfer.rolling = esta copia sigue lista mientras tu transferencia esté activa.

journal.window.export.transfer.awake = esta computadora se mantiene activa mientras se guarda la copia.

journal.window.export.transfer.mobile.keep.open = mantén abierta la app de solstone durante las transferencias grandes o pausa y reanuda más tarde.

journal.window.export.transfer.pause = pausar

journal.window.export.transfer.resume = reanudar transferencia

journal.window.export.transfer.cancel = cancelar guardado

journal.window.export.transfer.paused.title = transferencia en pausa

journal.window.export.transfer.paused.body = se guardaron { $done } de { $total }. el avance se conserva en este dispositivo y la transferencia se reanudará desde donde quedó.

journal.window.export.transfer.paused.disconnected = se perdió la conexión con tu diario. cuando vuelva, elige "reanudar transferencia".

journal.window.export.transfer.paused.relay = la transferencia pasó al servidor de retransmisión. las transferencias grandes tardan más fuera de tu red local.

journal.window.export.transfer.verifying = revisando el archivo guardado…

journal.window.export.transfer.saved.title = copia guardada y verificada

journal.window.export.transfer.saved.body = se guardaron { $size } y se verificaron con la suma de verificación de tu diario.

journal.window.export.transfer.handed.title = copia entregada a Archivos

journal.window.export.transfer.handed.body = revisa en la app Archivos que haya terminado de guardarse. luego descarta aquí la copia preparada para liberar espacio.

journal.window.export.transfer.handed.provider.title = copia entregada a la ubicación que elegiste

journal.window.export.transfer.handed.provider.body = revisa en esa ubicación que haya terminado de guardarse. luego descarta aquí la copia preparada para liberar espacio.

journal.window.export.transfer.reveal.finder = mostrar en Finder

journal.window.export.transfer.reveal.explorer = mostrar en el Explorador de archivos

journal.window.export.transfer.reveal.files = mostrar en Archivos

journal.window.export.transfer.cleanup.title = ¿liberar ahora { $size } en { $drive }?

journal.window.export.transfer.cleanup.body = tu copia guardada está verificada. quitar la copia preparada libera espacio en el disco y quita la copia adicional de tus credenciales.

journal.window.export.transfer.cleanup.discard = descartar copia preparada

journal.window.export.transfer.cleanup.keep = conservar durante 24 horas

journal.window.export.move.summary = ¿vas a mover tu diario a otra computadora?

journal.window.export.move.step1 = guarda o descarga esta copia y confirma que terminó (las apps de solstone actualizadas la verifican cuando usas guardar copia. si no, revisa la suma de verificación SHA-256).

journal.window.export.move.step2 = detén tu diario anterior antes de iniciar el nuevo. evita que funcionen los dos al mismo tiempo.

journal.window.export.move.step3 = extrae el ZIP en tu computadora nueva, elige esa carpeta al configurar tu diario y revisa algunos días recientes, junto con el estado de la red y de la copia de seguridad.

journal.window.export.move.step4 = cuando el diario nuevo funcione correctamente, elimina el ZIP temporal y deja de usar la copia anterior.

journal.window.export.err.source.changed.title = tu diario cambió mientras se comprimía

journal.window.export.err.source.changed.body = algo cambió en tu diario antes de que terminara la compresión, así que no se conservó un ZIP parcial. vuelve a intentar preparar la copia.

journal.window.export.err.source.changed.action = preparar de nuevo

journal.window.export.err.no.space.title = { $drive } se quedó sin espacio

journal.window.export.err.no.space.macos = se quitó la copia incompleta y se liberó espacio. prueba una copia sin contenido multimedia procesado o exporta directamente a una unidad externa desde la terminal de administración de la app del diario en tu mac.

journal.window.export.err.no.space.other = se quitó la copia incompleta y se liberó espacio. prueba una copia sin contenido multimedia procesado o exporta directamente a una unidad externa desde una terminal en la computadora de tu diario.

journal.window.export.err.no.space.action = elegir sin contenido multimedia procesado

journal.window.export.err.expired.title = venció la copia preparada

journal.window.export.err.expired.body = esta copia estuvo 24 horas sin usarse y se quitó para liberar espacio. prepara una copia nueva cuando quieras.

journal.window.export.err.expired.action = preparar una copia nueva

journal.window.export.err.erased.title = se quitó la copia preparada después de borrar elementos de la papelera

journal.window.export.err.erased.body = se borraron elementos de la papelera de forma definitiva, así que se quitó la copia preparada anterior. prepara una copia nueva cuando quieras.

journal.window.export.err.checksum.title = el archivo guardado no coincidió con tu diario

journal.window.export.err.checksum.body = el archivo descargado no pasó la verificación. los archivos que ya estaban en esa ubicación quedaron intactos. vuelve a intentar guardarlo.

journal.window.export.err.checksum.action = volver a intentar guardar

journal.window.export.err.revoked.title = este dispositivo no se puede conectar con tu diario

journal.window.export.err.revoked.body = tu diario dejó de aceptar este dispositivo, así que se detuvo la transferencia y se quitó la copia preparada. vuelve a vincular este dispositivo y prepara una copia nueva.

journal.window.export.err.dest.write.title = no se pudo terminar de escribir en la unidad elegida

journal.window.export.err.dest.write.body = la unidad se desconectó o rechazó la escritura. vuelve a conectarla y guarda ahí de nuevo, o elige otra ubicación.

journal.window.export.err.generic.title = no se pudo preparar esta copia

journal.window.export.err.generic.body = algo interrumpió la preparación, así que no se conservó ningún ZIP parcial. vuelve a intentarlo y, si vuelve a detenerse, pide ayuda.

journal.window.export.space.device.mobile.body.light = esta copia ocupa { $needed } y este dispositivo tiene { $free } libres. libera espacio, guarda en una unidad externa o descarga desde una computadora.

journal.window.export.space.device.desktop.body.light = esta copia ocupa { $needed } y esa unidad tiene { $free } libres. elige otra unidad con más espacio libre.

journal.window.export.err.no.space.macos.light = se quitó la copia incompleta y se liberó espacio. libera espacio en { $drive } o exporta directamente a una unidad externa desde la terminal de administración de la app del diario en tu mac.

journal.window.export.err.no.space.other.light = se quitó la copia incompleta y se liberó espacio. libera espacio en { $drive } o exporta directamente a una unidad externa desde una terminal en la computadora de tu diario.

journal.window.export.drive.journal = la unidad de tu diario

journal.window.export.drive.temp = la unidad temporal de tu diario

journal.window.export.drive.label.journal = unidad del diario

journal.window.export.drive.label.temp = unidad temporal del diario

journal.window.export.err.copy.unconfirmed.title = no se pudo confirmar esta copia preparada

journal.window.export.err.copy.unconfirmed.body = no se pudo confirmar que esta siga siendo la misma copia preparada. se quitó lo que todavía no se terminaba de guardar y los archivos que ya estaban en esa ubicación quedaron intactos. revisa la copia actual antes de volver a guardarla.

journal.window.export.err.copy.unconfirmed.action = revisar la copia actual

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = no se pudo leer la lista de copias de seguridad, o esa copia ya no está ahí. vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = coincidió más de una copia de seguridad, así que no se restauró ninguna. vuelve a intentarlo.

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.entry.numbered = { $title } (foto { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.audio = { $title } (grabación { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (video { $index })

journal.window.stored.daylio.mood.line = estado de ánimo en { $daylio } · { $mood }

journal.window.stored.daylio.activities.line = actividades en { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.description = trae entradas, fotos y grabaciones de voz de una exportación de { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = sube { $slot1 } desde tu iphone, ipad o mac

journal.window.import.guide.apple.journal.line1 = obtén tu exportación de { $slot1 }

journal.window.import.guide.apple.journal.line3.v2 = en tu iphone o ipad, abre **Configuración**, toca **Apps**, toca **Diario**, luego toca **Exportar todas las entradas de Diario** y guarda la carpeta { $slot1 } en **Archivos**.

journal.window.import.guide.apple.journal.line4.v2 = en tu mac, abre **Diario**, elige **Archivo > Exportar** y guarda la carpeta { $slot1 }.

journal.window.import.guide.apple.journal.line5 = comprime la carpeta { $slot1 } en un .zip para subirla aquí, o importa la carpeta a través de la app de solstone en tu iphone, ipad o mac.

journal.window.import.guide.apple.journal.line7 = antes de importar

journal.window.import.guide.apple.journal.line9 = esta importación lee tus entradas, ideas para escribir, estados de ánimo, lugares, tarjetas de entrenamiento, fotos y grabaciones de voz. las grabaciones de voz se transcriben en segundo plano. para incluir fotos HEIC, importa la carpeta a través de la app de solstone en tu iphone, ipad o mac, que las convierte a JPEG antes de que entren en tu diario. subir un .zip directamente omite las fotos HEIC y te indica cuántas quedaron fuera.

journal.window.import.guide.apple.journal.line11 = volver a importar la misma exportación omite entradas, fotos y grabaciones que ya están aquí, y una exportación más reciente agrega lo nuevo o modificado. la exportación no se conserva después de importar.

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
    [one] se dejó fuera 1 foto HEIC. importa la carpeta a través de la app de solstone en tu iphone, ipad o mac para incluir fotos HEIC.
    [many] se dejaron fuera { $count } de fotos HEIC. importa la carpeta a través de la app de solstone en tu iphone, ipad o mac para incluir fotos HEIC.
   *[other] se dejaron fuera { $count } fotos HEIC. importa la carpeta a través de la app de solstone en tu iphone, ipad o mac para incluir fotos HEIC.
}

journal.window.import.link.label.browse.by.kind = explorar por tipo

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.description = entradas y archivos adjuntos de un diario de { $slot1 }

journal.window.import.source.day.one.upload.prompt = elige el { $slot3 } de una exportación { $slot2 } de { $slot1 }

journal.window.import.guide.day.one.export = en { $slot1 }, exporta tu diario como { $slot2 } e incluye los archivos multimedia que quieras traer. mantén la exportación en ZIP.

journal.window.import.guide.day.one.review = cuando tu diario haya revisado el { $slot1 }, elige un rango de fechas para ver cuántos días cambiará la importación.

journal.window.import.guide.day.one.copy = conservar el original guarda todo el { $slot1 }, incluidas las entradas fuera de las fechas que elijas.

journal.window.import.bulk.keep.zip = conservar una copia de todo el { $slot1 }

journal.window.import.bulk.keep.file = conservar una copia de este archivo

journal.window.import.bulk.thoughts.zero = 0 pensamientos

journal.window.import.day.one.missing = archivos adjuntos que faltan en la exportación

journal.window.import.day.one.damaged = archivos adjuntos que no se pudieron leer

journal.window.import.day.one.unsupported = archivos adjuntos en un formato que tu diario no puede leer

journal.window.import.day.one.conflicts = entradas con versiones en conflicto

journal.window.import.day.one.identity = entradas sin un ID de { $slot1 }

journal.window.import.day.one.removed = entradas que quitaste antes

journal.window.import.day.one.unplaced = entradas sin una fecha utilizable

journal.window.import.day.one.future = entradas con fecha posterior a hoy

journal.window.import.day.one.matched = entradas que ya están en tu diario

journal.window.import.day.one.unlinked = archivos sin una entrada coincidente

journal.window.import.bulk.paused = el procesamiento de los días anteriores está en pausa. esos días esperarán hasta que lo reanudes.

journal.window.import.day.one.size = esta exportación es demasiado grande para leerla. prueba con una exportación más pequeña de { $slot1 }.

journal.window.import.day.one.files = tu diario no pudo leer los archivos de este { $slot2 }. prueba con una nueva exportación de { $slot1 }.

journal.window.import.day.one.invalid = tu diario no pudo leer las entradas de esta exportación. prueba con una nueva exportación de { $slot1 }.

journal.window.import.day.one.verify = tu diario no pudo verificar un archivo adjunto en esta exportación.

journal.window.import.day.one.saved = tu diario no pudo saber dónde había guardado una entrada de { $slot1 }.

journal.window.import.day.one.version = tu diario puede leer exportaciones de { $slot1 } ({ $slot2 }) en la versión 1.0 del formato.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.description = trae tus notas, listas y archivos adjuntos de Google Keep y tus blogs de Blogger desde una exportación de Google Takeout

journal.window.import.keep.pick = elige tu archivo ZIP de Google Takeout

journal.window.import.keep.guide = en Google Takeout, selecciona Keep, Blogger o ambos y exporta la selección como un ZIP. elige ese ZIP aquí para revisar qué entra. en las notas de Keep, también puedes elegir si conservas copias de los archivos adjuntos.

journal.window.import.source.blog.name = blogs antiguos

journal.window.import.source.blog.description = trae publicaciones y comentarios de un blog antiguo a tu diario

journal.window.import.source.blog.upload.prompt = elige tu exportación del blog

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.daylio.description = trae los estados de ánimo, actividades y notas que guardaste en { $slot1 }

journal.window.import.source.daylio.choose = elige tu archivo { $slot2 } de { $slot1 }

journal.window.import.source.linkedin.description = publicaciones, comentarios, contactos, eventos y mensajes de una exportación de { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = elige el { $slot1 } de tu exportación de { $slot2 }

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.description = notas e imágenes de una exportación de { $slot1 }

journal.window.import.source.mem.upload.prompt = elige el { $slot1 } de tu exportación de { $slot2 }

journal.window.import.guide.daylio.title = obtén tu exportación de { $slot1 }

journal.window.import.guide.daylio.export = en { $slot1 }, abre { $slot2 }, luego { $slot3 }, y elige { $slot4 }.

journal.window.import.guide.daylio.share = comparte el archivo con la app de solstone o elígelo aquí.

journal.window.import.guide.daylio.media = las fotos y notas de voz se quedan en { $slot1 }. el { $slot2 } incluye tus entradas como texto.

journal.window.import.guide.linkedin.also = esta importación también trae tus artículos, recomendaciones y perfil, y los chats en los que escribiste.

journal.window.import.guide.linkedin.choose = elige el archivo de datos más grande y luego solicítalo. las opciones más pequeñas dejan fuera tus publicaciones, comentarios y reacciones.

journal.window.import.guide.linkedin.discard = tu diario no conserva el { $slot1 } después de importar. el que descargaste todavía puede contener tus mensajes y los datos de tu cuenta, así que elimínalo cuando termines.

journal.window.import.guide.linkedin.download = descarga el { $slot1 } poco después de ese correo. el enlace deja de funcionar a las 72 horas.

journal.window.import.guide.linkedin.left = no trae fotos ni videos, ni archivos enviados en mensajes.

journal.window.import.guide.linkedin.open = en una computadora, abre la configuración de privacidad de datos en { $slot1 } y busca la opción para obtener una copia de tus datos.

journal.window.import.guide.linkedin.wait = es posible que { $slot1 } envíe un correo en cuestión de minutos y otro hasta dos días después. espera el segundo, que incluye todo.

journal.window.import.guide.mem.open = en { $slot1 }, en una computadora, abre la configuración, elige "{ $slot2 }" y luego "{ $slot3 }".

journal.window.import.guide.mem.choose = elige "{ $slot1 }" e inicia la exportación.

journal.window.import.guide.mem.download = cuando esté lista, descarga el { $slot1 } y tráelo tal como está. no lo descomprimas.

journal.window.import.guide.mem.also = cada nota va en el día en que la creaste en { $slot1 }, con los nombres de sus colecciones. sus fotos van en el mismo día. la transcripción de una reunión se trae cuando está en la nota o en un archivo de texto que la nota enlaza.

journal.window.import.guide.mem.left = las grabaciones, los PDF y otros archivos todavía no se traen. para conservar tus grabaciones, haz una segunda exportación con las grabaciones de audio seleccionadas y guarda ese { $slot1 }.

journal.window.import.guide.mem.discard = tu diario elimina su copia del { $slot1 } después de importar. conserva el que descargaste. { $slot2 } cierra el 15 de enero de 2027 y después ya no podrás exportar.

journal.window.import.daylio.stale = esta vista previa ya no coincide con tu diario. revisa la importación de nuevo.

journal.window.import.daylio.selection = una de tus opciones de importación ya no está disponible. revisa tus selecciones y vuelve a intentarlo.

journal.window.import.daylio.added = { $count ->
    [one] se agregó { $count } entrada.
    [many] se agregaron { $count } de entradas.
   *[other] se agregaron { $count } entradas.
    }

journal.window.import.daylio.edited = { $count ->
    [one] se actualizó { $count } entrada.
    [many] se actualizaron { $count } de entradas.
   *[other] se actualizaron { $count } entradas.
    }

journal.window.import.daylio.skipped = { $count ->
    [one] quedó fuera { $count } entrada.
    [many] quedaron fuera { $count } de entradas.
   *[other] quedaron fuera { $count } entradas.
    }

journal.window.import.daylio.days = { $count ->
    [one] { $count } día.
    [many] { $count } de días.
   *[other] { $count } días.
    }

journal.window.import.daylio.kept = el archivo original se queda en tu diario.

journal.window.import.daylio.unchanged = no se agregaron entradas nuevas.

journal.window.import.daylio.conflict = esos días cambiaron. no se guardó nada.

journal.window.import.daylio.interrupted = la importación se detuvo antes de terminar. el archivo sigue aquí para volver a intentarlo.

journal.window.import.daylio.row.fields = la entrada { $record } tiene una cantidad de columnas distinta a la del encabezado del CSV.

journal.window.import.daylio.row.date = no se pudo leer la fecha en la entrada { $record }.

journal.window.import.daylio.row.time = no se pudo leer la hora en la entrada { $record }.

journal.window.import.daylio.row.gap = el cambio de horario saltó la hora de la entrada { $record } en la zona horaria seleccionada.

journal.window.import.daylio.fold.ask = { $when } pasó dos veces. ¿cuál de las dos?

journal.window.import.daylio.page = página

journal.window.import.daylio.zone = zona horaria

journal.window.import.daylio.choice.include = traer { $sample }

journal.window.import.daylio.choice.omit = dejar fuera { $sample }

journal.window.import.daylio.choice.add = agregar { $sample } como entrada independiente

journal.window.import.daylio.choice.keep = conservar la entrada que ya está en tu diario para { $sample }

journal.window.import.daylio.choice.keep.on = conservar esta entrada el { $when }

journal.window.import.daylio.choice.edit = actualizar { $sample } con esta entrada de Daylio

journal.window.import.daylio.choice.replace = mover { $sample } a la hora que muestra esta vista previa.

journal.window.import.daylio.choice.move.to = mover esta entrada al { $when }

journal.window.import.daylio.fold.earlier = la primera

journal.window.import.daylio.fold.later = la segunda

journal.window.import.daylio.moved = { $count ->
    [one] se movió { $count } entrada.
    [many] se movieron { $count } de entradas.
   *[other] se movieron { $count } entradas.
    }

journal.window.import.daylio.zone.unknown = no se reconoce la zona horaria { $zone }.

journal.window.import.daylio.review.add = { $count ->
    [one] { $count } entrada para agregar.
    [many] { $count } de entradas para agregar.
   *[other] { $count } entradas para agregar.
    }

journal.window.import.daylio.review.update = { $count ->
    [one] { $count } entrada para actualizar.
    [many] { $count } de entradas para actualizar.
   *[other] { $count } entradas para actualizar.
    }

journal.window.import.daylio.review.move = { $count ->
    [one] { $count } entrada para mover.
    [many] { $count } de entradas para mover.
   *[other] { $count } entradas para mover.
    }

journal.window.import.daylio.review.omit = { $count ->
    [one] { $count } entrada para dejar fuera.
    [many] { $count } de entradas para dejar fuera.
   *[other] { $count } entradas para dejar fuera.
    }

journal.window.import.waiting.heading = en espera de tu revisión

journal.window.import.waiting.review = revisar

journal.window.import.drop.aria = soltar archivos para importar

journal.window.import.drop.heading = suelta archivos aquí

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, audio o imágenes. tu diario detecta de qué se trata.

journal.window.import.drop.choose = elegir archivos…

journal.window.import.drop.paste = pegar texto

journal.window.import.drop.analyzing = revisando { $filename }…

journal.window.import.drop.recognized = se reconoció { $source } · { $filename }

journal.window.import.drop.override.label = ¿importador incorrecto?

journal.window.import.drop.override.saving = cambiando de importador…

journal.window.import.drop.override.error = no se pudo cambiar de importador. vuelve a intentarlo.

journal.window.import.drop.review.cta = revisar antes de importar

journal.window.import.drop.continue.cta = continuar con { $source }

journal.window.import.drop.confirm.cta = confirmar detalles

journal.window.import.drop.clear = limpiar

journal.window.import.drop.already.imported = ya está en tu diario.

journal.window.import.drop.open.existing = abrir importación existente

journal.window.import.drop.error.generic = no se pudo leer este archivo. vuelve a intentarlo.

journal.window.import.drop.sync.prompt.ics.heading = ¿traer eventos de calendario de forma continua o importar este archivo una vez?

journal.window.import.drop.sync.prompt.ics.body = puedes traer eventos de calendario de forma continua desde la app de solstone en iphone, ipad o android, o importar este archivo una vez.

journal.window.import.drop.sync.prompt.ics.sync = ver calendario en fuentes

journal.window.import.drop.sync.prompt.ics.once = importar este archivo una vez

journal.window.import.catalog.heading = importar desde una app o exportación

journal.window.import.catalog.search.placeholder = buscar apps o formatos…

journal.window.import.catalog.search.aria = buscar importadores

journal.window.import.catalog.search.clear = limpiar búsqueda

journal.window.import.catalog.facets.aria = filtrar importadores por categoría

journal.window.import.catalog.empty = ningún importador coincide con "{ $query }".

journal.window.import.catalog.reset = mostrar todos los importadores

journal.window.import.scope.export.zip = exportación ZIP

journal.window.import.scope.export.csv = exportación CSV

journal.window.import.scope.blog.export = exportación de blog

journal.window.import.scope.desktop.export.zip = ZIP exportado · mejor en computadora

journal.window.import.scope.notebook.file = archivo de cuaderno

journal.window.import.scope.calendar.file = archivo de calendario

journal.window.import.scope.local.folder = carpeta local

journal.window.import.scope.document.file = documento

journal.window.import.scope.image.file = imagen

journal.window.import.scope.audio.video = audio o video

journal.window.import.scope.paste.text = texto pegado

journal.window.import.scope.export.zip.csv = exportación ZIP o CSV

journal.window.import.scope.export.zip.json = exportación ZIP o JSON

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.takeoutphotos.action.cancel = cancelar importación
journal.window.import.takeoutphotos.action.confirm = { $quantity ->
    [one] traer 1 foto
    [many] traer { $display } de fotos
   *[other] traer { $display } fotos
}
journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
    [one] traer 1 foto restante
    [many] traer { $display } de fotos restantes
   *[other] traer { $display } fotos restantes
}
journal.window.import.takeoutphotos.action.finish = terminar importación
journal.window.import.takeoutphotos.action.tryagain = reintentar
journal.window.import.takeoutphotos.action.viewimport = ver esta importación
journal.window.import.takeoutphotos.back = volver a importaciones
journal.window.import.takeoutphotos.cancelled.heading = importación cancelada
journal.window.import.takeoutphotos.cancelled.nomore = no entrarán más fotos. tu exportación se queda donde está.
journal.window.import.takeoutphotos.cancelled.none = no se agregó nada a tu diario. tu exportación se queda donde está.
journal.window.import.takeoutphotos.checked = { $quantity ->
    [one] se revisó 1 foto en su ubicación.
    [many] se revisaron { $display } de fotos en su ubicación.
   *[other] se revisaron { $display } fotos en su ubicación.
}
journal.window.import.takeoutphotos.confirmed.body = confirmado. la app de solstone en tu computadora ya puede traer las fotos elegidas. vuelve a la app de solstone para seguir el progreso. tu exportación se queda donde está como tu copia principal.
journal.window.import.takeoutphotos.confirmed.bodydevice = confirmado. la app de solstone en { $device } ya puede traer las fotos elegidas. vuelve a la app de solstone para seguir el progreso. tu exportación se queda donde está como tu copia principal.
journal.window.import.takeoutphotos.confirmed.heading = trayendo tus fotos de Google Takeout
journal.window.import.takeoutphotos.confirmed.waitingclaim = en espera de que la app de solstone empiece a traerlas.
journal.window.import.takeoutphotos.fromdevice = desde { $device }
journal.window.import.takeoutphotos.heading = revisar fotos de Google Takeout
journal.window.import.takeoutphotos.heading.finish = terminar importación de fotos de Google Takeout
journal.window.import.takeoutphotos.heading.resuming = confirmar fotos restantes de Google Takeout
journal.window.import.takeoutphotos.idle.body = inicia un escaneo desde la sección de importación de la app de solstone en tu computadora y luego abre el enlace de revisión desde ahí.
journal.window.import.takeoutphotos.idle.heading = no hay fotos de Google Takeout en espera de revisión
journal.window.import.takeoutphotos.leftout.ambiguous = fecha o coincidencia poco clara
journal.window.import.takeoutphotos.leftout.busymoments = tomas adicionales en momentos con muchas fotos
journal.window.import.takeoutphotos.leftout.footer = no se conserva contenido fotográfico de ningún elemento que quede fuera. tu exportación queda intacta.
journal.window.import.takeoutphotos.leftout.localdups = copias duplicadas en esta exportación
journal.window.import.takeoutphotos.leftout.localdupsnote = copias adicionales dentro de la exportación unificadas de forma local
journal.window.import.takeoutphotos.leftout.neardups = fotos casi duplicadas
journal.window.import.takeoutphotos.leftout.noise = otras fotos que quedaron fuera
journal.window.import.takeoutphotos.leftout.other = otros elementos que quedaron fuera
journal.window.import.takeoutphotos.leftout.outsiderange = fuera del rango de fechas elegido
journal.window.import.takeoutphotos.leftout.rejected = en la papelera o excluidos
journal.window.import.takeoutphotos.leftout.screenshots = capturas de pantalla
journal.window.import.takeoutphotos.leftout.shared = fotos compartidas
journal.window.import.takeoutphotos.leftout.sharednote = fotos compartidas o de un colaborador que no marcaste como favoritas
journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
    [one] 1 elemento quedó fuera
    [many] { $display } de elementos quedaron fuera
   *[other] { $display } elementos quedaron fuera
}
journal.window.import.takeoutphotos.leftout.uncertain = origen o detalles inciertos
journal.window.import.takeoutphotos.leftout.undated = sin fecha de toma
journal.window.import.takeoutphotos.leftout.undatednote = los elementos sin una fecha de toma confiable quedan fuera
journal.window.import.takeoutphotos.leftout.unreadable = elementos ilegibles
journal.window.import.takeoutphotos.leftout.unsupportedformat = fotos en formatos no compatibles
journal.window.import.takeoutphotos.leftout.unsupportedformatnote = formatos distintos de JPEG y PNG, como HEIC
journal.window.import.takeoutphotos.leftout.videos = videos
journal.window.import.takeoutphotos.localdups = { $quantity ->
    [one] se unificó de forma local 1 copia duplicada dentro de esta exportación.
    [many] se unificaron de forma local { $display } de copias duplicadas dentro de esta exportación.
   *[other] se unificaron de forma local { $display } copias duplicadas dentro de esta exportación.
}
journal.window.import.takeoutphotos.pinnedrange = se conserva el rango de fechas que elegiste antes: { $range }.
journal.window.import.takeoutphotos.range.all = todo
journal.window.import.takeoutphotos.range.allsince = todo (desde { $earliest })
journal.window.import.takeoutphotos.range.empty = no hay fotos elegidas en este rango de fechas. elige un rango más amplio para traer fotos.
journal.window.import.takeoutphotos.range.heading = qué fechas incluir
journal.window.import.takeoutphotos.range.oneyear = el último año
journal.window.import.takeoutphotos.range.sixmonths = los últimos 6 meses
journal.window.import.takeoutphotos.range.thirtydays = los últimos 30 días
journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
    [one] 1 foto elegida ya había quedado fuera de tu diario y tampoco se incluyó esta vez.
    [many] { $display } de fotos elegidas ya habían quedado fuera de tu diario y tampoco se incluyeron esta vez.
   *[other] { $display } fotos elegidas ya habían quedado fuera de tu diario y tampoco se incluyeron esta vez.
}
journal.window.import.takeoutphotos.recap.matched = { $quantity ->
    [one] 1 foto elegida coincidió con una foto que ya está en tu diario y sigue enlazada.
    [many] { $display } de fotos elegidas coincidieron con fotos que ya están en tu diario y siguen enlazadas.
   *[other] { $display } fotos elegidas coincidieron con fotos que ya están en tu diario y siguen enlazadas.
}
journal.window.import.takeoutphotos.recap.received = { $quantity ->
    [one] 1 foto ya llegó a tu diario y se queda ahí.
    [many] { $display } de fotos ya llegaron a tu diario y se quedan ahí.
   *[other] { $display } fotos ya llegaron a tu diario y se quedan ahí.
}
journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
    [one] 1 foto elegida ya se había quitado de tu diario y siguió fuera.
    [many] { $display } de fotos elegidas ya se habían quitado de tu diario y siguieron fuera.
   *[other] { $display } fotos elegidas ya se habían quitado de tu diario y siguieron fuera.
}
journal.window.import.takeoutphotos.resuming.lostack = en tu diario ya consta qué pasó con cada una de las fotos elegidas. confirma para terminar esta importación sin enviar más fotos.
journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
    [one] queda 1 foto por traer.
    [many] quedan { $display } de fotos por traer.
   *[other] quedan { $display } fotos por traer.
}
journal.window.import.takeoutphotos.stale.body = es posible que esta revisión haya terminado, se haya cancelado o haya vencido. inicia un escaneo o vuelve a escanear desde la sección de importación de la app de solstone en tu computadora.
journal.window.import.takeoutphotos.stale.heading = este enlace de revisión ya no está activo
journal.window.import.takeoutphotos.stalenotice = esta revisión cambió, así que abajo se muestran las cantidades más recientes.
journal.window.import.takeoutphotos.summary.plain = { $quantity ->
    [one] tu diario eligió 1 foto memorable.
    [many] tu diario eligió { $display } de fotos memorables.
   *[other] tu diario eligió { $display } fotos memorables.
}
journal.window.import.takeoutphotos.summary.single = { $quantity ->
    [one] tu diario eligió 1 foto memorable ({ $date }).
    [many] tu diario eligió { $display } de fotos memorables ({ $date }).
   *[other] tu diario eligió { $display } fotos memorables ({ $date }).
}
journal.window.import.takeoutphotos.summary.span = tu diario eligió { $display } fotos memorables (de { $earliest } a { $latest }).
journal.window.import.takeoutphotos.tgznote = los archivos comprimidos TGZ necesitan una segunda lectura local en tu computadora después de que confirmes.
journal.window.import.takeoutphotos.thinkingnotsetup = todavía no se configuró el razonamiento. estas fotos igual pueden entrar ahora y quedar en espera de una descripción.
journal.window.import.takeoutphotos.unavailable.body = tu diario todavía no admite la revisión de fotos de Google Takeout. actualiza tu diario y luego inicia un escaneo desde la sección de importación de la app de solstone en tu computadora.
journal.window.import.takeoutphotos.unavailable.heading = actualiza tu diario para revisar fotos de Google Takeout
journal.window.import.takeoutphotos.units.days = { $quantity ->
    [one] 1 día
    [many] { $display } de días
   *[other] { $display } días
}
journal.window.import.takeoutphotos.units.gloss = cada foto nueva se describe una vez para que puedas buscarla. cuando llega una foto y tu diario encuentra una copia exacta que ya está ahí, enlaza la foto sin agregar otra copia. los días anteriores se procesan del más reciente al más antiguo, después de los días recientes. tu exportación se queda donde está como tu copia principal.
journal.window.import.takeoutphotos.units.heading = qué procesará esta importación
journal.window.import.takeoutphotos.units.photos = { $quantity ->
    [one] 1 foto
    [many] { $display } de fotos
   *[other] { $display } fotos
}
journal.window.import.takeoutphotos.units.segments = { $quantity ->
    [one] ~1 segmento
    [many] ~{ $display } de segmentos
   *[other] ~{ $display } segmentos
}
journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
    [one] ~1 pensamiento
    [many] ~{ $display } de pensamientos
   *[other] ~{ $display } pensamientos
}
journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
    [one] no se pudo leer 1 elemento durante el escaneo y se omitió.
    [many] no se pudieron leer { $display } de elementos durante el escaneo y se omitieron.
   *[other] no se pudieron leer { $display } elementos durante el escaneo y se omitieron.
}
journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
    [one] se omitió 1 foto en un formato no compatible durante el escaneo.
    [many] se omitieron { $display } de fotos en formatos no compatibles durante el escaneo.
   *[other] se omitieron { $display } fotos en formatos no compatibles durante el escaneo.
}
journal.window.import.takeoutphotos.updateerror = no se pudo conectar con tu diario para actualizar esta revisión. vuelve a intentarlo.
journal.window.import.status.stage.detect = revisando el archivo
journal.window.import.status.stage.unknown = procesando
journal.window.import.strings.stage.stage = etapa
journal.window.import.status.failed.line.execution = falló al procesar el archivo
journal.window.import.status.failed.line.publication = falló al guardar en tu diario
journal.window.import.status.unconfirmed.line.publication = no se pudo confirmar que se guardó en tu diario
journal.window.import.status.unconfirmed.line.finalization = no se pudo confirmar que terminó
journal.window.import.status.failed.line.timeout = se agotó el tiempo antes de terminar
journal.window.import.status.unconfirmed.line.timeout = se agotó el tiempo sin confirmar
journal.window.import.status.unconfirmed.line.interrupted = se interrumpió antes de terminar
journal.window.import.status.unavailable.line.storage = no se pudo revisar el estado guardado
journal.window.import.status.failed.line.detect = falló al revisar el archivo
journal.window.import.detail.failed.lead.execution = esta importación falló al procesar el archivo.
journal.window.import.detail.failed.lead.publication = esta importación falló al guardar en tu diario.
journal.window.import.detail.unconfirmed.lead.publication = tu diario no pudo confirmar que esta importación se terminó de guardar.
journal.window.import.detail.unconfirmed.lead.finalization = tu diario no pudo confirmar que esta importación terminó.
journal.window.import.detail.failed.lead.timeout = se agotó el tiempo de esta importación antes de que terminara.
journal.window.import.detail.unconfirmed.lead.timeout = se agotó el tiempo de esta importación antes de que tu diario pudiera confirmar que terminó.
journal.window.import.detail.unconfirmed.lead.interrupted = esta importación se interrumpió antes de terminar.
journal.window.import.detail.unavailable.lead.storage = tu diario no pudo revisar el estado guardado de esta importación.
journal.window.import.detail.failed.lead.detect = esta importación falló al revisar el archivo.
journal.window.import.detail.failed.lead.generic = esta importación falló durante el procesamiento.
journal.window.import.detail.outcome.next.execution = revisa que el archivo se abra normalmente y esté en un formato compatible, y revisa tu diario antes de volver a importarlo.
journal.window.import.detail.outcome.next.detect = revisa que el archivo se abra normalmente y esté en un formato compatible, y luego vuelve a intentar importarlo.
journal.window.import.detail.outcome.next.publication.failed = revisa que tu diario tenga espacio disponible, y revisa si ya hay algo de este archivo antes de volver a importarlo.
journal.window.import.detail.outcome.next.check.before.reimport = revisa tu diario para ver si ya hay algo de este archivo antes de volver a importarlo.
journal.window.import.detail.outcome.next.timeout = revisa tu diario para ver si ya hay algo de este archivo antes de volver a intentarlo.
journal.window.import.detail.outcome.next.interrupted = es posible que tu diario se haya reiniciado mientras esta importación estaba en curso. revisa si ya hay algo de este archivo antes de volver a importarlo.
journal.window.import.detail.outcome.next.reload.or.check = recarga esta página, o revisa tu diario para ver si ya hay algo de este archivo.
journal.window.import.detail.outcome.next.failed.generic = revisa el archivo y tu diario, y luego vuelve a intentar importarlo.
journal.window.import.link.label.view.import.details = ver detalles de la importación
journal.window.backup.history.details = sobre esta copia de seguridad
journal.window.backup.verification.passed = no se encontraron problemas en los datos revisados

journal.window.import.history.label.added = agregado

journal.window.backup.copy.operation.reason.labels.backup.running = hay una tarea de copia de seguridad en curso, así que no se desactivó ni se eliminó nada. espera a que termine y vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.teardown.not.started = no se pudo empezar a desactivar y eliminar tu copia de seguridad. no se hicieron cambios en la copia. vuelve a intentarlo y, si sigue sin poder empezar, pide ayuda.

journal.window.backup.copy.operation.reason.labels.teardown.partial = la desactivación y eliminación de tu copia de seguridad se detuvo a medias, así que puede haberse eliminado parte o todo. si sigue activada, vuelve a intentarlo para terminar. si vuelve a detenerse, pide ayuda.

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } creada
    [many] { $count } creadas
   *[other] { $count } creadas
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } fusionada
    [many] { $count } fusionadas
   *[other] { $count } fusionadas
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } creada
    [many] { $count } creadas
   *[other] { $count } creadas
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } fusionada
    [many] { $count } fusionadas
   *[other] { $count } fusionadas
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } copiada
    [many] { $count } copiadas
   *[other] { $count } copiadas
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } omitida
    [many] { $count } omitidas
   *[other] { $count } omitidas
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
        [one] 1 entrada actualizada se quedó sin faceta.
        [many] { $count } de entradas actualizadas se quedaron sin faceta.
       *[other] { $count } entradas actualizadas se quedaron sin faceta.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
        [one] 1 entrenamiento se quedó sin faceta.
        [many] { $count } de entrenamientos se quedaron sin faceta.
       *[other] { $count } entrenamientos se quedaron sin faceta.
    }

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] el primer viernes
    [second] el segundo viernes
    [third] el tercer viernes
    [fourth] el cuarto viernes
    [fifth] el quinto viernes
   *[last] el último viernes
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] el primer lunes
    [second] el segundo lunes
    [third] el tercer lunes
    [fourth] el cuarto lunes
    [fifth] el quinto lunes
   *[last] el último lunes
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] el primer sábado
    [second] el segundo sábado
    [third] el tercer sábado
    [fourth] el cuarto sábado
    [fifth] el quinto sábado
   *[last] el último sábado
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] el primer domingo
    [second] el segundo domingo
    [third] el tercer domingo
    [fourth] el cuarto domingo
    [fifth] el quinto domingo
   *[last] el último domingo
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] el primer jueves
    [second] el segundo jueves
    [third] el tercer jueves
    [fourth] el cuarto jueves
    [fifth] el quinto jueves
   *[last] el último jueves
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] el primer martes
    [second] el segundo martes
    [third] el tercer martes
    [fourth] el cuarto martes
    [fifth] el quinto martes
   *[last] el último martes
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] el primer miércoles
    [second] el segundo miércoles
    [third] el tercer miércoles
    [fourth] el cuarto miércoles
    [fifth] el quinto miércoles
   *[last] el último miércoles
    }

journal.window.stored.event.rrule.on.nth = { $base } { $days }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = una configuración inicial anterior ahí se interrumpió y no puede terminarse, así que no se guardó nada. usa una carpeta vacía en tu bucket.

journal.window.backup.copy.destination.existing.action = usar esta copia de seguridad

journal.window.backup.copy.destination.existing.back = ingresar otro destino

journal.window.backup.copy.destination.existing.lead = tu diario ya tiene una copia de seguridad ahí. si la usas, las copias nuevas se agregan a las que ya contiene.

journal.window.backup.copy.destination.existing.saved = guardado. tu diario ya tiene una copia de seguridad ahí, así que se te preguntará al respecto cuando actives la copia de seguridad.

journal.window.backup.copy.destination.existing.shared = si una copia de tu diario en otra computadora también hace copias de seguridad ahí, las dos computadoras comparten una sola copia de seguridad: desactivarla y eliminarla en cualquiera de las dos la elimina para ambas.

journal.window.backup.copy.destination.existing.title = ¿usar la copia de seguridad que ya está ahí?

journal.window.backup.copy.destination.in.use.saved = activar la copia de seguridad usa el destino que guardaste:

journal.window.backup.copy.destination.in.use.unsaved = guarda este destino antes de activar la copia de seguridad o vacía estos campos para usar el que guardaste:

journal.window.backup.copy.destination.in.use.unsaved.first = guarda este destino antes de activar la copia de seguridad.

journal.window.backup.copy.destination.reason.labels.repository.key.refused = ya hay una copia de seguridad ahí que tu clave de recuperación no puede abrir. elige otro destino.

journal.window.backup.copy.destination.reason.labels.setup.cut.short = una configuración inicial anterior ahí se interrumpió y no puede terminarse. usa una carpeta vacía en tu bucket.

journal.window.backup.copy.operation.reason.labels.backup.changed = algo cambió en tu copia de seguridad o en tu diario mientras esto se ejecutaba, así que este intento no eliminó nada. vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.backup.unread = tu diario no puede determinar por su propio registro qué trasladó el traslado de contenido multimedia a tu copia de seguridad, y no pudo revisar tu copia para averiguarlo, así que este intento no eliminó nada. vuelve a intentarlo y, si sigue deteniéndose, revisa tu conexión y el almacenamiento de tu copia de seguridad.

journal.window.backup.copy.operation.reason.labels.portal.error = el portal de servicios no dio una respuesta que tu diario pudiera usar. vuelve a intentarlo en breve.

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = se restauró tu diario, pero no se pudo confirmar su configuración de copia de seguridad. revisa que la copia de seguridad cifrada esté activada.

journal.window.backup.offload.restore.unreadable.file = no se pudo leer de tu copia de seguridad

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    [one] no se pudo leer { $files } archivo de tu copia de seguridad.
    [many] no se pudieron leer { $files } de archivos de tu copia de seguridad.
    *[other] no se pudieron leer { $files } archivos de tu copia de seguridad.
    }

journal.window.backup.offload.restore.unreadable.heading = no se pudo restaurar todo

journal.window.backup.offload.restore.unreadable.step = elige "restaurar este día" para volver a intentarlo. si eso no trae todo de vuelta, busca ayuda. hasta que todo vuelva, deja tu copia de seguridad como está: no la desactives ni cambies su destino. puede guardar la única copia de lo que no volvió.

journal.window.backup.response.backup.refusal.your.destination.changed.since = el destino de tu copia de seguridad cambió desde que se te preguntó, así que no se activó ni se guardó nada.

journal.window.backup.response.destination.result.message.saved.without.being.checked = guardado, pero sin revisar: el programa de copia de seguridad no se inició

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = tu diario ya tiene una copia de seguridad ahí

journal.window.backup.status.check.unfinished.date.known = no pudo terminar, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = no pudo terminar, no se conoce la fecha

journal.window.backup.status.check.unfinished.weekly.date.known = no pudo terminar, { $recorded_at }. tu diario revisa de nuevo cada semana.

journal.window.backup.status.check.unfinished.weekly.date.unknown = no pudo terminar, no se conoce la fecha. tu diario revisa de nuevo cada semana.

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] tu última copia de seguridad terminó ({ $completed_at }). la siguiente estaba prevista para { $due_at } y todavía no termina.
   *[ahead] tu última copia de seguridad terminó ({ $completed_at }). la siguiente está prevista para { $due_at }.
    }

journal.window.backup.status.no.message = no se guardó ningún mensaje de error con este intento.

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] la siguiente copia de seguridad estaba prevista para { $due_at } y todavía no termina.
   *[ahead] la siguiente copia de seguridad está prevista para { $due_at }.
    }

journal.window.backup.status.step.check.cannot.finish = la revisión no pudo terminar. eso no significa que tu copia de seguridad esté dañada, pero busca ayuda con esto.

journal.window.backup.status.step.check.computer.online = revisa que la computadora de tu diario esté en línea. si lo está, busca ayuda.

journal.window.backup.status.step.check.not.explained = una versión anterior de tu diario no guardó por qué falló esta revisión, así que no dice si tu copia de seguridad está dañada. si la próxima revisión semanal pasa, este aviso desaparece. si sigue aquí después de eso, busca ayuda.

journal.window.backup.status.step.check.storage = si tu almacenamiento o sus credenciales cambiaron, elige "cambiar destino" en copia de seguridad. para cualquier otra cosa, busca ayuda.

journal.window.backup.status.step.find.storage = revisa que tu bucket y carpeta sigan ahí. si se movieron, elige "cambiar destino" en copia de seguridad. si ya no están, busca ayuda antes de configurar uno nuevo.

journal.window.backup.status.step.get.help = busca ayuda con esto.

journal.window.backup.status.step.key.is.kept = tu diario guarda esta clave por sí mismo. no es tu clave de recuperación, así que no tienes nada que revisar ni reemplazar. busca ayuda con esto.

journal.window.backup.status.step.leave.damaged = la revisión encontró daño en la copia de seguridad. busca ayuda con esto y deja la copia de seguridad como está hasta entonces: no la desactives ni cambies su destino. para tener una copia aparte de lo que sigue en tu diario, expórtalo.

journal.window.backup.status.step.leave.replaced.storage = esta revisión fue del almacenamiento que usabas antes. algunos originales anteriores podrían estar solo ahí, así que déjalo como está y busca ayuda con esto.

journal.window.backup.status.step.link.again = si es una copia vieja de tu diario, detenla y no la enlaces. si no, abre copia de seguridad y elige "configurar la copia de seguridad" para reenlazarla. si sol pbc ya no guarda tu copia de seguridad anterior, esto inicia una nueva. si el enlace se rechaza de nuevo, busca ayuda.

journal.window.backup.status.step.moved.computer = si moviste tu diario a otra computadora, no hay nada que hacer aquí. si quieres hacer la copia de seguridad desde esta, o no sabes de otra copia, busca ayuda antes de configurar la copia de seguridad de nuevo.

journal.window.backup.status.step.reload = recarga esta página para volver a intentarlo. si sigue igual, busca ayuda.

journal.window.backup.status.step.restart.computer = reinicia la computadora de tu diario. si sigue igual, busca ayuda.

journal.window.backup.status.step.stay.online = mantén tu diario en línea hasta que termine una copia de seguridad. si todavía se queda sin tiempo, busca ayuda.

journal.window.backup.status.step.try.by.hand = elige "hacer una copia de seguridad ahora" en copia de seguridad para volver a intentarlo. si vuelve a pasar, busca ayuda.

journal.window.backup.status.step.turn.on.in.portal = actívala ahí y la copia de seguridad se reanuda sola. 30 días después de que se detuvo la copia de seguridad cifrada, sol pbc elimina la copia que guarda.

journal.window.backup.status.step.turn.on.in.portal.then.try = actívala ahí y luego elige "hacer una copia de seguridad ahora" en copia de seguridad. 30 días después de que se detuvo la copia de seguridad cifrada, sol pbc elimina la copia que guarda.

journal.window.backup.status.step.wait = tu diario vuelve a intentarlo solo. si sigue igual, busca ayuda.

journal.window.backup.teardown.question.again = lo que encontró tu diario no coincide con lo que confirmaste, así que revisa esto de nuevo. parte de lo que hay en tu copia de seguridad podría no existir en ningún otro lugar. este intento no eliminó nada.

journal.window.backup.teardown.question.copies = { $files_quantity ->
    [one] el traslado de contenido multimedia copió { $files } original anterior ({ $details }) en tu copia de seguridad, y tu diario no puede relacionarlo con una grabación que todavía conserve.
    [many] el traslado de contenido multimedia copió { $files } de originales anteriores ({ $details }) en tu copia de seguridad, y tu diario no puede relacionarlos con grabaciones que todavía conserve.
    *[other] el traslado de contenido multimedia copió { $files } originales anteriores ({ $details }) en tu copia de seguridad, y tu diario no puede relacionarlos con grabaciones que todavía conserve.
    }

journal.window.backup.teardown.question.details.day = { $size }, fecha de subida: { $date }

journal.window.backup.teardown.question.details.range = { $size }, fechas de subida: del { $first } al { $last }

journal.window.backup.teardown.question.details.undated = { $size }, fecha de subida desconocida

journal.window.backup.teardown.question.keep = eliminar tu copia de seguridad elimina todo esto también. tu diario no puede restaurarlo desde tu copia de seguridad, así que restaurar todo primero no lo salvará. para conservarlo, conserva tu copia de seguridad. para detener copias nuevas sin eliminar nada, pausa la copia de seguridad en su lugar.

journal.window.backup.teardown.question.lead = parte de lo que hay en tu copia de seguridad podría no existir en ningún otro lugar, así que tu diario se detuvo para consultarte. este intento no eliminó nada.

journal.window.backup.teardown.question.others = { $backups_quantity ->
    [one] el almacenamiento de tu copia de seguridad también guarda { $backups } copia de seguridad ({ $details }) que tu diario no reconoce.
    [many] el almacenamiento de tu copia de seguridad también guarda { $backups } de copias de seguridad ({ $details }) que tu diario no reconoce.
    *[other] el almacenamiento de tu copia de seguridad también guarda { $backups } copias de seguridad ({ $details }) que tu diario no reconoce.
    }

journal.window.backup.teardown.question.size.unknown = tamaño desconocido

journal.window.backup.teardown.question.unlooked = tu diario no pudo revisar toda tu copia de seguridad, así que podría haber cosas ahí que no conoce.

journal.window.export.offload.unconfirmed.body = { $size } de grabaciones trasladadas no están en este diario ni estarán en este ZIP. tu diario no puede confirmar que tu copia de seguridad pueda restaurarlas. antes de dejar de usar este diario, abre copia de seguridad e intenta restaurarlas.

journal.window.export.offload.unconfirmed.title = no se pudo confirmar que sea posible restaurar { $days } de grabaciones anteriores

journal.window.export.ready.meta.dated = { $mode } · { $size } · preparada el { $day }, { $time }

journal.window.export.sized.counting.again = contado el { $measured_at } · { $days } · { $files }. contando de nuevo ahora.

journal.window.export.sized.on.date = contado el { $measured_at } · { $days } · { $files }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] se borran hoy a menos que las recuperes.
    [tomorrow] se borran mañana a menos que las recuperes.
   *[date] se borran el { $erase_day } a menos que las recuperes.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] se borra hoy a menos que la recuperes.
    [tomorrow] se borra mañana a menos que la recuperes.
   *[date] se borra el { $erase_day } a menos que la recuperes.
    }

journal.window.backup.copy.destination.edit.refusals.access = tu almacenamiento denegó el acceso, así que no se guardó nada. revisa el nombre del bucket y que estas credenciales puedan leer, escribir y eliminar ahí.

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = tu almacenamiento aceptó estas credenciales, pero la clave propia de tu diario no pudo abrir la copia ahí, así que no se guardó nada. pide ayuda con esto.

journal.window.backup.copy.destination.reason.labels.access = tu almacenamiento denegó el acceso. revisa el nombre del bucket y que estas credenciales puedan leer, escribir y eliminar ahí.

journal.window.backup.copy.destination.reason.labels.credentials.refused = el destino rechazó las credenciales. revísalas y vuelve a intentarlo.

journal.window.backup.copy.management.rotate.failed.changing = no terminó el cambio a una clave de recuperación nueva. elige "ver la clave de recuperación" y guarda la nueva, y conserva también la anterior. vuelve a reemplazar la clave para terminar con esa misma clave nueva. si no funciona, pide ayuda.

journal.window.backup.copy.management.rotate.failed.replaced = elige "ver la clave de recuperación" y guarda la que muestra. ahora es tu clave y puede restaurar tu diario cuando termine una copia de seguridad hecha con ella.

journal.window.backup.copy.management.rotate.failed.unchanged = no se reemplazó tu clave de recuperación. conserva la que guardaste.

journal.window.backup.copy.management.status.labels.last.prune.failed = no terminó

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = tu diario no pudo abrir tu copia de seguridad.

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = la copia de seguridad cifrada no está activada en el portal de servicios, así que se detuvo la restauración multimedia.

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = tu diario no pudo hacer coincidir algunos archivos con ninguna de sus grabaciones, así que no los restauró.

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = la configuración de tu copia de seguridad cambió antes de que terminara el cambio a una clave de recuperación nueva, así que volver a reemplazar la clave no puede terminarlo. elige "ver la clave de recuperación" y guarda la nueva, y conserva también la anterior. después pide ayuda.

journal.window.backup.copy.operation.reason.labels.destination.changed = la configuración de tu copia de seguridad cambió mientras esto se ejecutaba, así que se detuvo. vuelve a intentarlo.

journal.window.backup.copy.operation.reason.labels.journal.busy = sigue en curso otro cambio en tu diario. vuelve a intentarlo en un momento.

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = no se puede reemplazar tu clave de recuperación porque el servidor de datos personales de tu diario depende de ella.

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = la clave de recuperación que tiene tu diario no abre esta copia de seguridad, así que no se puede reemplazar aquí. pide ayuda con esto.

journal.window.backup.copy.operation.reason.labels.teardown.unknown = tu diario no puede saber hasta dónde llegó la desactivación, así que es posible que se haya eliminado parte o toda tu copia de seguridad. reinicia tu diario y vuelve a abrir copia de seguridad. si sigue activada, vuelve a intentarlo para terminar.

journal.window.backup.offload.restore.step.again = no se quitó nada de tu copia de seguridad. vuelve a intentarlo y, si vuelve a pasar, pide ayuda.

journal.window.backup.offload.restore.step.conflict = si el archivo que está en tu diario no es el que quieres, pide ayuda. mientras tanto, deja tu copia de seguridad como está.

journal.window.backup.offload.restore.step.keep = pide ayuda con esto. mientras tanto, deja tu copia de seguridad como está: no la desactives ni cambies su destino. es posible que guarde la única copia de lo que no regresó.

journal.window.backup.offload.restore.step.online = no se quitó nada de tu copia de seguridad. revisa que la computadora de tu diario esté en línea y vuelve a intentarlo. si vuelve a pasar, pide ayuda.

journal.window.backup.offload.restore.step.portal = actívala ahí y vuelve a intentarlo. 30 días después de que se detuvo la copia de seguridad cifrada, sol pbc elimina la copia que guarda.

journal.window.backup.offload.restore.step.restart = no se quitó nada de tu copia de seguridad. reinicia tu diario y vuelve a intentarlo. si vuelve a pasar, pide ayuda.

journal.window.backup.offload.restore.step.space = no se quitó nada de tu copia de seguridad. libera espacio en la computadora de tu diario y vuelve a intentarlo. si vuelve a pasar, pide ayuda.

journal.window.backup.offload.stopped.step.daily = no quitará un original hasta que se haya revisado su copia en tu copia de seguridad. lo vuelve a intentar cada día. si sigue así, pide ayuda.

journal.window.backup.offload.stopped.step.once = no quitará un original hasta que se haya revisado su copia en tu copia de seguridad. pide ayuda si vuelve a pasar.

journal.window.backup.response.destination.result.message.the.destination.refused.access = el destino denegó el acceso

journal.window.backup.restored.aside = { $files_quantity ->
    [one] al restaurar tu diario, se apartó { $files } archivo que no coincidió con ninguna grabación. puede ser una grabación que quieras recuperar o una copia de algo que borraste desde entonces.
    [many] al restaurar tu diario, se apartaron { $files } de archivos que no coincidieron con ninguna grabación. pueden ser grabaciones que quieras recuperar o copias de algo que borraste desde entonces.
   *[other] al restaurar tu diario, se apartaron { $files } archivos que no coincidieron con ninguna grabación. pueden ser grabaciones que quieras recuperar o copias de algo que borraste desde entonces.
}

journal.window.backup.restored.aside.step = { $files_quantity ->
    [one] pide ayuda para devolverlo o quitarlo.
    [many] pide ayuda para devolverlos o quitarlos.
   *[other] pide ayuda para devolverlos o quitarlos.
}

journal.window.backup.restored.aside.stored = { $files_quantity ->
    [one] es posible que el almacenamiento de tu copia de seguridad todavía lo guarde también.
    [many] es posible que el almacenamiento de tu copia de seguridad todavía los guarde también.
   *[other] es posible que el almacenamiento de tu copia de seguridad todavía los guarde también.
}

journal.window.backup.restored.hide = ocultar esto

journal.window.backup.restored.untold = { $files_quantity ->
    [one] al restaurar tu diario, { $files } archivo no volvió y tu diario no puede saber si se quitó a propósito. pide ayuda para buscarlo y conserva el almacenamiento de tu copia de seguridad hasta que lo hayas buscado: es posible que todavía esté ahí.
    [many] al restaurar tu diario, { $files } de archivos no volvieron y tu diario no puede saber si se quitaron a propósito. pide ayuda para buscarlos y conserva el almacenamiento de tu copia de seguridad hasta que los hayas buscado: es posible que todavía estén ahí.
   *[other] al restaurar tu diario, { $files } archivos no volvieron y tu diario no puede saber si se quitaron a propósito. pide ayuda para buscarlos y conserva el almacenamiento de tu copia de seguridad hasta que los hayas buscado: es posible que todavía estén ahí.
}

journal.window.backup.restored.untold.unknown = al restaurar tu diario, no se pudo revisar si faltan archivos. pide ayuda para buscarlos y conserva el almacenamiento de tu copia de seguridad hasta que los hayas buscado: es posible que todavía estén ahí.

journal.window.export.err.busy.body = ya se está preparando o descargando otra copia. vuelve a intentarlo cuando termine.

journal.window.export.err.busy.title = ya hay otra copia en curso

journal.window.export.err.download.body = el ZIP preparado ya no está o no se puede leer. prepara una copia nueva y, si vuelve a pasar, pide ayuda.

journal.window.export.err.download.title = no se pudo descargar esta copia

journal.window.import.consent.removal.never.started.many = nunca empezaron, así que no trajeron nada a tu diario.

journal.window.import.consent.removal.never.started.one = nunca empezó, así que no trajo nada a tu diario.

journal.window.import.consent.removal.never.started.own.erase = esto borra cualquier archivo original que guardó cada importación y su fila en el historial de importaciones.

journal.window.import.consent.removal.never.started.own.move = esto mueve cualquier archivo original que guardó cada importación y su fila en el historial de importaciones.

journal.window.import.detail.audio.gap.part = de { $start } a { $end } en la grabación

journal.window.import.detail.audio.gap.recording = de { $start } a { $end } en la grabación del { $recorded }

journal.window.import.detail.audio.gap.said = { $quantity ->
    [one] no se pudo leer parte de una grabación, así que no está en tu diario. el resto sí está.
    [many] no se pudieron leer partes de { $count } de grabaciones, así que no están en tu diario. el resto de cada una sí está.
   *[other] no se pudieron leer partes de { $count } grabaciones, así que no están en tu diario. el resto de cada una sí está.
}

journal.window.import.detail.audio.gap.step.app = si el original sigue en { $app }, reprodúcelo ahí para revisar qué falta. tu diario no volverá a intentarlo.

journal.window.import.detail.audio.gap.step.file = si todavía tienes el original, reprodúcelo para revisar qué falta. tu diario no volverá a intentarlo.

journal.window.import.detail.details.label = detalles

journal.window.import.history.count.imports = { $import_quantity ->
    [one] { $imports } importación
    [many] { $imports } de importaciones
   *[other] { $imports } importaciones
}

journal.window.import.import.delete.copy.waits.erase = no se borró porque sigue en curso una importación u otra eliminación. vuelve a intentarlo cuando termine.

journal.window.import.import.delete.copy.waits.move = no se movió porque sigue en curso una importación u otra eliminación. vuelve a intentarlo cuando termine.

journal.window.import.removal.date.added = fecha en que se agregó: { $day }

journal.window.import.import.delete.copy.originals.go.many = el contenido multimedia original de sus segmentos en la papelera se borra con las importaciones.

journal.window.import.import.delete.copy.originals.go.one = el contenido multimedia original de sus segmentos en la papelera se borra con la importación.

journal.window.import.import.delete.copy.originals.stay.many = los originales dañados de sus segmentos se quedan en la papelera hasta su fecha de borrado. una vez que se borren las importaciones, no podrás recuperarlos.

journal.window.import.import.delete.copy.originals.stay.one = los originales dañados de sus segmentos se quedan en la papelera hasta su fecha de borrado. una vez que se borre la importación, no podrás recuperarlos.

journal.window.import.import.delete.copy.shared.note = esto se quedó porque el registro de tu diario sobre su entrada de { $day } ({ $time }) está dañado. esa entrada, compartida con otra importación, puede ser la única copia que queda. elimina esa entrada en la vista recuerdos y vuelve a intentarlo.

journal.window.import.leave.file.question = el archivo que elegiste todavía no se importó. si sales ahora, tendrás que volver a elegirlo. ¿salir de todos modos?

journal.window.backup.offload.storage.elsewhere = tu diario guardó en copia de seguridad algunas grabaciones de { $dates } en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.

journal.window.backup.offload.storage.restore = tu diario intentará restaurar las grabaciones de la copia de seguridad que usa ahora.

journal.window.backup.offload.storage.skipped = algunas grabaciones que tu diario guardó en copia de seguridad en un almacenamiento anterior no volvieron.

journal.window.backup.offload.storage.unknown = tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $dates }. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.

journal.window.backup.offload.storage.elsewhere.days = {
    $days_quantity ->
        [one] tu diario guardó en copia de seguridad algunas grabaciones de { $days } día en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.
        [many] tu diario guardó en copia de seguridad algunas grabaciones de { $days } de días diferentes en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.
       *[other] tu diario guardó en copia de seguridad algunas grabaciones de { $days } días diferentes en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.
}

journal.window.backup.offload.storage.unknown.days = {
    $days_quantity ->
        [one] tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $days } día. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.
        [many] tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $days } de días diferentes. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.
       *[other] tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $days } días diferentes. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.
}

journal.window.import.ox.detail.document.choice = este archivo no es una exportación que tu diario reconozca. igual puedes traerlo como documento para leerlo y buscar en él.

journal.window.backup.linked.chronicle = la copia de seguridad se detuvo porque chronicle es una carpeta enlazada. la copia de seguridad no puede incluir su contenido.

journal.window.backup.linked.folders = la última copia de seguridad guardó los enlaces a estas carpetas, pero dejó fuera su contenido: { $folders }

journal.window.import.detail.merge.choices.hidden = los lugares o nombres que ocultaste en el archivo comprimido también están ocultos aquí.

journal.window.backup.copy.action.labels.confirm.key = confirmar clave

journal.window.backup.copy.management.rotate.confirm.leak = alguien que ya abrió o copió tu copia de seguridad todavía puede leer lo que copió. si esa persona también puede acceder al lugar donde está guardada, puede leer el resto y cada copia de seguridad más reciente, y tal vez pueda eliminar todo.

journal.window.backup.copy.management.rotate.confirm.leak.hosted = cualquiera que pueda iniciar sesión como tú en el portal de servicios puede acceder al lugar donde está guardada tu copia de seguridad. si otra persona pudiera hacerlo, quítale el acceso ahí antes de reemplazar tu clave. asegúrate de que solo tú puedas abrir tu correo electrónico, porque ahí llegan los códigos de inicio de sesión. luego quita cualquier correo electrónico o llave de acceso en el portal de servicios que no te pertenezca y cierra sesión en todos los demás dispositivos. si no puedes quitar alguno, reemplaza tu clave de todos modos y busca ayuda. ahora reemplaza tu clave, incluso si ya la reemplazaste antes de estos pasos. alguien que ya abrió tu copia de seguridad todavía podría acceder, hasta por tres días más, al lugar donde está guardada, y podría encontrar tu clave nueva en tu siguiente copia de seguridad. si alguien pudo haberla abierto, reemplaza tu clave una vez más después de tres días.

journal.window.backup.copy.management.rotate.confirm.leak.own = para mantener a esa persona fuera de tu almacenamiento, primero termina de reemplazar tu clave y guarda la nueva. luego crea credenciales nuevas en tu proveedor de almacenamiento, ingrésalas aquí con "cambiar destino" y elimina de inmediato las anteriores ahí.

journal.window.backup.copy.management.rotate.confirm.leak.title = si otra persona pudiera tener tu clave anterior, reemplazarla podría no ser suficiente

journal.window.backup.copy.management.rotate.confirm.leak.wait = termina esto primero. cuando esté listo, aquí podrás leer cómo mantener a alguien fuera de tu almacenamiento.

journal.window.backup.copy.management.rotate.failed.left = no se reemplazó tu clave de recuperación porque la configuración de tu copia de seguridad cambió o no se pudo revisar. elige "reemplazar la clave de recuperación" de nuevo y lee primero lo que dice. si esto vuelve a pasar, busca ayuda.

journal.window.backup.copy.management.rotate.left.at = un cambio de clave nunca terminó en tu almacenamiento anterior, "{ $where }".

journal.window.backup.copy.management.rotate.left.body = puedes reemplazar tu clave aquí. si tu copia de seguridad anterior todavía existe, al hacerlo tu diario la abandona: no podrá volver a usarla, tu clave nueva no la abrirá y alguien con una clave anterior todavía podría abrirla. si todavía pudieras necesitarla, busca ayuda primero.

journal.window.backup.copy.management.rotate.left.earlier = un cambio de clave nunca terminó en tu almacenamiento anterior.

journal.window.backup.copy.management.rotate.left.hosted = un cambio de clave nunca terminó en tu copia de seguridad cifrada anterior, operada por sol pbc.

journal.window.backup.copy.management.rotate.left.refused = tu diario no puede hacer copias de seguridad en este almacenamiento, así que no se guardó nada. este almacenamiento puede tener una copia de seguridad que necesita una clave de recuperación anterior, o no se pudo revisar. vuelve a intentarlo o elige otro bucket u otra carpeta. si eso no funciona, busca ayuda.

journal.window.backup.copy.management.rotate.left.refused.enable = tu diario no puede hacer copias de seguridad en este almacenamiento. ahí hay una copia de seguridad que tu diario abandonó cuando reemplazaste tu clave de recuperación. elige otro bucket u otra carpeta.

journal.window.backup.copy.management.rotate.left.refused.hosted = tu diario no puede volver a tu copia de seguridad cifrada anterior, operada por sol pbc, o no se pudo revisar. vuelve a intentarlo y, si eso no funciona, busca ayuda.
