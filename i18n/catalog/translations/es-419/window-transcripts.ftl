journal.window.health.backlog.catching.up.day = { $day } todavía se está poniendo al día →

journal.window.health.backlog.media.segments =
    { $quantity ->
        [one] { $count } segmento en espera del procesamiento de contenido multimedia
        [many] { $count } segmentos en espera del procesamiento de contenido multimedia
       *[other] { $count } segmentos en espera del procesamiento de contenido multimedia
    }

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.capture.audio.sounds =
    { $quantity ->
        [one] 1 sonido detectado
        [many] { $count } sonidos detectados
       *[other] { $count } sonidos detectados
    }

journal.window.health.capture.audio.sounds.saving =
    { $quantity ->
        [one] 1 sonido detectado · guardando
        [many] { $count } sonidos detectados · guardando
       *[other] { $count } sonidos detectados · guardando
    }

journal.window.health.capture.screen.displays =
    { $quantity ->
        [one] recibiendo { $count } pantalla, ~{ $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
        [many] recibiendo { $count } pantallas, ~{ $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
       *[other] recibiendo { $count } pantallas, ~{ $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
    }

journal.window.health.capture.terminal.snapshots =
    { $quantity ->
        [one] agregando { $count } instantánea, ~{ $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
        [many] agregando { $count } instantáneas, ~{ $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
       *[other] agregando { $count } instantáneas, ~{ $minute_quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }
    }

journal.window.health.device.activity.last.added = última vez que agregó algo: { $age }

journal.window.health.device.activity.last.reported = último reporte: { $age }

journal.window.health.device.activity.paired = vinculado { $age }

journal.window.health.device.capture.idle =
    { $seconds_quantity ->
        [one] inactivo: { $seconds } s
        [many] inactivo: { $seconds } s
       *[other] inactivo: { $seconds } s
    }

journal.window.health.device.delivery.last.known = último estado conocido: { $status }

journal.window.health.device.delivery.unavailable = no se pudo revisar el estado de la entrega.

journal.window.health.device.delivery.unavailable.checked = no se pudo revisar el estado de la entrega. última revisión exitosa: { $checked_at }.

journal.window.health.device.delivery.unavailable.checked.rows = no se pudo revisar el estado de la entrega. última revisión exitosa: { $checked_at }. las filas de abajo muestran esa última revisión.

journal.window.health.device.delivery.unavailable.rows = no se pudo revisar el estado de la entrega. las filas de abajo muestran esa última revisión.

journal.window.health.device.processing.queued =
    { $queue_quantity ->
        [one] en cola: { $queued }
        [many] en cola: { $queued }
       *[other] en cola: { $queued }
    }

journal.window.health.device.processing.running.and.queued =
    { $running_quantity ->
        [one] en ejecución ({ $running }, +{ $queue_quantity ->
        [one] { $queued } en cola
        [many] { $queued } en cola
       *[other] { $queued } en cola
    })
        [many] en ejecución ({ $running }, +{ $queue_quantity ->
        [one] { $queued } en cola
        [many] { $queued } en cola
       *[other] { $queued } en cola
    })
       *[other] en ejecución ({ $running }, +{ $queue_quantity ->
        [one] { $queued } en cola
        [many] { $queued } en cola
       *[other] { $queued } en cola
    })
    }

journal.window.health.device.processing.running.count =
    { $running_quantity ->
        [one] en ejecución ({ $running })
        [many] en ejecución ({ $running })
       *[other] en ejecución ({ $running })
    }

journal.window.health.device.processing.running.with.queue =
    { $queue_quantity ->
        [one] en ejecución (+{ $queued } en cola)
        [many] en ejecución (+{ $queued } en cola)
       *[other] en ejecución (+{ $queued } en cola)
    }

journal.window.health.device.source.technical.details = detalles técnicos: { $source }

journal.window.health.device.upload.count =
    { $quantity ->
        [one] 1 subida rechazada
        [many] { $count } subidas rechazadas
       *[other] { $count } subidas rechazadas
    }

journal.window.health.device.upload.count.since =
    { $quantity ->
        [one] 1 subida rechazada desde { $day }
        [many] { $count } subidas rechazadas desde { $day }
       *[other] { $count } subidas rechazadas desde { $day }
    }

journal.window.health.device.upload.count.source =
    { $quantity ->
        [one] { $source }: 1 subida rechazada
        [many] { $source }: { $count } subidas rechazadas
       *[other] { $source }: { $count } subidas rechazadas
    }

journal.window.health.device.upload.count.source.since =
    { $quantity ->
        [one] { $source }: 1 subida rechazada desde { $day }
        [many] { $source }: { $count } subidas rechazadas desde { $day }
       *[other] { $source }: { $count } subidas rechazadas desde { $day }
    }

journal.window.health.device.upload.reason.code = código del motivo: { $code }

journal.window.health.device.upload.unknown = se rechazó una subida

journal.window.health.device.upload.unknown.since = se rechazó una subida desde { $day }

journal.window.health.device.upload.unknown.source = { $source }: se rechazó una subida

journal.window.health.device.upload.unknown.source.since = { $source }: se rechazó una subida desde { $day }

journal.window.health.errors.advice.import = no se pudo importar. revisa el archivo de origen y reintenta, o { $log_link_start }ver los registros del importador de archivos{ $log_link_end }.

journal.window.health.errors.advice.import.stage = no se pudo importar en la etapa { $stage }. revisa el archivo de origen y reintenta, o { $log_link_start }ver los registros del importador de archivos{ $log_link_end }.

journal.window.health.errors.advice.service = se detectó un error del servicio. { $log_link_start }ver los registros del administrador del sistema{ $log_link_end } para ver detalles.

journal.window.health.errors.advice.thinking = los errores de razonamiento suelen desaparecer en la siguiente ejecución. { $log_link_start }ver los registros del entorno de ejecución del modelo{ $log_link_end } para ver detalles.

journal.window.health.errors.filter.day = mostrando los errores de { $day }

journal.window.health.errors.filter.day.talent = mostrando los errores de { $day } para { $talent }

journal.window.health.errors.filter.today = mostrando los errores de hoy

journal.window.health.errors.filter.today.talent = mostrando los errores de hoy para { $talent }

journal.window.health.glance.catching.up =
    { $quantity ->
        [one] poniéndose al día con { $count } tarea en segundo plano. última actualización { $age }.
        [many] poniéndose al día con { $count } tareas en segundo plano. última actualización { $age }.
       *[other] poniéndose al día con { $count } tareas en segundo plano. última actualización { $age }.
    }

journal.window.health.glance.checkin.stale = una ejecución del diario en { $run } dejó de reportarse a tu diario.

journal.window.health.glance.checkins.stale =
    { $quantity ->
        [one] una ejecución del diario en { $runs } dejó de reportarse a tu diario.
        [many] { $count } ejecuciones del diario dejaron de reportarse a tu diario: { $runs }.
       *[other] { $count } ejecuciones del diario dejaron de reportarse a tu diario: { $runs }.
    }

journal.window.health.glance.device.failing = tu diario no pudo aceptar subidas de { $device }.

journal.window.health.glance.device.silent = { $device } lleva { $age } sin agregar nada a tu diario.

journal.window.health.glance.device.silent.no.age = { $device } no ha agregado nada a tu diario últimamente.

journal.window.health.glance.devices.count.many =
    { $quantity ->
        [one] 1 dispositivo está agregando datos a tu diario.
        [many] { $count } dispositivos están agregando datos a tu diario.
       *[other] { $count } dispositivos están agregando datos a tu diario.
    }

journal.window.health.glance.devices.failing =
    { $quantity ->
        [one] tu diario no pudo aceptar subidas de { $count } dispositivo: { $devices }.
        [many] tu diario no pudo aceptar subidas de { $count } dispositivos: { $devices }.
       *[other] tu diario no pudo aceptar subidas de { $count } dispositivos: { $devices }.
    }

journal.window.health.glance.devices.not.adding.recently = necesita atención

journal.window.health.glance.devices.silent =
    { $quantity ->
        [one] { $count } dispositivo no ha agregado nada a tu diario últimamente: { $devices }.
        [many] { $count } dispositivos no han agregado nada a tu diario últimamente: { $devices }.
       *[other] { $count } dispositivos no han agregado nada a tu diario últimamente: { $devices }.
    }

journal.window.health.glance.service.attention = 1 servicio necesita atención: { $services }.

journal.window.health.glance.services.attention =
    { $quantity ->
        [one] { $count } servicio necesita atención: { $services }.
        [many] { $count } servicios necesitan atención: { $services }.
       *[other] { $count } servicios necesitan atención: { $services }.
    }

journal.window.health.history.caught.up.since = el historial está al día con todo lo que hay desde { $day }

journal.window.health.history.cost.consent = completar { $recordings } segmentos anteriores, { $day_outputs } resultados diarios y { $activities } actividades usa el modelo que elegiste. tu proveedor podría cobrarte por ello. el trabajo de hoy tiene prioridad.

journal.window.health.history.rate.hourly = aproximadamente { $rate } por hora

journal.window.health.integrity.maintenance.heading = mantenimiento

journal.window.health.integrity.maintenance.show.more = { $quantity ->
        [one] mostrar 1 elemento de mantenimiento más
        [many] mostrar { $count } de elementos de mantenimiento más
       *[other] mostrar { $count } elementos de mantenimiento más
    }

journal.window.health.local.program.requests =
    { $quantity ->
        [one] { $program } · { $count } solicitud · { $last_seen }
        [many] { $program } · { $count } solicitudes · { $last_seen }
       *[other] { $program } · { $count } solicitudes · { $last_seen }
    }

journal.window.health.logs.errors.count =
    { $quantity ->
        [one] { $count } error
        [many] { $count } errores
       *[other] { $count } errores
    }

journal.window.health.logs.lines.count =
    { $quantity ->
        [one] 1 línea
        [many] { $count } líneas
       *[other] { $count } líneas
    }

journal.window.health.logs.service.collapsed =
    { $line_quantity ->
        [one] ── { $service } ── ({ $lines } línea, ★ { $error_quantity ->
        [one] { $errors } error
        [many] { $errors } errores
       *[other] { $errors } errores
    })
        [many] ── { $service } ── ({ $lines } líneas, ★ { $error_quantity ->
        [one] { $errors } error
        [many] { $errors } errores
       *[other] { $errors } errores
    })
       *[other] ── { $service } ── ({ $lines } líneas, ★ { $error_quantity ->
        [one] { $errors } error
        [many] { $errors } errores
       *[other] { $errors } errores
    })
    }

journal.window.health.observe.local.reporting = la computadora de tu diario todavía no se reporta. mostrando { $stream }.

journal.window.health.observe.unknown.reporting = todavía no se puede identificar la computadora de tu diario. mostrando { $stream }.

journal.window.health.schedule.next.duration = en { $duration }

journal.window.health.schedule.next.named = siguiente: { $name } { $when }

journal.window.health.schedule.next.unnamed = próxima ejecución programada { $when }

journal.window.health.schedule.summary.due =
    { $due_quantity ->
        [one] { $scheduled_quantity ->
        [one] { $count } programado
        [many] { $count } programados
       *[other] { $count } programados
    } · uno está pendiente ahora
        [many] { $scheduled_quantity ->
        [one] { $count } programado
        [many] { $count } programados
       *[other] { $count } programados
    } · { $due } están pendientes ahora
       *[other] { $scheduled_quantity ->
        [one] { $count } programado
        [many] { $count } programados
       *[other] { $count } programados
    } · { $due } están pendientes ahora
    }

journal.window.health.schedule.summary.idle =
    { $quantity ->
        [one] { $count } programado
        [many] { $count } programados
       *[other] { $count } programados
    }

journal.window.health.schedule.summary.next =
    { $quantity ->
        [one] { $count } programado · siguiente { $when }
        [many] { $count } programados · siguiente { $when }
       *[other] { $count } programados · siguiente { $when }
    }

journal.window.health.search.queued =
    { $quantity ->
        [one] { $count } actualización en cola
        [many] { $count } actualizaciones en cola
       *[other] { $count } actualizaciones en cola
    }

journal.window.health.search.removals =
    { $quantity ->
        [one] { $count } todavía pendiente de quitar
        [many] { $count } todavía pendientes de quitar
       *[other] { $count } todavía pendientes de quitar
    }

journal.window.health.search.summary.details = { $status } { $details }.

journal.window.health.service.names.mcp = servidor de retransmisión de solstone.me

journal.window.health.service.names.mcp.local.door = conexiones directas de agentes

journal.window.health.speech.setup.download.bytes = { $received } de { $total }

journal.window.health.thinking.brain.checked = { $lane }, se revisó { $age }

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = ejecuciones: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = segmentos: { $completed } / { $total }

journal.window.health.thinking.check.running = en ejecución: { $agents }

journal.window.health.thinking.last.run.finished = la última ejecución terminó { $age }

journal.window.health.thinking.recent.errors =
    { $quantity ->
        [one] { $count } error reciente
        [many] { $count } errores recientes
       *[other] { $count } errores recientes
    }

journal.window.health.thinking.tokens.today =
    { $quantity ->
        [one] { $count } token usado hoy
        [many] { $count } tokens usados hoy
       *[other] { $count } tokens usados hoy
    }

journal.window.health.vitals.connection.quiet.since = sin actualizaciones desde hace { $duration }

journal.window.health.vitals.connection.updated = se actualizó { $age }

journal.window.health.vitals.health.accessible = estado: { $status }

journal.window.health.vitals.heartbeat.stopped =
    { $quantity ->
        [one] { $warning_start }{ $count } ejecución del diario dejó de reportarse:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
        [many] { $warning_start }{ $count } ejecuciones del diario dejaron de reportarse:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
       *[other] { $warning_start }{ $count } ejecuciones del diario dejaron de reportarse:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
    }

journal.window.health.vitals.heartbeat.warning =
    { $quantity ->
        [one] advertencia, 1 ejecución del diario dejó de reportarse
        [many] advertencia, { $count } ejecuciones del diario dejaron de reportarse
       *[other] advertencia, { $count } ejecuciones del diario dejaron de reportarse
    }

journal.window.health.vitals.queues.accessible = colas: { $status }

journal.window.health.vitals.schedules.accessible = programaciones: { $status }

journal.window.health.vitals.schedules.count =
    { $quantity ->
        [one] { $count } programada
        [many] { $count } programadas
       *[other] { $count } programadas
    }

journal.window.health.vitals.service.active = { $service }: en activo

journal.window.health.vitals.service.crashed = { $service }: falló

journal.window.health.vitals.service.retrying = { $service }: reintentando (reintentando)

journal.window.health.vitals.service.retrying.label = { $service } (reintentando)

journal.window.health.vitals.services.accessible = servicios: { $status }

journal.window.health.vitals.services.active =
    { $quantity ->
        [one] { $count } en activo
        [many] { $count } en activo
       *[other] { $count } en activo
    }

journal.window.health.vitals.services.attention = { $quantity ->
    [one] { $count } necesita atención
    [many] { $count } necesitan atención
   *[other] { $count } necesitan atención
}

journal.window.health.vitals.services.retrying =
    { $quantity ->
        [one] { $count } reintentando
        [many] { $count } reintentando
       *[other] { $count } reintentando
    }

journal.window.health.vitals.tasks.accessible = tareas: { $status }

journal.window.health.vitals.tasks.active =
    { $quantity ->
        [one] { $count } en activo
        [many] { $count } en activo
       *[other] { $count } en activo
    }

journal.window.health.vitals.thinking.accessible = razonamiento: { $status }

journal.window.health.vitals.thinking.running =
    { $quantity ->
        [one] { $count } en ejecución
        [many] { $count } en ejecución
       *[other] { $count } en ejecución
    }

journal.window.health.work.allow.confirm.body.counted = { $recording_quantity ->
    [one] se procesan { $recordings } segmento anterior y { $output_quantity ->
        [one] { $day_outputs } texto diario
        [many] { $day_outputs } textos diarios
       *[other] { $day_outputs } textos diarios
    } con el modelo que elegiste, lo que puede generar cargos de tu proveedor. primero se procesa el trabajo de hoy. no se te volverá a preguntar.
    [many] se procesan { $recordings } segmentos anteriores y { $output_quantity ->
        [one] { $day_outputs } texto diario
        [many] { $day_outputs } textos diarios
       *[other] { $day_outputs } textos diarios
    } con el modelo que elegiste, lo que puede generar cargos de tu proveedor. primero se procesa el trabajo de hoy. no se te volverá a preguntar.
   *[other] se procesan { $recordings } segmentos anteriores y { $output_quantity ->
        [one] { $day_outputs } texto diario
        [many] { $day_outputs } textos diarios
       *[other] { $day_outputs } textos diarios
    } con el modelo que elegiste, lo que puede generar cargos de tu proveedor. primero se procesa el trabajo de hoy. no se te volverá a preguntar.
}

journal.window.health.work.allow.confirm.body.generic = se procesan segmentos anteriores y textos diarios con el modelo que elegiste, lo que puede generar cargos de tu proveedor. primero se procesa el trabajo de hoy. no se te volverá a preguntar.

journal.window.health.work.allow.confirm.cancel = seguir esperando

journal.window.health.work.allow.confirm.title = ¿permitir que el modelo que elegiste procese el trabajo anterior?

journal.window.health.work.band.activities =
    { $quantity ->
        [one] { $count } actividad restante
        [many] { $count } actividades restantes
       *[other] { $count } actividades restantes
    }

journal.window.health.work.band.owner.requests =
    { $quantity ->
        [one] { $count } solicitud para rehacer un día
        [many] { $count } solicitudes para rehacer un día
       *[other] { $count } solicitudes para rehacer un día
    }

journal.window.health.work.band.permission =
    { $quantity ->
        [one] { $count } en espera de permiso
        [many] { $count } en espera de permiso
       *[other] { $count } en espera de permiso
    }

journal.window.health.work.band.progress =
    { $recordings_ready_quantity ->
        [one] { $band }: { $recordings_ready } segmento listo, { $recordings_left_quantity ->
        [one] { $recordings_left } restante
        [many] { $recordings_left } restantes
       *[other] { $recordings_left } restantes
    }; { $outputs_ready_quantity ->
        [one] { $outputs_ready } resultado diario listo
        [many] { $outputs_ready } resultados diarios listos
       *[other] { $outputs_ready } resultados diarios listos
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } restante
        [many] { $outputs_left } restantes
       *[other] { $outputs_left } restantes
    }.
        [many] { $band }: { $recordings_ready } segmentos listos, { $recordings_left_quantity ->
        [one] { $recordings_left } restante
        [many] { $recordings_left } restantes
       *[other] { $recordings_left } restantes
    }; { $outputs_ready_quantity ->
        [one] { $outputs_ready } resultado diario listo
        [many] { $outputs_ready } resultados diarios listos
       *[other] { $outputs_ready } resultados diarios listos
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } restante
        [many] { $outputs_left } restantes
       *[other] { $outputs_left } restantes
    }.
       *[other] { $band }: { $recordings_ready } segmentos listos, { $recordings_left_quantity ->
        [one] { $recordings_left } restante
        [many] { $recordings_left } restantes
       *[other] { $recordings_left } restantes
    }; { $outputs_ready_quantity ->
        [one] { $outputs_ready } resultado diario listo
        [many] { $outputs_ready } resultados diarios listos
       *[other] { $outputs_ready } resultados diarios listos
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } restante
        [many] { $outputs_left } restantes
       *[other] { $outputs_left } restantes
    }.
    }

journal.window.health.work.band.progress.details =
    { $recordings_ready_quantity ->
        [one] { $band }: { $recordings_ready } segmento listo, { $recordings_left_quantity ->
        [one] { $recordings_left } restante
        [many] { $recordings_left } restantes
       *[other] { $recordings_left } restantes
    }; { $outputs_ready_quantity ->
        [one] { $outputs_ready } resultado diario listo
        [many] { $outputs_ready } resultados diarios listos
       *[other] { $outputs_ready } resultados diarios listos
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } restante
        [many] { $outputs_left } restantes
       *[other] { $outputs_left } restantes
    }; { $details }.
        [many] { $band }: { $recordings_ready } segmentos listos, { $recordings_left_quantity ->
        [one] { $recordings_left } restante
        [many] { $recordings_left } restantes
       *[other] { $recordings_left } restantes
    }; { $outputs_ready_quantity ->
        [one] { $outputs_ready } resultado diario listo
        [many] { $outputs_ready } resultados diarios listos
       *[other] { $outputs_ready } resultados diarios listos
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } restante
        [many] { $outputs_left } restantes
       *[other] { $outputs_left } restantes
    }; { $details }.
       *[other] { $band }: { $recordings_ready } segmentos listos, { $recordings_left_quantity ->
        [one] { $recordings_left } restante
        [many] { $recordings_left } restantes
       *[other] { $recordings_left } restantes
    }; { $outputs_ready_quantity ->
        [one] { $outputs_ready } resultado diario listo
        [many] { $outputs_ready } resultados diarios listos
       *[other] { $outputs_ready } resultados diarios listos
    }, { $outputs_left_quantity ->
        [one] { $outputs_left } restante
        [many] { $outputs_left } restantes
       *[other] { $outputs_left } restantes
    }; { $details }.
    }

journal.window.health.work.band.recordings =
    { $quantity ->
        [one] { $count } en espera de segmentos
        [many] { $count } en espera de segmentos
       *[other] { $count } en espera de segmentos
    }

journal.window.health.work.hold.page = página { $page } de { $pages }

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count =
    { $quantity ->
        [one] { $item } · { $count } elemento: { $reason }
        [many] { $item } · { $count } elementos: { $reason }
       *[other] { $item } · { $count } elementos: { $reason }
    }

journal.window.health.work.hold.stale = el trabajo apartado se revisó por última vez { $checked_at }. revisando su estado de nuevo.

journal.window.health.work.hold.tasks.current =
    { $quantity ->
        [one] { $scope }: { $count } tarea en espera de una revisión de seguridad.
        [many] { $scope }: { $count } tareas en espera de una revisión de seguridad.
       *[other] { $scope }: { $count } tareas en espera de una revisión de seguridad.
    }

journal.window.health.work.hold.tasks.last.check =
    { $quantity ->
        [one] { $scope }: { $count } tarea en espera en la última revisión.
        [many] { $scope }: { $count } tareas en espera en la última revisión.
       *[other] { $scope }: { $count } tareas en espera en la última revisión.
    }

journal.window.health.work.hold.unavailable = el estado del trabajo en cola no está disponible. último estado conocido, revisado { $checked_at }.

journal.window.health.work.inspection.complete =
    { $quantity ->
        [one] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } día revisado ({ $range }). la revisión cubre todo el diario.
        [many] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } días revisados ({ $range }). la revisión cubre todo el diario.
       *[other] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } días revisados ({ $range }). la revisión cubre todo el diario.
    }

journal.window.health.work.inspection.incomplete =
    { $quantity ->
        [one] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } día revisado ({ $range }). la revisión está incompleta.
        [many] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } días revisados ({ $range }). la revisión está incompleta.
       *[other] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } días revisados ({ $range }). la revisión está incompleta.
    }

journal.window.health.work.inspection.stale =
    { $quantity ->
        [one] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } día revisado ({ $range }). último avance conocido, revisado { $checked_at }.
        [many] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } días revisados ({ $range }). último avance conocido, revisado { $checked_at }.
       *[other] { $checked_quantity ->
        [one] { $checked }
        [many] { $checked }
       *[other] { $checked }
    } de { $total } días revisados ({ $range }). último avance conocido, revisado { $checked_at }.
    }

journal.window.date.months.short.apr = abr

journal.window.date.months.short.aug = ago

journal.window.date.months.short.dec = dic

journal.window.date.months.short.feb = feb

journal.window.date.months.short.jan = ene

journal.window.date.months.short.jul = jul

journal.window.date.months.short.jun = jun

journal.window.date.months.short.mar = mar

journal.window.date.months.short.may = may

journal.window.date.months.short.nov = nov

journal.window.date.months.short.oct = oct

journal.window.date.months.short.sep = sep

journal.window.date.today = hoy

journal.window.date.tomorrow = mañana

journal.window.date.weekdays.friday = viernes

journal.window.date.weekdays.monday = lunes

journal.window.date.weekdays.saturday = sábado

journal.window.date.weekdays.short.fri = vie

journal.window.date.weekdays.short.mon = lun

journal.window.date.weekdays.short.sat = sáb

journal.window.date.weekdays.short.sun = dom

journal.window.date.weekdays.short.thu = jue

journal.window.date.weekdays.short.tue = mar

journal.window.date.weekdays.short.wed = mié

journal.window.date.weekdays.sunday = domingo

journal.window.date.weekdays.thursday = jueves

journal.window.date.weekdays.tuesday = martes

journal.window.date.weekdays.wednesday = miércoles

journal.window.date.yesterday = ayer

journal.window.health.accessible.label.active = activo

journal.window.health.accessible.label.none = ninguno

journal.window.health.accessible.label.services.all.running = servicios: todos en ejecución

journal.window.health.accessible.label.services.need.attention = servicios: necesitan atención

journal.window.health.accessible.label.services.status.unavailable = servicios: estado no disponible

journal.window.health.accessible.label.services.warning = servicios: advertencia

journal.window.health.accessible.label.stale = desactualizado

journal.window.health.accessible.label.stale.not.responding = desactualizado, no responde

journal.window.health.accessible.name.health.loading = estado: cargando

journal.window.health.accessible.name.health.summary.metrics = métricas del resumen de estado

journal.window.health.accessible.name.queues.loading = colas: cargando

journal.window.health.accessible.name.schedules.loading = horarios: cargando

journal.window.health.accessible.name.services.loading = servicios: cargando

journal.window.health.accessible.name.set.aside.work.pages = páginas de trabajo apartado

journal.window.health.accessible.name.tasks.loading = tareas: cargando

journal.window.health.accessible.name.thinking.loading = razonamiento: cargando

journal.window.health.action.a.required.field.is.missing = falta un campo obligatorio.

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = El reintento de importación desde la etapa{ $slot1 }{ $stage }{ $slot2 }estará disponible en una actualización futura

journal.window.health.action.import.retry.will.be.available.in.a.future.update = El reintento de importación estará disponible en una actualización futura

journal.window.health.action.missing.day = Falta { $slot1 }

journal.window.health.action.missing.import.id = Falta { $slot1 }

journal.window.health.action.missing.unit = Falta { $slot1 }

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = aún no has elegido un modelo. elige uno en razonamiento y vuelve a intentarlo.

journal.window.health.action.one.of.those.values.couldn.t.be.used = no se pudo usar uno de esos valores.

journal.window.health.action.reprocess.failed.cause = no se pudo reprocesar:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = identidad de reintento no válida

journal.window.health.action.retry.record.unrecognized = registro de reintento no reconocido

journal.window.health.action.saved.request.could.not.be.read = no se pudo leer la solicitud guardada

journal.window.health.action.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = ese trabajo cambió desde la última revisión de la lista. actualizando su estado.

journal.window.health.action.that.work.is.no.longer.set.aside = ese trabajo ya no está apartado

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = no se pudo conectar con el servicio en segundo plano. el bloqueo de seguridad sigue activo.

journal.window.health.action.the.retry.could.not.be.checked = no se pudo revisar el reintento.

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = el bloqueo de seguridad sigue activo. revisando de nuevo el estado del diario.

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = la fuente aún no se puede leer como contenido multimedia. reemplázala antes de reintentar

journal.window.health.action.this.work.is.still.held.after.checking.its.source = este trabajo sigue retenido después de revisar su fuente

journal.window.health.action.unknown.reprocess.flavor = Variante de reprocesamiento desconocida

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = solo puedes reprocesar días pasados. hoy y los días futuros todavía no están listos.

journal.window.health.action.your.request.is.saved.it.will.run.when.your = tu solicitud está guardada. se va a ejecutar cuando empiece el servicio en segundo plano de tu diario.

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = tu solicitud de reintento está guardada. el diario va a revisar este trabajo antes de reintentarlo.

journal.window.health.agent.errors.many = errores hoy

journal.window.health.agent.errors.one = error hoy

journal.window.health.backlog.action.process.now = priorizar el día

journal.window.health.backlog.action.redo.scratch = rehacer los textos

journal.window.health.backlog.bucket.description = estos días no pudieron terminar por sí solos. cada día muestra su estado actual.

journal.window.health.backlog.bucket.heading = días que necesitan ayuda

journal.window.health.backlog.confirm.redo.scratch = ¿rehacer este día entero desde cero? esto vuelve a hacer las partes que ya terminaron, así que va a tardar más.

journal.window.health.backlog.day.badge = atascado

journal.window.health.backlog.queued.feedback = solicitud guardada; el trabajo de hoy va primero

journal.window.health.backlog.scope = días recientes

journal.window.health.brain.brain.record.unavailable = registro del razonamiento no disponible

journal.window.health.brain.check.again = revisar de nuevo

journal.window.health.brain.thinking.status.unavailable = estado del razonamiento no disponible

journal.window.health.brain.unknown = desconocido

journal.window.health.button.label.allow.older.work = permitir trabajo anterior

journal.window.health.button.label.back.to.dashboard = ← volver al panel

journal.window.health.button.label.check.again = revisar de nuevo

journal.window.health.button.label.clear = limpiar

journal.window.health.button.label.export = exportar

journal.window.health.button.label.follow = seguir

journal.window.health.button.label.next = siguiente

journal.window.health.button.label.previous = anterior

journal.window.health.button.label.try.again = reintentar

journal.window.health.disclosure.label.inspection.details = detalles de la inspección

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = todavía no hay dispositivos vinculados.

journal.window.health.glance.devices.manage.manage.in.network = administrar en la red →

journal.window.health.glance.devices.pair.pair.a.device = vincular un dispositivo →

journal.window.health.glance.devices.see.see.your.devices.in.network = ver tus dispositivos en la red →

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = revisando en qué va tu diario…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = uno de tus dispositivos no se ha conectado con tu diario últimamente.

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = por ahora se desconoce el estado de entrega de algunos de tus dispositivos.

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = el estado de entrega de tus dispositivos no está disponible ahora.

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = no se pudo conectar con los servicios del diario. revisa que tu diario esté en ejecución.

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = el estado del trabajo en cola no está disponible ahora mismo.

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = parte del trabajo en cola está en espera de una revisión de seguridad.

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = la computadora de tu diario todavía no se reporta.

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = todavía no se puede identificar la computadora de tu diario.

journal.window.health.heading.checking.device.activity = revisando la actividad del dispositivo…

journal.window.health.heading.device.activity.is.unavailable.right.now = la actividad del dispositivo no está disponible ahora mismo.

journal.window.health.heading.health.state.couldn.t.be.loaded = no se pudo cargar el estado

journal.window.health.heading.no.device.is.reporting.live.activity = ningún dispositivo está informando su actividad en tiempo real.

journal.window.health.heading.no.devices.are.linked.to.your = todavía no hay dispositivos enlazados a tu diario.

journal.window.health.label.review.folder.privacy = revisar la privacidad de la carpeta

journal.window.health.label.view.backup.details = ver detalles de la copia de seguridad

journal.window.health.label.view.devices = ver dispositivos

journal.window.health.label.view.queued.work = ver el trabajo en cola

journal.window.health.link.label.get.help = pedir ayuda →

journal.window.health.link.label.manage.backup = administrar la copia de seguridad →

journal.window.health.link.label.view.devices = ver dispositivos →

journal.window.health.logs.a.required.field.is.missing = falta un campo obligatorio.

journal.window.health.logs.failed.to.read.log.file = No se pudo leer el archivo de registro

journal.window.health.logs.invalid.path = Ruta no válida

journal.window.health.logs.labels.logs.level.filter.level = nivel

journal.window.health.logs.labels.logs.level.option.all.levels = todos los niveles

journal.window.health.logs.labels.logs.level.option.errors.only = solo errores

journal.window.health.logs.labels.logs.level.option.info.above = info y niveles superiores

journal.window.health.logs.labels.logs.level.option.warnings.errors = advertencias y errores

journal.window.health.logs.labels.logs.service.filter.service = servicio

journal.window.health.logs.labels.logs.stream.filter.stream = flujo

journal.window.health.logs.log.file.not.found = No se encontró el archivo de registro

journal.window.health.logs.missing.path.parameter = Falta el parámetro { $slot1 }

journal.window.health.logs.that.file.couldn.t.be.read = no se pudo leer ese archivo.

journal.window.health.logs.that.file.isn.t.available = ese archivo no está disponible.

journal.window.health.logs.that.path.couldn.t.be.used = no se pudo usar esa ruta.

journal.window.health.option.label.all.services = todos los servicios

journal.window.health.option.label.all.streams = todos los flujos

journal.window.health.option.label.log = registro

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = No se pudo completar el informe de estado

journal.window.health.report.invalid = Valor de solicitud no válido

journal.window.health.report.missing = Falta un campo obligatorio

journal.window.health.report.unavailable = informe de estado no disponible

journal.window.health.schedule.names.brain.processing.check = revisión del procesamiento

journal.window.health.schedule.names.cadence.processing.schedule = horario de procesamiento

journal.window.health.schedule.names.facet.candidates.facet.suggestions = sugerencias de facetas

journal.window.health.schedule.names.heartbeat.journal.review = revisión del diario

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = limpieza de contenido multimedia original

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = limpieza de la copia de seguridad

journal.window.health.schedule.names.maintenance.backup.run.backup = copia de seguridad

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = revisión por muestreo de la copia de seguridad

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = revisión de contenido multimedia original

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = limpieza de registros

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = puesta al día de la eliminación de audio

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = puesta al día de los nombres de hablantes

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = puesta al día de la lista de voces

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = sugerencias de hablantes

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = limpieza de registros de hablantes

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = descubrimiento de voces

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = sugerencias de nombres de hablantes

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = borrado de elementos de la papelera con plazo vencido

journal.window.health.section.heading.backup = copia de seguridad

journal.window.health.section.heading.checking.device.activity = revisando la actividad del dispositivo…

journal.window.health.section.heading.journal.status.details = detalles del estado del diario

journal.window.health.section.heading.processing = procesamiento

journal.window.health.section.heading.programs.using.the.older.local.connection = programas que usan la conexión local anterior

journal.window.health.section.heading.right.now = ahora mismo

journal.window.health.section.heading.set.aside.work = trabajo apartado

journal.window.health.section.heading.work.in.your.journal = trabajo en tu diario

journal.window.health.service.names.convey.web.interface = interfaz web

journal.window.health.service.names.cortex.model.runtime = entorno de ejecución del modelo

journal.window.health.service.names.importer.file.importer = importador de archivos

journal.window.health.service.names.observe.screen.audio = pantalla y audio

journal.window.health.service.names.parakeet.transcription = transcripción

journal.window.health.service.names.schedule.task.scheduler = programador de tareas

journal.window.health.service.names.sense.media.processor = procesador de contenido multimedia

journal.window.health.service.names.spl.private.network = red privada

journal.window.health.service.names.supervisor.system.manager = administrador del sistema

journal.window.health.service.names.think.background.analysis = análisis en segundo plano

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = la configuración inicial automática está esperando para reintentar.

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = el reconocimiento de voz local no está listo.

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = la configuración inicial todavía no empezó.

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = se canceló la configuración inicial.

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = no se pudo revisar la configuración inicial del reconocimiento de voz.

journal.window.health.speech.setup.copy.state.checking.the.download = revisando la descarga

journal.window.health.speech.setup.copy.state.downloading = descargando

journal.window.health.speech.setup.copy.state.installing = instalando

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = no se pudo terminar la configuración inicial

journal.window.health.speech.setup.copy.state.setup.needs.attention = la configuración inicial necesita atención

journal.window.health.speech.setup.copy.state.setup.paused = configuración inicial en pausa

journal.window.health.speech.setup.copy.state.status.unavailable = estado no disponible

journal.window.health.speech.setup.copy.state.waiting.for.setup = en espera de la configuración inicial

journal.window.health.speech.setup.copy.summary.setup.details = detalles de la configuración inicial

journal.window.health.speech.setup.copy.summary.show.recovery.steps = mostrar los pasos de recuperación

journal.window.health.status.active = activo

journal.window.health.status.activity.processing = procesamiento de actividad

journal.window.health.status.adding = agregando

journal.window.health.status.all.queued.work = todo el trabajo en cola

journal.window.health.status.an.unnamed.device = un dispositivo sin nombre

journal.window.health.status.audio.muted = audio silenciado

journal.window.health.status.checking = revisando

journal.window.health.status.crashed = falló

journal.window.health.status.daily.processing = procesamiento diario

journal.window.health.status.day = día

journal.window.health.status.default = predeterminado

journal.window.health.status.delivery.unknown = estado de entrega desconocido

journal.window.health.status.didn.t.finish = no terminó

journal.window.health.status.didn.t.finish.importing = no terminó de importar

journal.window.health.status.due.now = pendiente ahora

journal.window.health.status.facet = faceta

journal.window.health.status.finishing.activities = terminando actividades

journal.window.health.status.finishing.older.days = terminando días anteriores

journal.window.health.status.idle = reposo

journal.window.health.status.import = importación

journal.window.health.status.imports = importaciones

journal.window.health.status.just.now = justo ahora

journal.window.health.status.loading = cargando

journal.window.health.status.loading.variant2 = cargando…

journal.window.health.status.mode = modo

journal.window.health.status.never.reported = nunca se reportó

journal.window.health.status.no.devices = no hay dispositivos

journal.window.health.status.no.recorded.days = aún no hay días

journal.window.health.status.ok = ok

journal.window.health.status.organizing.segments = organizando segmentos…

journal.window.health.status.power.saving = ahorro de energía

journal.window.health.status.processing = procesando…

journal.window.health.status.queued.processing = procesamiento en cola

journal.window.health.status.quiet = en silencio

journal.window.health.status.recent.days = días recientes

journal.window.health.status.retrying = reintentando

journal.window.health.status.running.variant2 = en ejecución…

journal.window.health.status.screen.locked = pantalla bloqueada

journal.window.health.status.search.updates = actualizaciones de la búsqueda

journal.window.health.status.segment = segmento

journal.window.health.status.segment.processing = procesamiento de segmento

journal.window.health.status.setup.details = detalles de la configuración inicial

journal.window.health.status.starting = iniciando…

journal.window.health.status.today = hoy

journal.window.health.status.transcribing.audio = transcribiendo el audio…

journal.window.health.status.unavailable = no disponible

journal.window.health.status.under.a.minute = menos de un minuto

journal.window.health.status.unknown = desconocido

journal.window.health.status.unnamed = sin nombre

journal.window.health.status.updating.older.days = actualizando días anteriores

journal.window.health.status.uploads.rejected = subidas rechazadas

journal.window.health.status.warning.services.retrying = advertencia, los servicios están reintentando

journal.window.health.status.weekly.reflection = reflexión semanal

journal.window.health.status.working = procesando…

journal.window.health.storage.privacy.accept = conservarlo en esta unidad

journal.window.health.storage.privacy.accepted = elegiste conservar tu diario en esta unidad, donde otras cuentas de la computadora de tu diario podrían leerlo.

journal.window.health.storage.privacy.changed = cambió el almacenamiento de tu diario. vuelve a cargar esta página antes de elegir, por favor.

journal.window.health.storage.privacy.heading = privacidad de la carpeta del diario

journal.window.health.storage.privacy.private = la carpeta de tu diario es privada para tu cuenta en su computadora.

journal.window.health.storage.privacy.save.failed = no se pudo guardar tu elección. vuelve a intentarlo, por favor.

journal.window.health.storage.privacy.unavailable = no se pudo revisar la privacidad de la carpeta de tu diario.

journal.window.health.storage.privacy.warning = otras cuentas de la computadora de tu diario podrían leer tu diario. no se pudo hacer privada su carpeta en esta unidad. puedes dejarlo aquí o moverlo a una unidad que mantenga las carpetas privadas.

journal.window.health.talent.names.entities.detection.entity.detection = detección de entidades

journal.window.health.talent.names.entities.entity.observer.entity.facts = hechos de la entidad

journal.window.health.talent.names.entities.possible.names.possible.names = nombres posibles

journal.window.health.talent.names.screen.screen.descriptions = descripciones de pantalla

journal.window.health.text.checking.backup.status = revisando el estado de la copia de seguridad…

journal.window.health.visible.text.active.imports = importaciones activas

journal.window.health.visible.text.active.runs = ejecuciones activas

journal.window.health.visible.text.all.services.running = todos los servicios en ejecución

journal.window.health.visible.text.audio = audio

journal.window.health.visible.text.audio.transcription = transcripción de audio

journal.window.health.visible.text.background.analysis = análisis en segundo plano

journal.window.health.visible.text.check.again = revisar de nuevo

journal.window.health.visible.text.checking.backup.status = revisando el estado de la copia de seguridad…

journal.window.health.visible.text.checking.journal.backlog = revisando el trabajo pendiente del diario…

journal.window.health.visible.text.checking.processing = revisando el procesamiento…

journal.window.health.visible.text.checking.this.work = revisando este trabajo…

journal.window.health.visible.text.checking.what.is.left = revisando lo que queda…

journal.window.health.visible.text.clear = limpiar

journal.window.health.visible.text.clock.skew = desfase del reloj

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = hoy no se pudieron revisar los errores de razonamiento.

journal.window.health.visible.text.default = predeterminado

journal.window.health.visible.text.dismiss = descartar

journal.window.health.visible.text.error = error

journal.window.health.visible.text.error.today = error hoy

journal.window.health.visible.text.errors.today = errores hoy

journal.window.health.visible.text.everything.is.idle = todo está en reposo

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = completar segmentos anteriores y actualizaciones diarias usa el modelo que elegiste. tu proveedor podría cobrarte. el trabajo de hoy va primero.

journal.window.health.visible.text.health = estado

journal.window.health.visible.text.hide = ▼ ocultar

journal.window.health.visible.text.idle = reposo

journal.window.health.visible.text.journal.source = fuente del diario

journal.window.health.visible.text.local.speech.recognition = reconocimiento de voz local

journal.window.health.visible.text.log.file = archivo de registro

journal.window.health.visible.text.log.updates.may.be.delayed = las actualizaciones del registro pueden demorarse

journal.window.health.visible.text.no.matching.recent.errors.yet = todavía no hay errores recientes que coincidan.

journal.window.health.visible.text.no.recent.errors = no hay errores recientes

journal.window.health.visible.text.no.recent.errors.variant2 = no hay errores recientes.

journal.window.health.visible.text.none.since.this.journal.started = ninguno desde que empezó este diario.

journal.window.health.visible.text.ok = ok

journal.window.health.visible.text.older.work.is.allowed.to.use = el trabajo anterior puede usar el modelo que elegiste. tu proveedor podría cobrarte por ello. el trabajo de hoy va primero.

journal.window.health.visible.text.on.the.computer.running.your.journal = en la computadora donde se ejecuta tu diario:

journal.window.health.visible.text.processing.details = detalles del procesamiento

journal.window.health.visible.text.processing.status.unavailable = estado del procesamiento no disponible.

journal.window.health.visible.text.programs.that.reach.your.journal.without = programas que se conectan con tu diario sin navegador desde que se inició el diario. esta lista se queda en la computadora de tu diario.

journal.window.health.visible.text.queued.work.status.is.unavailable = el estado del trabajo en cola no está disponible.

journal.window.health.visible.text.queues = colas

journal.window.health.visible.text.recent.errors = Errores recientes

journal.window.health.visible.text.retry = reintentar

journal.window.health.visible.text.retry.failed = falló el reintento

journal.window.health.visible.text.retry.sent = reintento enviado

journal.window.health.visible.text.retrying = reintentando…

journal.window.health.visible.text.run.id = id de la ejecución

journal.window.health.visible.text.running = en ejecución

journal.window.health.visible.text.saving.your.choice = guardando tu elección…

journal.window.health.visible.text.scene.analysis = análisis de escena

journal.window.health.visible.text.schedules = programaciones

journal.window.health.visible.text.screen = pantalla

journal.window.health.visible.text.service.logs = registros del servicio

journal.window.health.visible.text.service.status.unavailable = estado del servicio no disponible

journal.window.health.visible.text.services = servicios

journal.window.health.visible.text.services.need.attention = los servicios necesitan atención

journal.window.health.visible.text.services.retrying = los servicios están reintentando

journal.window.health.visible.text.show = ▶ mostrar

journal.window.health.visible.text.some.services.slow.to.respond = algunos servicios tardan en responder

journal.window.health.visible.text.sources.adding.to.your.journal = fuentes que agregan datos a tu diario

journal.window.health.visible.text.stale = desactualizado

journal.window.health.visible.text.system.activity = actividad del sistema

journal.window.health.visible.text.system.vitals = indicadores del sistema

journal.window.health.visible.text.taking.in.your.screen = recibiendo tu pantalla

journal.window.health.visible.text.tasks.variant2 = tareas

journal.window.health.visible.text.technical.details = detalles técnicos

journal.window.health.visible.text.terminal.sessions = sesiones de terminal

journal.window.health.visible.text.the.journal.has.not.finished.checking = el diario no ha terminado de revisar su trabajo. mantenlo en ejecución para ver el avance aquí.

journal.window.health.visible.text.the.retry.could.not.be.saved = no se pudo guardar el reintento. vuelve a intentarlo.

journal.window.health.visible.text.thinking = razonamiento

journal.window.health.visible.text.this.list.could.not.be.read = no se pudo leer esta lista. vuelve a intentarlo en un momento.

journal.window.health.visible.text.this.work.could.not.be.retried = no se pudo reintentar este trabajo.

journal.window.health.visible.text.try.again = reintentar

journal.window.health.visible.text.unavailable = no disponible

journal.window.health.visible.text.unknown = desconocido

journal.window.health.visible.text.unnamed.device = dispositivo sin nombre

journal.window.health.visible.text.updates.are.slow = las actualizaciones tardan en llegar

journal.window.health.visible.text.view.logs = ver registros

journal.window.health.visible.text.waiting = en espera…

journal.window.health.visible.text.waiting.for.live.updates = en espera de actualizaciones en tiempo real

journal.window.health.visible.text.warning = advertencia

journal.window.health.visible.text.what.s.going.into.your.journal = qué está recibiendo tu diario

journal.window.health.visible.text.your.choice.could.not.be.saved = no se pudo guardar tu elección. vuelve a intentarlo.

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = no se pudo guardar tu elección. vuelve a intentarlo, por favor.

journal.window.health.visible.text.your.devices = tus dispositivos

journal.window.health.visible.text.your.request.is.saved = tu solicitud está guardada.

journal.window.health.window.explanation.analysis.has.failed.repeatedly = el análisis falló varias veces.

journal.window.health.window.explanation.choose.a.model.in.thinking.before = elige un modelo en razonamiento antes de que este trabajo pueda ejecutarse.

journal.window.health.window.explanation.error.services.need.attention = error, los servicios necesitan atención

journal.window.health.window.explanation.in.under.a.minute = en menos de un minuto

journal.window.health.window.explanation.last.added.from.future = última incorporación con fecha u hora futura

journal.window.health.window.explanation.last.seen.from.future = última detección con fecha u hora futura

journal.window.health.window.explanation.network.error.loading.log.file = error de red al cargar el archivo de registro

journal.window.health.window.explanation.no.older.history.to.check = no hay historial anterior para revisar

journal.window.health.window.explanation.older.history.is.still.catching.up = el historial anterior todavía se está poniendo al día

journal.window.health.window.explanation.ran.into.a.problem = se encontró un problema

journal.window.health.window.explanation.reload.to.try.again = recarga para volver a intentarlo.

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = el modelo devolvió varias veces un resultado que no se puede usar.

journal.window.health.window.explanation.the.recording.could.not.be.read = no se pudo leer la grabación. reemplaza su fuente antes de volver a intentarlo.

journal.window.health.window.explanation.the.recording.has.no.audio.stream = la grabación no tiene un flujo de audio.

journal.window.health.window.explanation.this.processing.step.has.been.set = este paso del procesamiento quedó apartado.

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = esta grabación supera el límite de procesamiento de audio en este dispositivo. se conserva el original. usa una grabación más corta, reduce sus pistas de audio o procésala en una computadora.

journal.window.health.window.explanation.this.recording.is.larger.than.the = esta grabación es más grande que el límite de 16 mib en este dispositivo. se conserva el original. usa una grabación más pequeña o procésala en una computadora.

journal.window.health.window.explanation.waiting.before.another.attempt = en espera antes de otro intento.

journal.window.health.window.explanation.waiting.for.permission.to.process.older = en espera de permiso para procesar el trabajo anterior.

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = en espera de los segmentos de este día.

journal.window.health.window.explanation.your.requests.and.yesterday = tus solicitudes y ayer

journal.window.notifications.back = notificaciones

journal.window.notifications.device.mac.update.named.body = abre la app de solstone en { $device_name } para buscar la actualización. es posible que todavía sea necesario descargarla.

journal.window.notifications.device.mac.update.named.title = había una actualización de solstone disponible en { $device_name }

journal.window.notifications.device.mac.update.unnamed.body = abre la app de solstone en esa mac para buscar la actualización. es posible que todavía sea necesario descargarla.

journal.window.notifications.device.mac.update.unnamed.title = había una actualización de solstone disponible en una de tus mac

journal.window.notifications.device.windows.offline.named.body = tu diario no estaba accesible desde { $device_name }. los elementos permanecen guardados en esa PC mientras el diario no está accesible. abre la app de solstone en { $device_name } para revisar la conexión.

journal.window.notifications.device.windows.offline.named.title = { $device_name } no se pudo conectar con tu diario

journal.window.notifications.device.windows.offline.resolved.named.body = tu diario no estaba accesible desde { $device_name } y volvió a estar accesible más tarde. abre la app de solstone en { $device_name } si quieres revisar su conexión.

journal.window.notifications.device.windows.offline.resolved.unnamed.body = tu diario no estaba accesible desde esa PC y volvió a estar accesible más tarde. abre la app de solstone ahí si quieres revisar su conexión.

journal.window.notifications.device.windows.offline.unnamed.body = tu diario no estaba accesible desde esa PC. los elementos permanecen guardados en esa PC mientras el diario no está accesible. abre la app de solstone ahí para revisar la conexión.

journal.window.notifications.device.windows.offline.unnamed.title = una de tus PC con windows no se pudo conectar con tu diario

journal.window.notifications.device.windows.permission.named.body = una fuente en { $device_name } necesitaba permiso en windows. abre la app de solstone en { $device_name } para revisar sus fuentes.

journal.window.notifications.device.windows.permission.named.title = una fuente en { $device_name } necesitaba tu permiso

journal.window.notifications.device.windows.permission.resolved.named.body = una fuente en { $device_name } necesitaba permiso en windows y eso se resolvió más tarde. abre la app de solstone en { $device_name } si quieres revisar sus fuentes.

journal.window.notifications.device.windows.permission.resolved.unnamed.body = una fuente en esa PC necesitaba permiso en windows y eso se resolvió más tarde. abre la app de solstone en esa PC si quieres revisar sus fuentes.

journal.window.notifications.device.windows.permission.unnamed.body = una fuente en esa PC necesitaba permiso en windows. abre la app de solstone en esa PC para revisar sus fuentes.

journal.window.notifications.device.windows.permission.unnamed.title = una fuente en una de tus PC con windows necesitaba tu permiso

journal.window.notifications.device.windows.stopped.named.body = la recepción en { $device_name } tuvo un problema. abre la app de solstone en { $device_name } para revisar qué pasó.

journal.window.notifications.device.windows.stopped.named.title = la recepción tuvo un problema en { $device_name }

journal.window.notifications.device.windows.stopped.resolved.named.body = la recepción en { $device_name } tuvo un problema y eso se resolvió más tarde. abre la app de solstone en { $device_name } si quieres revisar la recepción.

journal.window.notifications.device.windows.stopped.resolved.unnamed.body = la recepción en esa PC tuvo un problema y eso se resolvió más tarde. abre la app de solstone en esa PC si quieres revisar la recepción.

journal.window.notifications.device.windows.stopped.unnamed.body = la recepción en esa PC tuvo un problema. abre la app de solstone en esa PC para revisar qué pasó.

journal.window.notifications.device.windows.stopped.unnamed.title = la recepción tuvo un problema en una de tus PC con windows

journal.window.notifications.devices.empty = ningún dispositivo tiene las alertas activadas

journal.window.notifications.devices.failed = no se pudo cargar esta lista de dispositivos

journal.window.notifications.door.count = { $count ->
    [one] { $count } sin leer en tu diario
    [many] { $count } sin leer en tu diario
   *[other] { $count } sin leer en tu diario
}

journal.window.notifications.door.cta = abrir notificaciones

journal.window.notifications.door.unknown = notificaciones recientes

journal.window.notifications.door.zero = todo al día

journal.window.notifications.empty = todavía no hay notificaciones

journal.window.notifications.failed = no se pudo abrir este aviso

journal.window.notifications.filter.all = todas

journal.window.notifications.filter.unread = { $count ->
    [one] sin leer ({ $count })
    [many] sin leer ({ $count })
   *[other] sin leer ({ $count })
}

journal.window.notifications.group.earlier = anteriores

journal.window.notifications.group.today = hoy

journal.window.notifications.group.yesterday = ayer

journal.window.notifications.loading = cargando notificaciones...

journal.window.notifications.locked = este diario está bloqueado

journal.window.notifications.mark.read = marcar como leída

journal.window.notifications.mark.shown = { $count ->
    [one] marcar como leída la que se muestra aquí
    [many] marcar como leídas las { $count } que se muestran aquí
   *[other] marcar como leídas las { $count } que se muestran aquí
}

journal.window.notifications.mark.unread = marcar como no leída

journal.window.notifications.more = cargar notificaciones anteriores

journal.window.notifications.offline = no se puede conectar con tu diario en este momento

journal.window.notifications.old = este diario todavía no guarda un historial de avisos

journal.window.notifications.open = abrir

journal.window.notifications.open.agents = abrir agentes

journal.window.notifications.open.backup = abrir copia de seguridad

journal.window.notifications.open.device = inspeccionar este dispositivo

journal.window.notifications.open.network = abrir red

journal.window.notifications.open.status = abrir estado

journal.window.notifications.open.storage = abrir configuración de almacenamiento

journal.window.notifications.open.thinking = abrir razonamiento

journal.window.notifications.page.lede = guardadas en tu diario. leer una aquí cierra su alerta en tus navegadores.

journal.window.notifications.page.title = notificaciones

journal.window.notifications.permission.allow = permitir alertas

journal.window.notifications.permission.allowed = alertas permitidas

journal.window.notifications.permission.blocked = alertas bloqueadas

journal.window.notifications.placeholder.body = también puedes marcar las notificaciones como leídas sin abrirlas.

journal.window.notifications.placeholder.title = selecciona una notificación

journal.window.notifications.read = leída

journal.window.notifications.registration = estos dispositivos pueden mostrar una alerta. los avisos permanecen en esta lista de cualquier forma.

journal.window.notifications.rejected = tu diario no conservó ese cambio

journal.window.notifications.remote.sync = se actualizó desde otro dispositivo.

journal.window.notifications.remove = quitar

journal.window.notifications.remove.confirm.body = esto la borra de tu historial de notificaciones en todos los dispositivos.

journal.window.notifications.remove.confirm.cancel = cancelar

journal.window.notifications.remove.confirm.ok = quitar

journal.window.notifications.remove.confirm.title = ¿quitar esta notificación de tu lista?

journal.window.notifications.remove.note = esto solo la quita de esta lista. no resuelve el problema.

journal.window.notifications.remove.short = quitar

journal.window.notifications.remove.warning = esto solo quita la notificación de tu lista. la advertencia en sí sigue activa hasta que se solucione.

journal.window.notifications.retry = reintentar

journal.window.notifications.settings.browser.default = muestra banners del sistema mientras haya una pestaña del diario abierta en este navegador.

journal.window.notifications.settings.browser.denied = este navegador bloqueó las notificaciones para esta dirección. permite las notificaciones para este sitio en la configuración del navegador y luego vuelve a cargar esta vista.

journal.window.notifications.settings.browser.embedded = cuando tu diario se abre dentro de la app de solstone, esa app se encarga de las alertas para este dispositivo.

journal.window.notifications.settings.browser.granted = las alertas están activadas en este navegador.

journal.window.notifications.settings.browser.test = enviar alerta de prueba

journal.window.notifications.settings.browser.test.failed = el diario no confirmó la prueba.

journal.window.notifications.settings.browser.test.saved = se guardó en el historial de notificaciones.

journal.window.notifications.settings.browser.title = alertas en este navegador

journal.window.notifications.settings.browser.turn.on = activar alertas del navegador

journal.window.notifications.settings.browser.unsupported = este navegador no admite banners de notificaciones del sistema. aun así, puedes leer todo en el historial de notificaciones.

journal.window.notifications.settings.devices.ambiguous = no se puede pausar desde aquí

journal.window.notifications.settings.devices.ambiguous.note = este registro de alertas no se puede asociar con un solo dispositivo aquí. en vez de eso, cambia las alertas en ese dispositivo.

journal.window.notifications.settings.devices.empty = todavía no se registró ningún dispositivo vinculado para recibir alertas. activa las alertas en la app de solstone en tu teléfono o computadora.

journal.window.notifications.settings.devices.failed = no se pudo cargar la lista de dispositivos vinculados.

journal.window.notifications.settings.devices.lede = última vez que cada dispositivo se registró para recibir alertas. pausar detiene las nuevas alertas en ese dispositivo sin desvincularlo.

journal.window.notifications.settings.devices.network = abrir red

journal.window.notifications.settings.devices.pause = pausar alertas

journal.window.notifications.settings.devices.paused = alertas en pausa

journal.window.notifications.settings.devices.paused.note = reanudar solo quita la pausa de las alertas de tu diario. las alertas también deben estar activadas en la configuración de ese dispositivo.

journal.window.notifications.settings.devices.registered = registrado por última vez: { $time }

journal.window.notifications.settings.devices.resume = reanudar alertas

journal.window.notifications.settings.devices.this = este dispositivo

journal.window.notifications.settings.devices.title = dispositivos que reciben alertas

journal.window.notifications.settings.devices.unpair = para desvincular un dispositivo de tu diario, abre red.

journal.window.notifications.settings.history.body = lee todas las notificaciones guardadas en tu diario, incluso cuando las alertas están desactivadas.

journal.window.notifications.settings.history.title = historial de notificaciones

journal.window.notifications.stale = el conteo puede estar desactualizado

journal.window.notifications.stale.saved = mostrando las notificaciones guardadas ({ $time }). el conteo de no leídas puede estar desactualizado.

journal.window.notifications.state.resolved = resuelta

journal.window.notifications.state.withdrawn = retirada

journal.window.notifications.today = ir a hoy

journal.window.notifications.today.count = { $count ->
    [one] notificaciones · { $count }
    [many] notificaciones · { $count }
   *[other] notificaciones · { $count }
}

journal.window.notifications.today.stale = notificaciones · el conteo puede estar desactualizado

journal.window.notifications.today.unknown = notificaciones

journal.window.notifications.today.zero = notificaciones

journal.window.notifications.undo.action = deshacer

journal.window.notifications.undo.text = { $count ->
    [one] se marcó { $count } como leída. las que llegaron después siguen sin leer.
    [many] se marcaron { $count } como leídas. las que llegaron después siguen sin leer.
   *[other] se marcaron { $count } como leídas. las que llegaron después siguen sin leer.
}

journal.window.notifications.unread = sin leer

journal.window.notifications.unread.empty = nada sin leer

journal.window.notifications.week.deleted.body = se eliminó esa reflexión semanal, así que se quitó su resumen de esta notificación.

journal.window.notifications.week.deleted.title = esta semana ya no está en tu diario

journal.window.notifications.week.failed.body = esta notificación sigue sin leer hasta que la semana se cargue en pantalla.

journal.window.notifications.week.failed.title = no se pudo cargar esta semana

journal.window.notifications.week.loading = cargando esta semana desde tu diario...

journal.window.notifications.week.open = abrir la página de la semana

journal.window.speakers.accessible.name.apply.assignment = aplicar la asignación

journal.window.speakers.accessible.name.apply.correction = aplicar la corrección

journal.window.speakers.accessible.name.assign.speaker = asignar hablante

journal.window.speakers.accessible.name.correct.attribution = corregir la atribución

journal.window.speakers.accessible.name.dismiss = descartar

journal.window.speakers.accessible.name.find.a.voice.by.name = buscar una voz por nombre

journal.window.speakers.accessible.name.segments = segmentos

journal.window.speakers.accessible.name.sort.voices = ordenar voces

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = falta un campo obligatorio.

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = la atribución no tiene un nivel de confianza medio

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = Elige dos hablantes distintos.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = La entidad '{ $speaker }' está oculta

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = La entidad '{ $speaker }' no es una Persona. Selecciona una Persona existente que no esté oculta.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = No se encontró la entidad '{ $speaker }'

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = Formato de día no válido

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = Clave de segmento no válida, o flujo no válido

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = Flujo no válido

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = Diseño del flujo no válido

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = Faltan campos obligatorios

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = No se proporcionaron datos

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = No se encontraron etiquetas de hablante

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = Elige otra oración que tenga una representación vectorial.

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = Elige una oración sin hablante.

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = la entrada de regex no era una cadena

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = el cuerpo de la solicitud debe ser un objeto JSON

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = No se encontró la representación vectorial de la oración

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = la oración todavía no tiene hablante asignado

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = No se encontró la oración en las etiquetas

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = la fuente no era una cadena

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = motivo desconocido de contaminación del propietario:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = Usa un día, un flujo y un segmento válidos, y luego elige una oración.

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = usa un solo nombre de archivo, sin ruta

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = el nombre de la fuente no es válido.

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = no se pudo aplicar ese cambio porque la oración no está en el estado correcto.

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = no se pudo leer esa solicitud JSON.

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = esa solicitud no terminó.

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = esa solicitud no tenía datos.

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = ese segmento o flujo no se pudo usar.

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = no se encontró esa oración. vuelve a cargar la página.

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = ese comando de hablantes no se puede ejecutar hasta que configures tu voz.

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = ese comando de hablante no se pudo ejecutar porque tu identidad de propietario configurada necesita atención.

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = ese comando de hablante no terminó.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = no se encontró ese hablante.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = no se pudo usar ese hablante porque está oculto.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = no se pudo usar ese hablante porque no es una persona.

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = no se pudo cargar esa revisión de hablante.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = no se pudo guardar esa voz porque suena demasiado a la tuya.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = no se pudo guardar esa voz porque la referencia de tu voz de propietario necesita atención.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = no se pudo actualizar esa voz ahora porque estaba ocupada. vuelve a intentarlo en un momento.

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = no se pudieron actualizar esas atribuciones de hablante ahora porque estaban ocupadas. vuelve a intentarlo en un momento.

journal.window.speakers.button.label.all = todos

journal.window.speakers.button.label.confirm = confirmar ✓

journal.window.speakers.button.label.corrections = correcciones

journal.window.speakers.button.label.load.more.segments = cargar más segmentos

journal.window.speakers.button.label.look.for.new.voices = buscar voces sin nombre

journal.window.speakers.button.label.needs.review = necesita revisión

journal.window.speakers.button.label.show.sentences.and.details = mostrar oraciones y detalles

journal.window.speakers.confidence.accessible =
    { $confidence ->
        [high] confianza alta
       *[medium] confianza media
    }

journal.window.speakers.confidence.label =
    { $confidence ->
        [high] alta
       *[medium] media
    }

journal.window.speakers.copy.action.not.now = ahora no

journal.window.speakers.copy.action.retry = reintentar

journal.window.speakers.copy.action.set.aside = apartar

journal.window.speakers.copy.action.who.is.this = ¿quién es?

journal.window.speakers.copy.anchor = en tu diario

journal.window.speakers.copy.anchor.has.voice = en tu diario · su voz ya está ahí

journal.window.speakers.copy.check.name.error = no se pudo revisar este nombre. vuelve a intentarlo.

journal.window.speakers.copy.correct.scope = esta línea ya está corregida.

journal.window.speakers.copy.discovery.error = no se pudieron buscar voces sin nombre ahora mismo.

journal.window.speakers.copy.exit.not.person = no es una persona

journal.window.speakers.copy.filter.by.prefix = filtrando por:

journal.window.speakers.copy.filter.no.segments.today = no hay segmentos para este hablante en este día

journal.window.speakers.copy.grid.activity.one = segmento, nada por revisar

journal.window.speakers.copy.grid.activity.other = segmentos, nada por revisar

journal.window.speakers.copy.grid.body = días en los que algunas líneas todavía necesitan un nombre o una revisión

journal.window.speakers.copy.grid.title = segmentos por revisar

journal.window.speakers.copy.grid.unit.none = día tranquilo

journal.window.speakers.copy.grid.unit.one = segmento por revisar

journal.window.speakers.copy.grid.unit.other = segmentos por revisar

journal.window.speakers.copy.keep.separate.confirm = sí, alguien nuevo

journal.window.speakers.copy.load.error = no se pudo cargar esta voz. vuelve a intentarlo.

journal.window.speakers.copy.near.match.band = ¿ya está en tu diario?

journal.window.speakers.copy.overview.card.last.heard.prefix = última vez en tu diario

journal.window.speakers.copy.overview.card.samples.label = muestras

journal.window.speakers.copy.overview.card.segments.label = segmentos

journal.window.speakers.copy.overview.card.streams.prefix = flujos

journal.window.speakers.copy.overview.cohesion.labels.item1 = aprendiendo

journal.window.speakers.copy.overview.cohesion.labels.item2 = inicial

journal.window.speakers.copy.overview.cohesion.labels.item3 = mejorando

journal.window.speakers.copy.overview.cohesion.labels.item4 = buena

journal.window.speakers.copy.overview.cohesion.labels.item5 = fuerte

journal.window.speakers.copy.overview.cohesion.labels.item6 = estable

journal.window.speakers.copy.overview.cohesion.unmeasured = todavía sin medir

journal.window.speakers.copy.overview.known.voices.empty = todavía no se ha aprendido la voz de nadie más. cuando la misma voz aparezca en unos cuantos segmentos, esa persona va a aparecer aquí. también puedes etiquetar voces a mano en cualquier segmento.

journal.window.speakers.copy.overview.known.voices.header = voces conocidas

journal.window.speakers.copy.overview.known.voices.quality.hint = los puntos muestran cuánto se parecen las muestras de voz guardadas.

journal.window.speakers.copy.overview.known.voices.sorts.item1 = reciente

journal.window.speakers.copy.overview.known.voices.sorts.item2 = más muestras

journal.window.speakers.copy.overview.known.voices.sorts.item3 = alfabético

journal.window.speakers.copy.overview.new.voices.header = voces sin nombre

journal.window.speakers.copy.overview.owner.build.from.tags.label = guardar mi voz

journal.window.speakers.copy.overview.owner.built.prefix = creada

journal.window.speakers.copy.overview.owner.built.unknown = desconocida

journal.window.speakers.copy.overview.owner.cohesion.label = consistencia

journal.window.speakers.copy.overview.owner.help.label = enseñar mi voz

journal.window.speakers.copy.overview.owner.progress.unknown = avance del aprendizaje no disponible

journal.window.speakers.copy.overview.owner.refreshed.prefix = actualizada

journal.window.speakers.copy.overview.owner.samples.cap.suffix = (el límite de muestras)

journal.window.speakers.copy.overview.owner.samples.label = muestras de voz

journal.window.speakers.copy.overview.owner.status.error = no se pudo cargar el estado de la voz

journal.window.speakers.copy.overview.owner.streams.label = dónde aparece esta voz

journal.window.speakers.copy.overview.owner.streams.unknown = todavía sin determinar

journal.window.speakers.copy.overview.quality.error.heading = no se pudo cargar la calidad de la voz

journal.window.speakers.copy.overview.quality.header = calidad de la voz

journal.window.speakers.copy.overview.quality.high.label = con nombre

journal.window.speakers.copy.overview.quality.medium.label = nombre sugerido, por revisar

journal.window.speakers.copy.overview.quality.prebootstrap = tu diario todavía está aprendiendo tu voz

journal.window.speakers.copy.overview.quality.unlabeled.label = sin nombre todavía

journal.window.speakers.copy.overview.quality.unreadable.warning = no se pudieron leer algunos archivos locales de hablantes

journal.window.speakers.copy.overview.today.link.label = revisión de hoy →

journal.window.speakers.copy.overview.your.voice.confirmed = confirmada

journal.window.speakers.copy.overview.your.voice.header = tu voz

journal.window.speakers.copy.overview.your.voice.learning = todavía sin confirmar

journal.window.speakers.copy.owner.build.failed = no se pudo guardar tu voz. vuelve a intentarlo en un momento.

journal.window.speakers.copy.owner.candidate.effect = si eres tú, tus intervenciones pasadas aparecen como "tú". el diario actualiza las personas y el relato de las actividades de hoy y los últimos 7 días. las anteriores quedan tal como están.

journal.window.speakers.copy.owner.candidate.title = ¿es tu voz?

journal.window.speakers.copy.owner.choose.heading = ¿algo no está bien con tu voz guardada?

journal.window.speakers.copy.owner.confirm.label = sí, soy yo

journal.window.speakers.copy.owner.confirmed.summary = tu diario usa tu voz guardada para etiquetar tus líneas en conversaciones anteriores y nuevas.

journal.window.speakers.copy.owner.identity.needed = agrega tu nombre en la configuración para que tu diario pueda distinguir cuál voz es la tuya.

journal.window.speakers.copy.owner.identity.needed.label = agregar mi nombre

journal.window.speakers.copy.owner.not.ready.needs.more = tu diario busca tu voz cada día. si la encuentra, te pregunta. también puedes enseñarle tu voz ahora.

journal.window.speakers.copy.owner.not.ready.short.or.mixed = hasta ahora tus frases son sobre todo cortas, o están mezcladas con otras voces, así que enseñar tu voz es lo que más ayuda.

journal.window.speakers.copy.owner.redo.body = marca frases más largas que hayas dicho tú y luego elige "actualizar mi voz". tu voz guardada solo cambia si las nuevas líneas coinciden lo suficiente y pasan la revisión de calidad.

journal.window.speakers.copy.owner.redo.done = tu voz está actualizada

journal.window.speakers.copy.owner.redo.label = enseñar mi voz otra vez

journal.window.speakers.copy.owner.redo.not.enough = enseña unas cuantas frases adicionales más largas y después actualiza tu voz.

journal.window.speakers.copy.owner.redo.refused = las líneas que enseñaste no coinciden lo suficiente con la voz guardada, así que tu diario la conservó. si se guardó la voz de otra persona o tu voz cambió, quita primero la voz guardada y vuelve a enseñarle tu voz al diario.

journal.window.speakers.copy.owner.redo.refused.quality = las líneas que enseñaste no pasaron la verificación de calidad para reemplazar tu voz guardada, así que tu diario la conservó. vuelve a intentarlo con más líneas largas en las que solo hables tú.

journal.window.speakers.copy.owner.redo.refused.title = tu voz guardada no cambió

journal.window.speakers.copy.owner.redo.save.label = actualizar mi voz

journal.window.speakers.copy.owner.redo.title = volver a enseñar tu voz

journal.window.speakers.copy.owner.redo.unchanged = tu voz ya coincide con lo que enseñaste, así que no cambió nada.

journal.window.speakers.copy.owner.refine.desc = volver a enseñarla la hace más precisa. tu voz guardada solo cambia si lo que enseñas coincide lo suficiente y pasa la verificación de calidad.

journal.window.speakers.copy.owner.refine.title = la voz guardada es tuya, pero a menudo no se reconoce

journal.window.speakers.copy.owner.reject.label = no, no soy yo

journal.window.speakers.copy.owner.relabel.done = las conversaciones pasadas ahora muestran qué líneas son tuyas.

journal.window.speakers.copy.owner.relabel.scope = el diario actualiza las personas y el relato de las actividades de hoy y los últimos 7 días. las anteriores quedan tal como están. en conversaciones nuevas, tus intervenciones aparecen como "tú".

journal.window.speakers.copy.owner.relabel.started = tu voz quedó guardada. tu diario está actualizando las etiquetas de las conversaciones pasadas de todos los meses. puedes salir de esta página.

journal.window.speakers.copy.owner.relabel.waiting = las conversaciones pasadas se actualizarán en el plazo de un día.

journal.window.speakers.copy.owner.replace.desc = primero quita la voz guardada y luego enseña la tuya. las etiquetas automáticas de hablantes se borran hasta que enseñes una voz nueva.

journal.window.speakers.copy.owner.replace.title = está guardada la voz de otra persona o quieres empezar de nuevo

journal.window.speakers.copy.owner.reveal.close.label = continuar

journal.window.speakers.copy.owner.reveal.title = tu voz está confirmada

journal.window.speakers.copy.owner.teach.body = etiqueta frases más largas que hayas dicho tú. cuando pasen la revisión de calidad, tu voz se guarda automáticamente y el diario empieza a actualizar las etiquetas de conversaciones pasadas de todos los meses.

journal.window.speakers.copy.owner.teach.busy = hay una actualización de voz en curso. prueba la siguiente frase en un momento.

journal.window.speakers.copy.owner.teach.empty = todavía no hay nada de las últimas dos semanas listo para enseñar

journal.window.speakers.copy.owner.teach.exhausted.title = eso es todo por ahora

journal.window.speakers.copy.owner.teach.failed = la actualización de la voz no terminó; intenta con otra frase en un momento

journal.window.speakers.copy.owner.teach.instead.label = enseñar mi voz en su lugar

journal.window.speakers.copy.owner.teach.loading = buscando frases que se puedan enseñar...

journal.window.speakers.copy.owner.teach.mine.label = soy yo

journal.window.speakers.copy.owner.teach.not.me.label = no soy yo

journal.window.speakers.copy.owner.teach.not.me.response = ok, sigo

journal.window.speakers.copy.owner.teach.partial = no se pudieron incluir algunas grabaciones recientes

journal.window.speakers.copy.owner.teach.pause.label = pausar

journal.window.speakers.copy.owner.teach.paused = enseñanza en pausa

journal.window.speakers.copy.owner.teach.refused.title = todavía no está listo

journal.window.speakers.copy.owner.teach.skip.label = omitir por ahora

journal.window.speakers.copy.owner.teach.start.label = empezar a enseñar

journal.window.speakers.copy.owner.teach.title = enseñar tu voz

journal.window.speakers.copy.owner.undo.cancel.label = conservar la voz guardada

journal.window.speakers.copy.owner.undo.confirm.body = esto quita definitivamente la voz guardada y borra las etiquetas automáticas de hablantes de las conversaciones pasadas, incluidas las de otras personas, hasta que enseñes una voz nueva.

journal.window.speakers.copy.owner.undo.confirm.label = quitar la voz guardada

journal.window.speakers.copy.owner.undo.confirm.safe = tus grabaciones, las etiquetas que pusiste a mano y las voces guardadas de otras personas quedan intactas. cuando enseñes tu voz, se volverán a etiquetar automáticamente las líneas que coincidan con ella en todos los meses.

journal.window.speakers.copy.owner.undo.confirm.title = ¿quitar tu voz guardada?

journal.window.speakers.copy.owner.undo.done = se quitó la voz guardada. enséñale ahora tu voz al diario y actualizará automáticamente las etiquetas de las líneas que coincidan con tu voz en todos los meses.

journal.window.speakers.copy.owner.undo.failed = no se pudo quitar tu voz. vuelve a intentarlo en un momento.

journal.window.speakers.copy.owner.undo.fold.item1 = tu diario no volverá a sugerir automáticamente la voz que quitaste.

journal.window.speakers.copy.owner.undo.fold.item2 = los nombres deducidos de lo que se dijo, sin una voz guardada, quedan borrados a menos que vuelvas a procesar esos días.

journal.window.speakers.copy.owner.undo.fold.item3 = los textos de las actividades de hoy y de los últimos 7 días se actualizan por sí solos. los anteriores se quedan como están a menos que vuelvas a procesar esos días.

journal.window.speakers.copy.owner.undo.fold.item4 = no necesitas exportar primero: aquí no se quitan grabaciones ni transcripciones. importar una exportación agrega contenido a tu diario y no revierte nada.

journal.window.speakers.copy.owner.undo.fold.summary = textos anteriores, nombres deducidos y exportaciones

journal.window.speakers.copy.owner.undo.hold.note = "enseñar mi voz" estará disponible de nuevo cuando esto termine. puedes salir de esta página mientras se borran las etiquetas.

journal.window.speakers.copy.owner.undo.label = quitar la voz guardada

journal.window.speakers.copy.owner.undo.running.heading = borrando las etiquetas automáticas de hablantes

journal.window.speakers.copy.play.from.here.label = reproducir desde aquí

journal.window.speakers.copy.preview.back = atrás

journal.window.speakers.copy.preview.body.fresh = en todos los lugares donde esta voz ha aparecido, en cada conversación, ahora y de aquí en adelante.

journal.window.speakers.copy.receipt.undo = deshacer

journal.window.speakers.copy.sample.unavailable = esta muestra no está disponible

journal.window.speakers.copy.sample.unverified.evidence = evidencia sin verificar

journal.window.speakers.copy.search.error = falló la búsqueda de personas en tu diario. vuelve a intentarlo.

journal.window.speakers.copy.search.label = otra persona

journal.window.speakers.copy.search.placeholder = buscar personas en tu diario

journal.window.speakers.copy.sheet.title = alguien sigue apareciendo

journal.window.speakers.copy.shelf.candidates = estas personas aparecen junto a esta voz:

journal.window.speakers.copy.shelf.mentions = otros nombres que se mencionan junto a esta voz:

journal.window.speakers.copy.shelf.no.evidence = no aparece nadie más junto a esta voz. busca en tu diario:

journal.window.speakers.copy.this.is.me = soy yo

journal.window.speakers.copy.this.is.me.guidance = enseña tu voz en la tarjeta "tu voz" de esta página, por separado de las voces de otras personas.

journal.window.speakers.copy.this.is.me.jump = ir a tu voz

journal.window.speakers.copy.tr.not.in.new.voices = esta voz todavía no está en "voces sin nombre". tiene que aparecer algunas veces más.

journal.window.speakers.copy.undo.done = deshecho. esta voz volvió a "voces sin nombre".

journal.window.speakers.copy.view.voice.samples = ver muestras de voz

journal.window.speakers.day.discovery.pattern.count =
    { $count_quantity ->
        [one] { $count } patrón de voz recurrente no coincide con nadie que hayas nombrado. escucha algunas muestras y ponles nombre.
        [many] { $count } patrones de voz recurrentes no coinciden con nadie que hayas nombrado. escucha algunas muestras y ponles nombre.
       *[other] { $count } patrones de voz recurrentes no coinciden con nadie que hayas nombrado. escucha algunas muestras y ponles nombre.
    }

journal.window.speakers.day.discovery.unnamed.count =
    { $count_quantity ->
        [one] voz sin nombre en todo tu diario ({ $count })
        [many] voces sin nombre en todo tu diario ({ $count })
       *[other] voces sin nombre en todo tu diario ({ $count })
    }

journal.window.speakers.disclosure.label.why.not.yet = ¿por qué todavía no?

journal.window.speakers.discovery.not.ran = todavía no se buscaron voces sin nombre. usa "buscar voces sin nombre" arriba para empezar.

journal.window.speakers.discovery.sample.count =
    { $count_quantity ->
        [one] { $count } muestra
        [many] { $count } muestras
       *[other] { $count } muestras
    }

journal.window.speakers.discovery.segment.count =
    { $count_quantity ->
        [one] { $count } segmento
        [many] { $count } segmentos
       *[other] { $count } segmentos
    }

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
        [one] { $count } voz
        [many] { $count } de voces
       *[other] { $count } voces
    }

journal.window.speakers.discovery.unused.samples =
    { $samples_quantity ->
        [one] no se pudo usar una muestra de voz ({ $samples })
        [many] no se pudieron usar algunas muestras de voz ({ $samples })
       *[other] no se pudieron usar algunas muestras de voz ({ $samples })
    }

journal.window.speakers.error.configured.owner.identity.is.not.admitted = no se acepta la identidad configurada del propietario

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = Representación vectorial demasiado parecida a la voz del propietario; no se puede guardar

journal.window.speakers.error.invalid.day.format = Formato de día no válido

journal.window.speakers.error.invalid.limit.offset.parameter = Parámetro limit/offset no válido

journal.window.speakers.error.invalid.month.format.expected.yyyymm = Formato de mes no válido, se espera YYYYMM

journal.window.speakers.error.invalid.sort.parameter = Parámetro de orden no válido

journal.window.speakers.error.invalid.speaker.parameter = Parámetro de hablante no válido

journal.window.speakers.error.naming.needs.request.id = esto necesita una versión más reciente de solstone en la computadora donde lo ejecutaste. actualiza solstone ahí, o vuelve a ejecutar el comando con --request-id y un valor que no hayas usado antes.

journal.window.speakers.error.no.transcript.found = No se encontró una transcripción

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = no se pudo usar uno de esos valores.

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = no se pudo cargar la calidad del reconocimiento porque debes revisar tu identidad configurada.

journal.window.speakers.error.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.speakers.error.that.month.couldn.t.be.used = no se pudo usar ese mes.

journal.window.speakers.error.that.request.couldn.t.be.used = esa solicitud no se pudo usar.

journal.window.speakers.error.that.request.didn.t.finish = esa solicitud no terminó.

journal.window.speakers.error.that.speaker.command.didn.t.finish = ese comando de hablante no terminó.

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = no se pudo cargar esa revisión de hablante.

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_id tiene que ser un entero

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = no se pudo cargar tu voz de propietario porque la identidad de propietario configurada necesita atención.

journal.window.speakers.field.placeholder.find.a.voice.by.name = buscar una voz por nombre

journal.window.speakers.filter.clear = mostrar todos los hablantes
journal.window.speakers.grid.all.named.count = { $quantity ->
        [one] 1 segmento, nada por revisar
        [many] { $count } de segmentos, nada por revisar
       *[other] { $count } segmentos, nada por revisar
    }

journal.window.speakers.grid.to.name.count = { $quantity ->
        [one] 1 segmento por revisar
        [many] { $count } de segmentos por revisar
       *[other] { $count } segmentos por revisar
    }

journal.window.speakers.heading.couldn.t.load.review = no se pudo cargar la revisión

journal.window.speakers.heading.couldn.t.load.segments = no se pudieron cargar los segmentos

journal.window.speakers.heading.couldn.t.load.speakers = no se pudieron cargar los hablantes

journal.window.speakers.heading.no.audio.sources = no hay fuentes de audio

journal.window.speakers.heading.no.sentences.to.review = no hay oraciones para revisar

journal.window.speakers.known.count.sample.one = { $count }{ $slot1 }muestra

journal.window.speakers.known.count.sample.other = { $count }{ $slot1 }muestras

journal.window.speakers.known.count.segment.one = { $count }{ $slot1 }segmento

journal.window.speakers.known.count.segment.other = { $count }{ $slot1 }segmentos

journal.window.speakers.known.placeholder.count =
    { $count_quantity ->
        [one] voz que todavía usa un nombre provisional ({ $count })
        [many] voces que todavía usan un nombre provisional ({ $count })
       *[other] voces que todavía usan un nombre provisional ({ $count })
    }

journal.window.speakers.known.search.empty = ninguna voz conocida coincide con "{ $query }"

journal.window.speakers.known.show.all.count =
    { $count_quantity ->
        [one] mostrar { $count } voz
        [many] mostrar todas las { $count } voces
       *[other] mostrar todas las { $count } voces
    }

journal.window.speakers.notice.couldn.t.load.voice.samples = no se pudieron cargar las muestras de voz.

journal.window.speakers.option.label.assign = asignar…

journal.window.speakers.option.label.correct = corregir…

journal.window.speakers.owner.cooldown.until.day = esa voz no se volverá a ofrecer. tu diario vuelve a buscar tu voz después de { $retry_day }, o puedes enseñarle tu voz ahora.

journal.window.speakers.owner.recordings.audio.count =
    { $recordings_quantity ->
        [one] { $recordings } grabación con audio hasta ahora
        [many] { $recordings } grabaciones con audio hasta ahora
       *[other] { $recordings } grabaciones con audio hasta ahora
    }

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
    [one] cuando tengas { $required } frase más larga, elige "actualizar mi voz". tu voz guardada solo cambia si las líneas nuevas coinciden lo suficiente y pasan la verificación de calidad.
    [many] cuando tengas { $required } de frases más largas, elige "actualizar mi voz". tu voz guardada solo cambia si las líneas nuevas coinciden lo suficiente y pasan la verificación de calidad.
   *[other] cuando tengas { $required } frases más largas, elige "actualizar mi voz". tu voz guardada solo cambia si las líneas nuevas coinciden lo suficiente y pasan la verificación de calidad.
}

journal.window.speakers.owner.relabel.incomplete =
    { $count_quantity ->
        [one] las conversaciones pasadas están actualizadas, excepto { $count } grabación que no se pudo actualizar.
        [many] las conversaciones pasadas están actualizadas, excepto { $count } grabaciones que no se pudieron actualizar.
       *[other] las conversaciones pasadas están actualizadas, excepto { $count } grabaciones que no se pudieron actualizar.
    }

journal.window.speakers.owner.relabel.progress =
    { $completed_quantity ->
        [one] actualizando conversaciones pasadas: { $completed } de { $total_quantity ->
        [one] { $total } grabación
        [many] { $total } grabaciones
       *[other] { $total } grabaciones
    }
        [many] actualizando conversaciones pasadas: { $completed } de { $total_quantity ->
        [one] { $total } grabación
        [many] { $total } grabaciones
       *[other] { $total } grabaciones
    }
       *[other] actualizando conversaciones pasadas: { $completed } de { $total_quantity ->
        [one] { $total } grabación
        [many] { $total } grabaciones
       *[other] { $total } grabaciones
    }
    }

journal.window.speakers.owner.relabel.undo.progress =
    { $completed_quantity ->
        [one] borrando etiquetas automáticas de hablantes: { $completed } de { $total_quantity ->
        [one] { $total } grabación actualizada
        [many] { $total } grabaciones actualizadas
       *[other] { $total } grabaciones actualizadas
    }
        [many] borrando etiquetas automáticas de hablantes: { $completed } de { $total_quantity ->
        [one] { $total } grabación actualizada
        [many] { $total } grabaciones actualizadas
       *[other] { $total } grabaciones actualizadas
    }
       *[other] borrando etiquetas automáticas de hablantes: { $completed } de { $total_quantity ->
        [one] { $total } grabación actualizada
        [many] { $total } grabaciones actualizadas
       *[other] { $total } grabaciones actualizadas
    }
    }

journal.window.speakers.owner.reveal.stream.count =
    { $streams_quantity ->
        [one] aparece en 1 lugar
        [many] aparece en { $streams } lugares
       *[other] aparece en { $streams } lugares
    }

journal.window.speakers.owner.status.error = no se pudo cargar el estado del propietario: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
    [one] etiqueta { $required } frase más larga que hayas pronunciado. si pasa la verificación de calidad, tu voz se guarda automáticamente y empieza a volver a etiquetar conversaciones anteriores de todos los meses.
    [many] etiqueta { $required } de frases más largas que hayas pronunciado. si pasan la verificación de calidad, tu voz se guarda automáticamente y empieza a volver a etiquetar conversaciones anteriores de todos los meses.
   *[other] etiqueta { $required } frases más largas que hayas pronunciado. si pasan la verificación de calidad, tu voz se guarda automáticamente y empieza a volver a etiquetar conversaciones anteriores de todos los meses.
}

journal.window.speakers.owner.teaching.exhausted.progress =
    { $statements_quantity ->
        [one] { $statements } de { $required_quantity ->
        [one] { $required } frase más larga
        [many] { $required } de frases más largas
       *[other] { $required } frases más largas
    } enseñada
        [many] { $statements } de { $required_quantity ->
        [one] { $required } frase más larga
        [many] { $required } de frases más largas
       *[other] { $required } frases más largas
    } enseñadas
       *[other] { $statements } de { $required_quantity ->
        [one] { $required } frase más larga
        [many] { $required } de frases más largas
       *[other] { $required } frases más largas
    } enseñadas
    }

journal.window.speakers.owner.teaching.progress =
    { $statements_quantity ->
        [one] { $statements } de { $required_quantity ->
        [one] { $required } frase más larga
        [many] { $required } de frases más largas
       *[other] { $required } frases más largas
    }
        [many] { $statements } de { $required_quantity ->
        [one] { $required } frase más larga
        [many] { $required } de frases más largas
       *[other] { $required } frases más largas
    }
       *[other] { $statements } de { $required_quantity ->
        [one] { $required } frase más larga
        [many] { $required } de frases más largas
       *[other] { $required } frases más largas
    }
    }

journal.window.speakers.owner.teaching.statements =
    { $statements_quantity ->
        [one] { $statements } frase enseñada
        [many] { $statements } de frases enseñadas
       *[other] { $statements } frases enseñadas
    }

journal.window.speakers.owner.voice.sample.count =
    { $statements_quantity ->
        [one] esta voz está en { $statements } frase de tu diario. reproduce una muestra antes de decidir.
        [many] esta voz está en { $statements } de frases de tu diario. reproduce algunas muestras antes de decidir.
       *[other] esta voz está en { $statements } frases de tu diario. reproduce algunas muestras antes de decidir.
    }

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256 tiene que ser un hash hexadecimal no vacío

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = El estado de Awareness no es "candidate"

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = La versión del candidato no coincide, o la generación está desactualizada

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = no se acepta la identidad configurada del propietario

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = Formato de día no válido

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = La clave del segmento no es válida

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = Faltan campos obligatorios

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = No hay una voz candidata disponible

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = No se proporcionaron datos

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = Tu voz no está guardada

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = no se pudo crear tu perfil de voz

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = el cuerpo de la solicitud debe ser un objeto JSON

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = No se pudo verificar el hash de la muestra

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = No se encontró la muestra en las muestras del candidato activo

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = usa un solo nombre de archivo, sin ruta

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = Ya existe un centroide de tu voz. Ejecuta { $slot1 } para actualizarlo con las etiquetas manuales actuales.

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = falta un campo obligatorio.

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = el nombre de la fuente no es válido.

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = no se pudo leer esa solicitud JSON.

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = no se pudo encontrar a esa persona.

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = esa solicitud no tenía datos.

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = ese segmento o flujo no se pudo usar.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = esa sugerencia de hablante está desactualizada.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = ese comando de hablante no se pudo ejecutar porque tu identidad de propietario configurada necesita atención.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = ese comando de hablante no terminó.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = no se pudo cargar esa revisión de hablante.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = no se pudo verificar esa muestra de voz con la evidencia guardada en el disco.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = esa muestra de hablante no tiene hashes de evidencia válidos.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = esa muestra de hablante tiene evidencia de audio sin verificar.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = esa muestra de hablante no pertenece a la voz candidata activa.

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = no se pudo actualizar esa voz ahora porque estaba ocupada. vuelve a intentarlo en un momento.

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = no hay una voz guardada que quitar.

journal.window.speakers.quality.progress.statements =
    { $count_quantity ->
        [one] { $count } frase más larga
        [many] { $count } de frases más largas
       *[other] { $count } frases más largas
    }

journal.window.speakers.sample.ordinal = muestra { $sample_number }

journal.window.speakers.section.heading.ready.to.review = listo para revisar

journal.window.speakers.segment.meeting.matching.prompt =
    { $count_quantity ->
        [one] esta reunión tiene { $count } hablante con nombre, pero su voz todavía no se puede emparejar. asignar aunque sea unas pocas oraciones mejorará el emparejamiento de voces para reuniones futuras.
        [many] esta reunión tiene { $count } hablantes con nombre, pero sus voces todavía no se pueden emparejar. asignar aunque sea unas pocas oraciones mejorará el emparejamiento de voces para reuniones futuras.
       *[other] esta reunión tiene { $count } hablantes con nombre, pero sus voces todavía no se pueden emparejar. asignar aunque sea unas pocas oraciones mejorará el emparejamiento de voces para reuniones futuras.
    }

journal.window.speakers.segment.review.badge =
    { $quantity ->
        [one] { $count } para revisar
        [many] { $count } para revisar
       *[other] { $count } para revisar
    }

journal.window.speakers.segment.speaker.count =
    { $count_quantity ->
        [one] { $count } hablante
        [many] { $count } hablantes
       *[other] { $count } hablantes
    }

journal.window.speakers.segment.speakers = { $speakers_quantity ->
        [one] de { $start_time } a { $end_time }, { $speakers } hablante
        [many] de { $start_time } a { $end_time }, { $speakers } de hablantes
       *[other] de { $start_time } a { $end_time }, { $speakers } hablantes
    }

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
        [one] de { $start_time } a { $end_time }, { $speakers } hablante, { $review_quantity ->
        [one] { $needs_review } por revisar
        [many] { $needs_review } por revisar
       *[other] { $needs_review } por revisar
    }
        [many] de { $start_time } a { $end_time }, { $speakers } de hablantes, { $review_quantity ->
        [one] { $needs_review } por revisar
        [many] { $needs_review } por revisar
       *[other] { $needs_review } por revisar
    }
       *[other] de { $start_time } a { $end_time }, { $speakers } hablantes, { $review_quantity ->
        [one] { $needs_review } por revisar
        [many] { $needs_review } por revisar
       *[other] { $needs_review } por revisar
    }
    }

journal.window.speakers.segment.visible.total =
    { $visible_quantity ->
        [one] { $visible } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
        [many] { $visible } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
       *[other] { $visible } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.speakers.segments.show.more =
    { $shown_quantity ->
        [one] cargar más segmentos ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
        [many] cargar más segmentos ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
       *[other] cargar más segmentos ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
    }

journal.window.speakers.sentences.visible.range =
    { $shown_quantity ->
        [one] oraciones ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
        [many] oraciones ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
       *[other] oraciones ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
    }

journal.window.speakers.status.text.no.name.yet = todavía no hay nombre

journal.window.speakers.status.text.no.transcript = (sin transcripción)

journal.window.speakers.status.text.not.yet.named = voz sin nombre

journal.window.speakers.status.text.play.from.here = reproducir desde aquí

journal.window.speakers.status.text.set.aside = apartado

journal.window.speakers.status.text.this.sample.isn.t.available = esta muestra no está disponible

journal.window.speakers.status.text.try.again = reintentar

journal.window.speakers.status.text.unverified.evidence = evidencia sin verificar

journal.window.speakers.text.loading.known.voices = cargando voces conocidas…

journal.window.speakers.text.loading.voice.quality = cargando la calidad de voz…

journal.window.speakers.text.loading.your.voice = cargando tu voz…

journal.window.speakers.tooltip.back.s = atrás 5 s

journal.window.speakers.tooltip.playback.speed = velocidad de reproducción

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = no se pudo cargar el audio. el archivo puede faltar o tener un formato que no se admite

journal.window.speakers.visible.text.couldn.t.load.this.audio = no se pudo cargar este audio

journal.window.speakers.visible.text.loading = cargando…

journal.window.speakers.visible.text.loading.new.voices = cargando voces sin nombre…

journal.window.speakers.visible.text.needs.review = necesita revisión

journal.window.speakers.visible.text.no.audio.file.available = no hay un archivo de audio disponible

journal.window.speakers.visible.text.no.sentences.match.this.filter = ninguna oración coincide con este filtro

journal.window.speakers.visible.text.not.yet.identified = todavía sin identificar

journal.window.speakers.visible.text.owner.voiceprint = Tu huella de voz

journal.window.speakers.visible.text.select.a.segment.from.the.list = elige un segmento de la lista para revisar las asignaciones de hablante

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = los hablantes todavía no están identificados. asigna algunas oraciones para mejorar el emparejamiento de voces.

journal.window.speakers.visible.text.unassigned = sin asignar

journal.window.speakers.visible.text.unknown.speaker = voz sin nombre

journal.window.speakers.voice.analysis.error = no se pudieron analizar los patrones de voz: { $detail }

journal.window.speakers.who.conversations = {
    $count_quantity ->
        [one] esta voz apareció en 1 conversación. ponerle nombre ayuda a tu diario a volver a reconocerla.
        [many] esta voz apareció en { $count } de conversaciones. ponerle nombre ayuda a tu diario a volver a reconocerla.
       *[other] esta voz apareció en { $count } conversaciones. ponerle nombre ayuda a tu diario a volver a reconocerla.
}

journal.window.speakers.who.create.named.person = agregar "{ $person_name }" como una persona nueva

journal.window.speakers.who.evidence.meeting.notes =
    { $count_quantity ->
        [one] en tus notas de reunión de ese día
        [many] en tus notas de reunión en { $count } de esos días
       *[other] en tus notas de reunión en { $count } de esos días
    }

journal.window.speakers.who.evidence.on.screen =
    { $count_quantity ->
        [one] en pantalla en 1 de estas conversaciones
        [many] en pantalla en { $count } de estas conversaciones
       *[other] en pantalla en { $count } de estas conversaciones
    }

journal.window.speakers.who.identify.confirm.first.name = sí, es { $first_name }

journal.window.speakers.who.identify.preview.existing.voice = tu diario ya tiene una voz de { $person_name }. esta se guardará como otra forma en que suena.

journal.window.speakers.who.identify.preview.heading = esta voz se identificará como { $person_name }

journal.window.speakers.who.identify.receipt.conversations = en todas las conversaciones con esta voz, ahora aparece { $person_name } como hablante.

journal.window.speakers.who.identify.receipt.heading = la voz de { $person_name } ya está en tu diario

journal.window.speakers.who.keep.separate.decline = no, es { $person_name }

journal.window.speakers.who.keep.separate.heading = ¿diferente de { $person_name }?

journal.window.speakers.who.keep.separate.reason = { $person_name } ya está en tu diario. si es otra persona, se quedará aparte y nunca se mezclará.

journal.window.speakers.who.preview.fact.count =
    { $statements_quantity ->
        [one] { $statements } frase en { $conversations_quantity ->
        [one] { $conversations } conversación
        [many] { $conversations } de conversaciones
       *[other] { $conversations } conversaciones
    }, todo en tu diario. puedes deshacer esto.
        [many] { $statements } de frases en { $conversations_quantity ->
        [one] { $conversations } conversación
        [many] { $conversations } de conversaciones
       *[other] { $conversations } conversaciones
    }, todo en tu diario. puedes deshacer esto.
       *[other] { $statements } frases en { $conversations_quantity ->
        [one] { $conversations } conversación
        [many] { $conversations } de conversaciones
       *[other] { $conversations } conversaciones
    }, todo en tu diario. puedes deshacer esto.
    }

journal.window.speakers.who.search.no.person = nadie en tu diario coincide con "{ $query }"

journal.window.speakers.who.undo.partial.count =
    { $restored_quantity ->
        [one] se deshizo parte del cambio de esta voz. se restauraron: { $restored }. { $skipped_quantity ->
        [one] { $skipped }
        [many] { $skipped }
       *[other] { $skipped }
    } sin cambios. vuelve a intentarlo.
        [many] se deshizo parte del cambio de esta voz. se restauraron: { $restored }. { $skipped_quantity ->
        [one] { $skipped }
        [many] { $skipped }
       *[other] { $skipped }
    } sin cambios. vuelve a intentarlo.
       *[other] se deshizo parte del cambio de esta voz. se restauraron: { $restored }. { $skipped_quantity ->
        [one] { $skipped }
        [many] { $skipped }
       *[other] { $skipped }
    } sin cambios. vuelve a intentarlo.
    }

journal.window.speakers.window.explanation.couldn.t.load.known.voices = no se pudieron cargar las voces conocidas

journal.window.speakers.window.explanation.couldn.t.load.more.segments = no se pudieron cargar más segmentos

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = no se pudieron cargar voces sin nombre ahora mismo.

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = no se pudo actualizar la revisión. se muestra el último estado conocido.

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = no se pudieron recargar los segmentos. se muestran los últimos segmentos cargados.

journal.window.speakers.window.explanation.look.for.new.voices = buscar voces sin nombre

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = la búsqueda de voces sin nombre espera hasta que termines con la voz por la que viniste.

journal.window.speakers.window.explanation.no.new.voices.are.waiting = no hay voces sin nombre en espera.

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = no hay voces sin nombre en espera. revisa de nuevo cuando quieras.

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = todavía no hay segmentos de hablante en este día

journal.window.speakers.window.explanation.no.speakers.discovered.today = no se encontraron hablantes en este día

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = todavía no se buscaron voces sin nombre.

journal.window.speakers.window.explanation.something.went.wrong.try.again = algo salió mal. vuelve a intentarlo

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = no se pudo cargar esa revisión de hablante.

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = este segmento no tiene audio

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = este segmento todavía no tiene oraciones con las que trabajar

journal.window.speakers.window.state.text.attribution.confirmed = hablante confirmado

journal.window.speakers.window.state.text.context.match = coincidencia de contexto

journal.window.speakers.window.state.text.just.now = justo ahora

journal.window.speakers.window.state.text.looking.for.new.voices = buscando voces sin nombre…

journal.window.speakers.window.state.text.only.speaker = único hablante

journal.window.speakers.window.state.text.setting.match = coincidencia de entorno

journal.window.speakers.window.state.text.voice.match = coincidencia de voz

journal.window.speakers.window.state.text.voice.profile.match = coincidencia del perfil de voz

journal.window.speakers.window.state.text.you.assigned = asignaste

journal.window.speakers.window.state.text.you.confirmed = confirmaste

journal.window.speakers.window.state.text.you.corrected = corregiste

journal.window.speakers.window.state.text.you.identified = identificaste

journal.window.time.duration.day.count =
    { $quantity ->
        [one] { $count } día
        [many] { $count } días
       *[other] { $count } días
    }

journal.window.time.duration.hour.count =
    { $quantity ->
        [one] { $count } hora
        [many] { $count } horas
       *[other] { $count } horas
    }

journal.window.time.duration.minute.count =
    { $quantity ->
        [one] { $count } minuto
        [many] { $count } minutos
       *[other] { $count } minutos
    }

journal.window.time.duration.month.count =
    { $quantity ->
        [one] { $count } mes
        [many] { $count } meses
       *[other] { $count } meses
    }

journal.window.time.duration.second.count =
    { $quantity ->
        [one] { $count } segundo
        [many] { $count } segundos
       *[other] { $count } segundos
    }

journal.window.time.duration.week.count =
    { $quantity ->
        [one] { $count } semana
        [many] { $count } semanas
       *[other] { $count } semanas
    }

journal.window.transcripts.preview.unavailable = no se pudo abrir este recuerdo. revisa el día para ver qué hay.

journal.window.transcripts.also.at.this.time = también a esta hora:

journal.window.transcripts.also.item = { $label }, { $span }

journal.window.transcripts.analysis.analyzing.audio = audio · analizando…

journal.window.transcripts.analysis.analyzing.image = fotos · analizando…

journal.window.transcripts.analysis.analyzing.other = { $modality } · analizando…

journal.window.transcripts.analysis.analyzing.screen = pantalla · analizando…

journal.window.transcripts.analysis.failed.audio = audio · falló el análisis

journal.window.transcripts.analysis.failed.image = fotos · falló el análisis

journal.window.transcripts.analysis.failed.other = { $modality } · falló el análisis

journal.window.transcripts.analysis.failed.screen = pantalla · falló el análisis

journal.window.transcripts.analysis.pending.audio = audio · análisis pendiente

journal.window.transcripts.analysis.pending.image = fotos · análisis pendiente

journal.window.transcripts.analysis.pending.other = { $modality } · análisis pendiente

journal.window.transcripts.analysis.pending.screen = pantalla · análisis pendiente

journal.window.transcripts.body.entries.held =
    { $entries_quantity ->
        [one] { $entries } entrada presente
        [many] { $entries } entradas presentes
       *[other] { $entries } entradas presentes
    }

journal.window.transcripts.body.entry.count =
    { $entries_quantity ->
        [one] { $entries } entrada
        [many] { $entries } entradas
       *[other] { $entries } entradas
    }

journal.window.transcripts.body.hour.with.data = { $hour } · { $summary }

journal.window.transcripts.body.hour.without.data = { $hour } · sin datos del cuerpo

journal.window.transcripts.body.hours.remaining =
    { $hours_quantity ->
        [one] y { $hours } hora más
        [many] y { $hours } horas más
       *[other] y { $hours } horas más
    }

journal.window.transcripts.body.panel.more.count =
    { $quantity ->
        [one] +{ $count } más en la sección cuerpo
        [many] +{ $count } más en la sección cuerpo
       *[other] +{ $count } más en la sección cuerpo
    }

journal.window.transcripts.body.sleep.count =
    { $sessions_quantity ->
        [one] 1 sesión de sueño
        [many] { $sessions } sesiones de sueño
       *[other] { $sessions } sesiones de sueño
    }

journal.window.transcripts.body.workout.count =
    { $workouts_quantity ->
        [one] 1 entrenamiento
        [many] { $workouts } entrenamientos
       *[other] { $workouts } entrenamientos
    }

journal.window.transcripts.consent.stretch.content.kinds = eso es { $content_kinds }.

journal.window.transcripts.consent.stretch.erase.range = esto borra todo lo que hay en tu diario desde { $start_time } hasta { $end_time }.

journal.window.transcripts.consent.stretch.journal.zone = las horas están en la zona horaria de tu diario, { $journal_zone }.

journal.window.transcripts.consent.stretch.move.range = esto mueve todo lo que hay en tu diario desde { $start_time } hasta { $end_time }.

journal.window.transcripts.consent.trash.copy.conversation.conversation = conversación

journal.window.transcripts.consent.trash.copy.messages.message = mensaje

journal.window.transcripts.consent.trash.copy.messages.messages = mensajes

journal.window.transcripts.consent.trash.import.erase.files.count = { $retained_files_quantity ->
        [one] es el último segmento de su importación, así que se borran con él { $retained_files } archivo que conservó y su registro en tu historial de importación.
        [many] es el último segmento de su importación, así que los { $retained_files } archivos que conservó y su registro en tu historial de importación se borran con él.
       *[other] es el último segmento de su importación, así que los { $retained_files } archivos que conservó y su registro en tu historial de importación se borran con él.
    }

journal.window.transcripts.consent.trash.import.erase.named = es el último segmento de { $import_name }, así que ese archivo y su registro en tu historial de importación se borran con él.

journal.window.transcripts.consent.trash.import.move.files.count = { $retained_files_quantity ->
        [one] es el último segmento de su importación, así que van a la papelera con él { $retained_files } archivo que conservó y su registro en tu historial de importación.
        [many] es el último segmento de su importación, así que los { $retained_files } archivos que conservó y su registro en tu historial de importación van a la papelera con él.
       *[other] es el último segmento de su importación, así que los { $retained_files } archivos que conservó y su registro en tu historial de importación van a la papelera con él.
    }

journal.window.transcripts.consent.trash.import.move.named = es el último segmento de { $import_name }, así que ese archivo y su registro en tu historial de importación van a la papelera con él.

journal.window.transcripts.consent.trash.import.pending.count =
    { $waiting_segments_quantity ->
        [one] también se borra con él { $waiting_segments } segmento más de la importación que está en la papelera.
        [many] también se borran con él { $waiting_segments } segmentos más de la importación que están en la papelera.
       *[other] también se borran con él { $waiting_segments } segmentos más de la importación que están en la papelera.
    }

journal.window.transcripts.consent.trash.import.set.erase.named = esto incluye el último de los segmentos de { $import_name }, así que ese archivo y su registro en tu historial de importación también se borran.

journal.window.transcripts.consent.trash.import.set.move.named = esto incluye el último de los segmentos de { $import_name }, así que ese archivo y su registro en tu historial de importación también van a la papelera.

journal.window.transcripts.consent.trash.import.set.pending.count =
    { $waiting_segments_quantity ->
        [one] también se borra { $waiting_segments } segmento más de esa importación que está en la papelera.
        [many] también se borran { $waiting_segments } segmentos más de esa importación que están en la papelera.
       *[other] también se borran { $waiting_segments } segmentos más de esa importación que están en la papelera.
    }

journal.window.transcripts.consent.trash.import.stay.named = { $import_name }, el archivo del que vino, sigue en tu diario, porque otros segmentos todavía vienen de él. para quitarlo, elimina la importación.

journal.window.transcripts.consent.trash.imports.set.erase.count = { $imports_quantity ->
        [one] esto incluye el último de los segmentos de { $imports } importación, así que los archivos que conservó y su registro en tu historial de importación también se borran.
        [many] esto incluye los últimos segmentos de { $imports } importaciones, así que los archivos que conservaron y sus registros en tu historial de importación también se borran.
       *[other] esto incluye los últimos segmentos de { $imports } importaciones, así que los archivos que conservaron y sus registros en tu historial de importación también se borran.
    }

journal.window.transcripts.consent.trash.imports.set.erase.without.files.count = { $imports_quantity ->
        [one] esto incluye el último de los segmentos de { $imports } importación, así que su registro en tu historial de importación también se borra.
        [many] esto incluye los últimos segmentos de { $imports } importaciones, así que sus registros en tu historial de importación también se borran.
       *[other] esto incluye los últimos segmentos de { $imports } importaciones, así que sus registros en tu historial de importación también se borran.
    }

journal.window.transcripts.consent.trash.imports.set.move.count = { $imports_quantity ->
        [one] esto incluye el último de los segmentos de { $imports } importación, así que los archivos que conservó y su registro en tu historial de importación también van a la papelera.
        [many] esto incluye los últimos segmentos de { $imports } importaciones, así que los archivos que conservaron y sus registros en tu historial de importación también van a la papelera.
       *[other] esto incluye los últimos segmentos de { $imports } importaciones, así que los archivos que conservaron y sus registros en tu historial de importación también van a la papelera.
    }

journal.window.transcripts.consent.trash.imports.set.move.without.files.count = { $imports_quantity ->
        [one] esto incluye el último de los segmentos de { $imports } importación, así que su registro en tu historial de importación también va a la papelera.
        [many] esto incluye los últimos segmentos de { $imports } importaciones, así que sus registros en tu historial de importación también van a la papelera.
       *[other] esto incluye los últimos segmentos de { $imports } importaciones, así que sus registros en tu historial de importación también van a la papelera.
    }

journal.window.transcripts.consent.trash.imports.set.pending.count =
    { $waiting_segments_quantity ->
        [one] también se borra { $waiting_segments } segmento más de esas importaciones que está en la papelera.
        [many] también se borran { $waiting_segments } segmentos más de esas importaciones que están en la papelera.
       *[other] también se borran { $waiting_segments } segmentos más de esas importaciones que están en la papelera.
    }

journal.window.transcripts.consent.trash.imports.stay.count = { $imports_quantity ->
    [one] los archivos que conservó { $imports } importación siguen en tu diario, porque otros segmentos todavía vienen de ella. para quitarlos, elimina la importación en la vista de importaciones.
    [many] los archivos que conservaron { $imports } de importaciones siguen en tu diario, porque otros segmentos todavía vienen de ellas. para quitar uno, elimina su importación en la vista de importaciones.
   *[other] los archivos que conservaron { $imports } importaciones siguen en tu diario, porque otros segmentos todavía vienen de ellas. para quitar uno, elimina su importación en la vista de importaciones.
}

journal.window.transcripts.consent.trash.imports.stay.named = { $import_name } sigue en tu diario, porque otros segmentos todavía vienen de él. para quitarlo, elimina su importación en la vista de importaciones.

journal.window.transcripts.consent.trash.media.size = tamaño actual del contenido multimedia sin procesar: { $media_size }

journal.window.transcripts.consent.trash.selection.erase.title =
    { $segments_quantity ->
        [one] ¿borrar { $segments } segmento ahora?
        [many] ¿borrar { $segments } segmentos ahora?
       *[other] ¿borrar { $segments } segmentos ahora?
    }

journal.window.transcripts.consent.trash.selection.more =
    { $segments_quantity ->
        [one] y { $segments } más
        [many] y { $segments } más
       *[other] y { $segments } más
    }

journal.window.transcripts.consent.trash.selection.move.title =
    { $segments_quantity ->
        [one] ¿eliminar { $segments } segmento?
        [many] ¿eliminar { $segments } segmentos?
       *[other] ¿eliminar { $segments } segmentos?
    }

journal.window.transcripts.conversation.reason.insufficient.evidence = el archivo de origen no indica si la conversación fue oral o escrita.

journal.window.transcripts.conversation.reason.origin.unknown = tu diario no puede saber de qué archivo vino.

journal.window.transcripts.conversation.reason.original.missing = el archivo del que vino no está en tu diario.

journal.window.transcripts.conversation.unresolved = tu diario no puede distinguir si esta conversación fue oral o escrita.

journal.window.transcripts.conversation.why = por qué

journal.window.transcripts.entries.quantity =
    { $items_quantity ->
        [one] entradas de transcripción, { $items } elemento
        [many] entradas de transcripción, { $items } elementos
       *[other] entradas de transcripción, { $items } elementos
    }

journal.window.transcripts.entries.show.remaining =
    { $remaining_quantity ->
        [one] mostrar el resto de este bloque ({ $remaining } más) →
        [many] mostrar el resto de este bloque ({ $remaining } más) →
       *[other] mostrar el resto de este bloque ({ $remaining } más) →
    }

journal.window.transcripts.entries.shown =
    { $shown_quantity ->
        [one] entradas de transcripción, { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } mostradas
        [many] entradas de transcripción, { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } mostradas
       *[other] entradas de transcripción, { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } mostradas
    }

journal.window.transcripts.entry.play.from.time = reproducir desde { $time }

journal.window.transcripts.entry.possible.name = (nombre posible: { $entity_name })

journal.window.transcripts.glow.audio.clip.at = clip de voz · { $time }
journal.window.transcripts.glow.audio.expired = el audio original no está disponible
journal.window.transcripts.glow.delete.erase.learning.note.both = borrar este glow también quita lo que le enseñó a tu diario sobre tu voz y tu rostro.
journal.window.transcripts.glow.delete.erase.learning.note.face = borrar este glow también quita lo que le enseñó a tu diario sobre tu rostro.
journal.window.transcripts.glow.delete.erase.learning.note.voice = borrar este glow también quita lo que le enseñó a tu diario sobre tu voz.
journal.window.transcripts.glow.delete.erase.title = borrar este glow ahora
journal.window.transcripts.glow.delete.learning.note.both = mover este glow a la papelera también quita lo que le enseñó a tu diario sobre tu voz y tu rostro. si lo restauras, todo vuelve.
journal.window.transcripts.glow.delete.learning.note.face = mover este glow a la papelera también quita lo que le enseñó a tu diario sobre tu rostro. si lo restauras, todo vuelve.
journal.window.transcripts.glow.delete.learning.note.voice = mover este glow a la papelera también quita lo que le enseñó a tu diario sobre tu voz. si lo restauras, todo vuelve.
journal.window.transcripts.glow.delete.part.frames = fotogramas de cámara
journal.window.transcripts.glow.delete.part.typed = palabras escritas
journal.window.transcripts.glow.delete.title = eliminar glow
journal.window.transcripts.glow.frame.empty = no se describieron detalles para este fotograma
journal.window.transcripts.glow.frame.failed = no se pudo describir este fotograma de cámara
journal.window.transcripts.glow.frame.front = cámara frontal

journal.window.transcripts.glow.frame.group = { $frames_quantity ->
        [one] { $lens } · 1 fotograma
        [many] { $lens } · { $frames } de fotogramas
       *[other] { $lens } · { $frames } fotogramas
    }

journal.window.transcripts.glow.frame.group.both = { $frames_quantity ->
        [one] cámaras frontal y trasera · 1 fotograma
        [many] cámaras frontal y trasera · { $frames } de fotogramas
       *[other] cámaras frontal y trasera · { $frames } fotogramas
    }

journal.window.transcripts.glow.frame.pending = fotograma de cámara todavía sin describir
journal.window.transcripts.glow.frame.rear = cámara trasera
journal.window.transcripts.glow.frame.viewer.label = visor de fotogramas de cámara

journal.window.transcripts.glow.frames.expired = { $frames_quantity ->
        [one] el fotograma de cámara original no está disponible
        [many] los fotogramas de cámara originales no están disponibles
       *[other] los fotogramas de cámara originales no están disponibles
    }

journal.window.transcripts.glow.heading = glow · { $device }
journal.window.transcripts.glow.label = glow
journal.window.transcripts.glow.speaker.you = tú
journal.window.transcripts.glow.tab.frames = fotogramas de cámara
journal.window.transcripts.glow.typed.label = escrito
journal.window.transcripts.glow.voice.empty = no se detectó voz en este clip
journal.window.transcripts.glow.voice.failed = no se pudo transcribir este clip
journal.window.transcripts.glow.voice.pending = clip de voz todavía sin transcribir

journal.window.transcripts.legend.failed = no se pudo procesar

journal.window.transcripts.link.label.open.in.map = abrir en el mapa
journal.window.transcripts.location.only.readings = { $readings_quantity ->
        [one] este segmento guarda solo ubicación: 1 lectura.
        [many] este segmento guarda solo ubicación: { $readings } lecturas.
       *[other] este segmento guarda solo ubicación: { $readings } lecturas.
    }

journal.window.transcripts.location.show.count = { $segments_quantity ->
        [one] mostrar 1 segmento de ubicación
        [many] mostrar { $segments } segmentos de ubicación
       *[other] mostrar { $segments } segmentos de ubicación
    }

journal.window.transcripts.media.frame.count =
    { $frames_quantity ->
        [one] 1 fotograma
        [many] { $frames } fotogramas
       *[other] { $frames } fotogramas
    }

journal.window.transcripts.media.frames.decoding =
    { $decoded_quantity ->
        [one] Decodificando fotogramas clave { $decoded }/{ $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } ({ $percent }%)…
        [many] Decodificando fotogramas clave { $decoded }/{ $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } ({ $percent }%)…
       *[other] Decodificando fotogramas clave { $decoded }/{ $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        } ({ $percent }%)…
    }

journal.window.transcripts.message.attached = adjunto: { $name }

journal.window.transcripts.message.cc.only = cc { $cc }

journal.window.transcripts.message.forwarded.from = reenviado de { $author }

journal.window.transcripts.message.forwarded.heading = mensaje reenviado

journal.window.transcripts.message.open.document = abrir el documento

journal.window.transcripts.message.possible.quote = posible cita

journal.window.transcripts.message.reply.to = en respuesta a { $author } · { $date }

journal.window.transcripts.message.reply.to.undated = en respuesta a { $author }

journal.window.transcripts.message.show.from.start = mostrar desde el inicio

journal.window.transcripts.message.to = para { $recipients }

journal.window.transcripts.message.to.cc = para { $recipients } · cc { $cc }

journal.window.transcripts.message.to.everyone = para todos

journal.window.transcripts.message.to.only = solo para { $recipient }

journal.window.transcripts.message.truncated = el resto de este mensaje no se conservó.

journal.window.transcripts.message.truncated.chars = { $chars_quantity ->
    [one] no se guardó el resto de este mensaje (se cortó { $chars } carácter).
    [many] no se guardó el resto de este mensaje (se cortaron { $chars } caracteres).
   *[other] no se guardó el resto de este mensaje (se cortaron { $chars } caracteres).
}

journal.window.transcripts.message.words.before =
    { $words_quantity ->
        [one] { $words } palabra antes de este pasaje
        [many] { $words } palabras antes de este pasaje
       *[other] { $words } palabras antes de este pasaje
    }

journal.window.transcripts.message.you = tú

journal.window.transcripts.raw.json.summary = { $json_label } sin procesar, { $summary }

journal.window.transcripts.segment.range.entries = { $entries_quantity ->
    [one] { $range } · { $entries } elemento
    [many] { $range } · { $entries } de elementos
   *[other] { $range } · { $entries } elementos
}

journal.window.transcripts.show.everything = todo

journal.window.transcripts.show.label = mostrar

journal.window.transcripts.show.left.out =
    { $conversations_quantity ->
        [one] { $conversations } conversación solo se muestra en { $everything_start }todo{ $everything_end }: tu diario no puede distinguir si fue hablada o escrita.
        [many] { $conversations } conversaciones solo se muestran en { $everything_start }todo{ $everything_end }: tu diario no puede distinguir si fueron habladas o escritas.
       *[other] { $conversations } conversaciones solo se muestran en { $everything_start }todo{ $everything_end }: tu diario no puede distinguir si fueron habladas o escritas.
    }

journal.window.transcripts.show.messages = mensajes

journal.window.transcripts.show.transcripts = transcripciones

journal.window.transcripts.signals.calendar.hidden.count =
    { $quantity ->
        [one] { $count } evento de calendario deduplicado más, oculto en esta vista compacta
        [many] { $count } eventos de calendario deduplicados más, ocultos en esta vista compacta
       *[other] { $count } eventos de calendario deduplicados más, ocultos en esta vista compacta
    }

journal.window.transcripts.signals.calendar.repeated = { $visits_quantity ->
        [one] { $range } · se vio { $visits } veces
        [many] { $range } · se vio { $visits } veces
       *[other] { $range } · se vio { $visits } veces
    }

journal.window.transcripts.speaker.chip.maybe.name = ¿tal vez { $speaker_name }?

journal.window.transcripts.speaker.chip.maybe.owner = ¿tal vez tú?

journal.window.transcripts.speaker.chip.probable.name = probablemente { $speaker_name }

journal.window.transcripts.speaker.chip.probable.owner = probablemente tú

journal.window.transcripts.speaker.chip.voice.number = voz { $voice_number }

journal.window.transcripts.speaker.line.only.help = tu respuesta es para esta línea, no para su voz. para enseñarle una voz a tu diario, o ordenar las voces que conoce, ve a { $link_start }hablantes{ $link_end }.

journal.window.transcripts.speaker.named.sentences =
    { $sentences_quantity ->
        [one] 1 oración ahora muestra este nombre
        [many] { $sentences } oraciones ahora muestran este nombre
       *[other] { $sentences } oraciones ahora muestran este nombre
    }

journal.window.transcripts.speaker.offer.action.counted = nombrar las { $count } como "{ $person_name }"

journal.window.transcripts.speaker.offer.action.one = nombrarla como "{ $person_name }"

journal.window.transcripts.speaker.offer.action.uncounted = nombrar las líneas que coinciden como "{ $person_name }"

journal.window.transcripts.speaker.offer.body.many.lines = { $recordings_quantity ->
    [one] hay { $lines_count } líneas más sin nombre en esta grabación que suenan como esta voz. asignarles un nombre no se puede deshacer y guarda esta voz para futuras grabaciones.
    [many] hay { $lines_count } líneas más sin nombre en { $recordings_count } grabaciones que suenan como esta voz. asignarles un nombre no se puede deshacer y guarda esta voz para futuras grabaciones.
   *[other] hay { $lines_count } líneas más sin nombre en { $recordings_count } grabaciones que suenan como esta voz. asignarles un nombre no se puede deshacer y guarda esta voz para futuras grabaciones.
}

journal.window.transcripts.speaker.offer.body.one.line = hay 1 línea más sin nombre que suena como esta voz. asignarle un nombre no se puede deshacer y guarda esta voz para futuras grabaciones.

journal.window.transcripts.speaker.offer.body.uncounted = hay otras líneas sin nombre en tu diario que suenan como esta voz. asignarles un nombre no se puede deshacer y guarda esta voz para futuras grabaciones.

journal.window.transcripts.speaker.offer.dismiss = solo esta línea

journal.window.transcripts.speaker.offer.fold.body = los textos de las actividades de hoy y de los últimos 7 días se actualizan para reflejar el cambio. los anteriores se quedan como están.

journal.window.transcripts.speaker.offer.fold.summary = qué pasa con los textos de las actividades

journal.window.transcripts.speaker.offer.title = se etiquetó esta línea como "{ $person_name }"

journal.window.transcripts.speaker.voice.named.receipt = { $quantity ->
    [one] se nombró 1 línea como "{ $person_name }" y se guardó esta voz. se están actualizando las actividades de los últimos 7 días.
    [many] se nombraron { $count } líneas como "{ $person_name }" y se guardó esta voz. se están actualizando las actividades de los últimos 7 días.
   *[other] se nombraron { $count } líneas como "{ $person_name }" y se guardó esta voz. se están actualizando las actividades de los últimos 7 días.
}

journal.window.transcripts.speaker.voice.only.action.counted = { $quantity ->
    [one] nombrar 1 línea
    [many] nombrar { $count } líneas
   *[other] nombrar { $count } líneas
}

journal.window.transcripts.speaker.voice.only.action.uncounted = nombrar las líneas que coinciden

journal.window.transcripts.speaker.voice.only.body.counted = { $recordings_quantity ->
    [one] no se puede deshacer. esta acción etiqueta { $lines_count } líneas sin nombre como "{ $person_name }" y guarda esta voz para futuras grabaciones.
    [many] no se puede deshacer. esta acción etiqueta { $lines_count } líneas sin nombre de { $recordings_count } grabaciones como "{ $person_name }" y guarda esta voz para futuras grabaciones.
   *[other] no se puede deshacer. esta acción etiqueta { $lines_count } líneas sin nombre de { $recordings_count } grabaciones como "{ $person_name }" y guarda esta voz para futuras grabaciones.
}

journal.window.transcripts.speaker.voice.only.body.one.line = no se puede deshacer. esta acción etiqueta 1 línea sin nombre como "{ $person_name }" y guarda esta voz para futuras grabaciones.

journal.window.transcripts.speaker.voice.only.body.uncounted = no se puede deshacer. esta acción etiqueta las líneas sin nombre que coinciden con esta voz como "{ $person_name }" y guarda esta voz para futuras grabaciones.

journal.window.transcripts.speaker.voice.only.cancel = cancelar

journal.window.transcripts.speaker.voice.only.title.counted = { $quantity ->
    [one] ¿nombrar 1 línea que coincide como "{ $person_name }"?
    [many] ¿nombrar las { $count } líneas que coinciden como "{ $person_name }"?
   *[other] ¿nombrar las { $count } líneas que coinciden como "{ $person_name }"?
}

journal.window.transcripts.speaker.voice.only.title.uncounted = ¿nombrar las líneas que coinciden como "{ $person_name }"?

journal.window.transcripts.stretch.delete.start.label = eliminar un tramo de tiempo a partir de { $day }

journal.window.transcripts.stretch.receipt.erase.range = se borró { $date_range } de tu diario

journal.window.transcripts.stretch.receipt.move.range = se movió { $date_range } a la papelera

journal.window.transcripts.stretch.receipt.recover.range = se recuperó { $date_range }

journal.window.transcripts.timeline.day.range = línea de tiempo del día ({ $start_time }–{ $end_time })

journal.window.transcripts.timeline.detail.range = línea de tiempo del detalle ({ $start_time }–{ $end_time })

journal.window.transcripts.timeline.duration.minute =
    { $quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }

journal.window.transcripts.timeline.segment.accessible = segmento { $details }

journal.window.transcripts.trash.receipt.erase.none.help =
    { $remaining_quantity ->
        [one] búscalo abajo o en la papelera.
        [many] búscalos abajo o en la papelera.
       *[other] búscalos abajo o en la papelera.
    }

journal.window.transcripts.trash.receipt.erase.partial.help =
    { $remaining_quantity ->
        [one] el otro no se borró. búscalo abajo o en la papelera.
        [many] los otros no se borraron. búscalos abajo o en la papelera.
       *[other] los otros no se borraron. búscalos abajo o en la papelera.
    }

journal.window.transcripts.trash.receipt.keep.remaining =
    { $remaining_quantity ->
        [one] { $remaining } sigue en tu diario, con una marca abajo.
        [many] { $remaining } siguen en tu diario, con una marca abajo.
       *[other] { $remaining } siguen en tu diario, con una marca abajo.
    }

journal.window.transcripts.trash.receipt.marked.remaining =
    { $remaining_quantity ->
        [one] no se pudo mover { $remaining } y sigue en tu diario, con una marca abajo.
        [many] no se pudieron mover { $remaining } y siguen en tu diario, con una marca abajo.
       *[other] no se pudieron mover { $remaining } y siguen en tu diario, con una marca abajo.
    }

journal.window.transcripts.trash.receipt.partial.erase =
    { $processed_quantity ->
        [one] se borró { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        }
        [many] se borraron { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        }
       *[other] se borraron { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        }
    }

journal.window.transcripts.trash.receipt.partial.move =
    { $processed_quantity ->
        [one] se movió { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        } a la papelera
        [many] se movieron { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        } a la papelera
       *[other] se movieron { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        } a la papelera
    }

journal.window.transcripts.trash.receipt.partial.recovery =
    { $processed_quantity ->
        [one] se recuperó { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        }
        [many] se recuperaron { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        }
       *[other] se recuperaron { $processed } de { $segments_quantity ->
            [one] { $segments }
            [many] { $segments }
           *[other] { $segments }
        }
    }

journal.window.transcripts.trash.receipt.recovery.partial.help =
    { $remaining_quantity ->
        [one] el otro sigue en la papelera. puedes volver a intentarlo desde ahí.
        [many] los otros siguen en la papelera. puedes volver a intentarlo desde ahí.
       *[other] los otros siguen en la papelera. puedes volver a intentarlo desde ahí.
    }

journal.window.transcripts.trash.receipt.segment.erase.failed = no se pudo borrar ese segmento

journal.window.transcripts.trash.receipt.segment.erased = se borró un segmento de tu diario

journal.window.transcripts.trash.receipt.segment.recovered = segmento recuperado

journal.window.transcripts.trash.receipt.segment.recovery.failed = no se pudo recuperar ese segmento

journal.window.transcripts.trash.receipt.segments.erased =
    { $segments_quantity ->
        [one] se borró { $segments } segmento de tu diario
        [many] se borraron { $segments } segmentos de tu diario
       *[other] se borraron { $segments } segmentos de tu diario
    }

journal.window.transcripts.trash.receipt.segments.moved =
    { $segments_quantity ->
        [one] se movió { $segments } segmento a la papelera
        [many] se movieron { $segments } segmentos a la papelera
       *[other] se movieron { $segments } segmentos a la papelera
    }

journal.window.transcripts.trash.receipt.segments.recovered =
    { $segments_quantity ->
        [one] { $segments } segmento recuperado
        [many] { $segments } segmentos recuperados
       *[other] { $segments } segmentos recuperados
    }

journal.window.transcripts.trash.selection.count =
    { $segments_quantity ->
        [one] { $segments } seleccionado
        [many] { $segments } seleccionados
       *[other] { $segments } seleccionados
    }

journal.window.transcripts.trash.selection.range = { $start_time } – { $end_time }

journal.window.transcripts.warning.audio.source = { $detail } fuente: { $source_file }

journal.window.transcripts.warning.processing.count =
    { $warnings_quantity ->
        [one] 1 advertencia durante el procesamiento
        [many] { $warnings } advertencias durante el procesamiento
       *[other] { $warnings } advertencias durante el procesamiento
    }

journal.window.transcripts.accessible.label.current.time = hora actual

journal.window.transcripts.accessible.label.screenshot.viewer = visor de capturas de pantalla

journal.window.transcripts.accessible.name.body.context.events = eventos de contexto del cuerpo

journal.window.transcripts.accessible.name.close = cerrar

journal.window.transcripts.accessible.name.copy.stream.id = copiar el id del flujo

journal.window.transcripts.accessible.name.day.timeline = línea de tiempo del día

journal.window.transcripts.accessible.name.items = elementos

journal.window.transcripts.analysis.request.failed = no se pudo completar la solicitud de análisis

journal.window.transcripts.analysis.state.analyzing = analizando

journal.window.transcripts.analysis.state.pending = pendiente

journal.window.transcripts.analyzing.label.label.analyzing = analizando…

journal.window.transcripts.audio.warning.capture = el audio puede estar incompleto en este segmento.{ $slot1 }{ $stage }:{ $slot2 }{ $domain }{ $slot3 }({ $code })

journal.window.transcripts.audio.warning.history = hubo un problema al copiar el audio antes. la copia más reciente se completó.

journal.window.transcripts.audio.warning.incomplete = el audio puede estar incompleto en este segmento.

journal.window.transcripts.audio.warning.remix = el audio puede estar incompleto en este segmento.{ $slot1 }{ $stage }:{ $slot2 }{ $state }

journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking = en espera del razonamiento

journal.window.transcripts.body.context = contexto del cuerpo

journal.window.transcripts.body.full.day = día completo

journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body = ocultaste los datos del cuerpo de este día.

journal.window.transcripts.body.hour = hora

journal.window.transcripts.body.section.brief = resumen

journal.window.transcripts.body.section.events = eventos

journal.window.transcripts.body.section.sources = fuentes

journal.window.transcripts.btn.label.failed.label.try.again = reintentar

journal.window.transcripts.btn.label.pending.label.analyze.now = analizar ahora

journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and = transcribe el audio de este segmento y agrega las palabras a tu diario.

journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and = describe las fotos de este segmento y agrega las descripciones a tu diario.

journal.window.transcripts.btn.title.label.process.this.segment.and.add.the = procesa este segmento y agrega los resultados a tu diario.

journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and = describe la pantalla de este segmento y agrega las descripciones a tu diario.

journal.window.transcripts.button.label.close = cerrar

journal.window.transcripts.button.label.open.details = abrir detalles

journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device = todo lo que todavía esté llegando de un dispositivo

journal.window.transcripts.consent.stretch.copy.audio.audio = audio

journal.window.transcripts.consent.stretch.copy.body.body.data = datos del cuerpo

journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s = todo lo que venga de una importación que todavía está en curso

journal.window.transcripts.consent.stretch.copy.imported.things.you.imported = cosas que importaste

journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch = para mover esos datos, vuelve a eliminar este tramo cuando estén listos.

journal.window.transcripts.consent.stretch.copy.location.location = ubicación

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and = las entidades que cuidas y lo que tu diario escribió sobre ellas, que todavía pueden mencionarlo

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2 = las entidades que cuidas y lo que tu diario escribió sobre ellas, que no se borran y todavía pueden mencionarlo

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from = actividades, resúmenes y entidades hechos a partir de eso, que todavía pueden mencionarlo

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2 = actividades, resúmenes y entidades hechos a partir de eso, que no se borran y todavía pueden mencionarlo

journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it = las actividades derivadas pierden ya la referencia al tramo. sus textos diarios y semanales salen de la búsqueda. tu diario los reescribe con lo que queda y el razonamiento que elegiste. las entidades detectadas pierden la referencia y tus voces conocidas, las muestras de ese tramo.

journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that = recuerdos que tus agentes guardaron sobre ese momento

journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal = otras cosas en tu diario

journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working = cualquier cosa en la que tu diario todavía está trabajando

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now = todo sale de tu diario ahora y no se puede recuperar.

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2 = todo sale de tu diario ahora y espera en la papelera como una sola cosa. después se borra. puedes recuperarlo hasta entonces.

journal.window.transcripts.consent.stretch.copy.screen.screen = pantalla

journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal = se quedan en tu diario:

journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time = ¿eliminar un tramo de tiempo?

journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now = ¿borrar este tramo de tiempo ahora?

journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a = datos del cuerpo de todo el día, como la puntuación de sueño o de preparación, de un día que esto no cubre por completo

journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it = análisis guardado con esto

journal.window.transcripts.consent.trash.copy.audio.audio = audio

journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment = si es el último segmento de su importación, la importación, cualquier archivo que conservó y cualquiera de sus segmentos en la papelera se borran con él.

journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments = si estos incluyen los últimos segmentos de una importación, la importación, cualquier archivo que conservó y sus segmentos en la papelera se borran con ellos.

journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and = las entidades detectadas pierden esas referencias y tus voces conocidas, las muestras de esos segmentos. las entidades que cuidas no se borran, y lo que tu diario escribió sobre ellas aún puede mencionar esos segmentos.

journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own = esto borra los datos propios de cada segmento:

journal.window.transcripts.consent.trash.copy.erasenow.erase.now = borrar ahora

journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and = salen de tu diario ahora y no se pueden recuperar.

journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them = las actividades derivadas pierden ya la referencia a esos segmentos. sus textos diarios y semanales salen de la búsqueda. tu diario los reescribe con lo que queda y el razonamiento que elegiste.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and = las entidades detectadas pierden esa referencia y tus voces conocidas, las muestras de ese segmento. las entidades que cuidas se quedan, y lo que tu diario escribió sobre ellas aún puede mencionar el segmento.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2 = las entidades detectadas pierden esa referencia y tus voces conocidas, las muestras de ese segmento. las entidades que cuidas no se borran, y lo que tu diario escribió sobre ellas aún puede mencionar el segmento.

journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own = esto borra los datos propios del segmento:

journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own = esto mueve los datos propios del segmento:

journal.window.transcripts.consent.trash.copy.location.location = ubicación

journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay = los archivos que su importación conservó siguen en tu diario, porque otros segmentos todavía vienen de ellos. para quitarlos, elimina la importación.

journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in = también se borra 1 segmento más de esas importaciones que está en la papelera.

journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment = si es el último segmento de su importación, la importación y cualquier archivo que conservó van a la papelera con él.

journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments = si estos incluyen los últimos segmentos de una importación, la importación y cualquier archivo que conservó van a la papelera con ellos.

journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and = las entidades detectadas pierden esas referencias y tus voces conocidas, las muestras de esos segmentos. las entidades que cuidas se quedan, y lo que tu diario escribió sobre ellas aún puede mencionar esos segmentos.

journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own = esto mueve los datos propios de cada segmento:

journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and = salen de tu diario ahora y se quedan en la papelera. después se borran. puedes recuperar cada uno hasta entonces.

journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them = las actividades derivadas pierden ya la referencia a esos segmentos. sus textos diarios y semanales salen de la búsqueda. tu diario los reescribe con lo que queda y el razonamiento que elegiste.

journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash = mover a la papelera

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from = es el último segmento de su importación, así que su registro en tu historial de importación se borra con él.

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2 = es el último segmento de su importación, así que su registro en tu historial de importación va a la papelera con él.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from = es el último segmento de su importación, así que el archivo que conservó y su registro en tu historial de importación se borran con él.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2 = es el último segmento de su importación, así que el archivo que conservó y su registro en tu historial de importación van a la papelera con él.

journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in = el archivo que conservó 1 importación sigue en tu diario, porque otros segmentos todavía vienen de él. para quitarlo, elimina la importación en la vista de importaciones.

journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays = el archivo del que vino sigue en tu diario, porque otros segmentos todavía vienen de él. para quitarlo, elimina la importación.

journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in = el otro segmento de la importación que está en la papelera se borra junto con esto.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the = esto incluye el último de los segmentos de 1 importación, así que el archivo que conservó y su registro en tu historial de importación también se borran.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2 = esto incluye el último de los segmentos de 1 importación, y el archivo que conservó y su registro en tu historial de importación también van a la papelera.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the = esto incluye el último de los segmentos de 1 importación, así que su registro en tu historial de importación también se borra.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2 = esto incluye el último de los segmentos de 1 importación, así que su registro en tu historial de importación también va a la papelera.

journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in = también se borra 1 segmento más de esa importación que está en la papelera.

journal.window.transcripts.consent.trash.copy.openimport.open.the.import = abrir la importación

journal.window.transcripts.consent.trash.copy.photo.photo = foto

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and = sale de tu diario ahora y no se puede recuperar.

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = sale de tu diario ahora y se queda en la papelera. después se borra. puedes recuperarlo hasta entonces.

journal.window.transcripts.consent.trash.copy.screen.screen.frames = fotogramas de pantalla

journal.window.transcripts.consent.trash.copy.screenshot.screenshot = captura de pantalla

journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it = las actividades derivadas pierden ya la referencia al segmento. sus textos del día y la semana salen de la búsqueda. tu diario los reescribe con lo que queda y el razonamiento que elegiste.

journal.window.transcripts.consent.trash.copy.title.delete.segment = ¿eliminar el segmento?

journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now = ¿borrar este segmento ahora?

journal.window.transcripts.consent.trash.copy.transcript.transcript = transcripción

journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays = cualquier archivo que su importación conservó sigue en tu diario, porque otros segmentos todavía vienen de él. para quitarlo, elimina la importación.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from = es el último segmento de su importación, así que cualquier archivo que conservó y su registro en tu historial de importación se borran con él.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2 = es el último segmento de su importación, y cualquier archivo que conservó y su registro en tu historial de importación van a la papelera con él.

journal.window.transcripts.date.last.weekday = El{ $slot1 }{ $weekday } pasado

journal.window.transcripts.date.narrow.friday = V

journal.window.transcripts.date.narrow.monday = L

journal.window.transcripts.date.narrow.saturday = S

journal.window.transcripts.date.narrow.sunday = D

journal.window.transcripts.date.narrow.thursday = J

journal.window.transcripts.date.narrow.tuesday = M

journal.window.transcripts.date.narrow.wednesday = M

journal.window.transcripts.date.next.week = semana siguiente

journal.window.transcripts.date.previous.week = semana anterior

journal.window.transcripts.date.today = hoy

journal.window.transcripts.date.today.narrow = H

journal.window.transcripts.date.years = Años

journal.window.transcripts.date.yesterday = ayer

journal.window.transcripts.day.latest = lo último de { $device }, { $time }

journal.window.transcripts.day.load.error.status = no se pudieron cargar los datos del día:{ $slot1 }{ $status }

journal.window.transcripts.day.load.retry = Reintentar

journal.window.transcripts.disclosure.label.recent.raw.signal.rows = filas recientes de señal sin procesar

journal.window.transcripts.field.label.segments.in.this.range = segmentos en este rango

journal.window.transcripts.granola.copy.attendees.attendees = asistentes

journal.window.transcripts.granola.copy.calendar.calendar.event = evento del calendario

journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting = notas de { $slot1 } sobre esta reunión

journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this = { $slot1 } no tiene transcripción para esta reunión.

journal.window.transcripts.granola.copy.open.open.in.granola = abrir en { $slot1 }

journal.window.transcripts.granola.copy.privatenotes.your.notes = tus notas

journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker = como { $slot1 } etiquetó al hablante

journal.window.transcripts.granola.copy.summary.summary = resumen

journal.window.transcripts.kind.audio.and.screen = audio y pantalla

journal.window.transcripts.kind.audio.plus.screen = audio + pantalla

journal.window.transcripts.kind.desktop.activity = actividad de escritorio

journal.window.transcripts.kind.location = ubicación

journal.window.transcripts.kind.pages = páginas

journal.window.transcripts.kind.photos = fotos

journal.window.transcripts.link.label.open.full.body.day = abrir todos los datos del cuerpo del día

journal.window.transcripts.media.audio.duration = audio del segmento ·{ $slot1 }{ $duration }

journal.window.transcripts.media.audio.format.unsupported = Formato no compatible

journal.window.transcripts.media.audio.label = audio del segmento

journal.window.transcripts.media.original.audio = el audio original de este segmento

journal.window.transcripts.media.original.audio.waiting = el audio original de este segmento está en la papelera

journal.window.transcripts.media.original.screen = el material original de pantalla del segmento

journal.window.transcripts.media.original.screen.waiting = el contenido multimedia de pantalla original de este segmento está en la papelera

journal.window.transcripts.media.pending.duration = duración{ $slot1 }{ $value }

journal.window.transcripts.media.pending.raw.media = contenido multimedia sin procesar{ $slot1 }{ $value }

journal.window.transcripts.media.removal.import = la grabación no se conservó cuando la importaste

journal.window.transcripts.media.removal.offload = eliminaste{ $slot1 }{ $what }{ $slot2 }tras copiarse en tu copia de seguridad

journal.window.transcripts.media.removal.owner = eliminaste{ $slot1 }{ $what }

journal.window.transcripts.media.removal.owner.voice = tu diario eliminó{ $slot1 }{ $what }{ $slot2 }después de guardar tus palabras

journal.window.transcripts.media.removal.policy = eliminaste{ $slot1 }{ $what }{ $slot2 }tras marcarlo tus ajustes de retención

journal.window.transcripts.media.removal.unavailable = { $what }{ $slot1 }ya no está en tu diario

journal.window.transcripts.media.screen.activity = actividad de pantalla

journal.window.transcripts.media.screen.image = imagen de pantalla

journal.window.transcripts.media.size.audio = audio{ $slot1 }{ $size }

journal.window.transcripts.media.size.photo = foto{ $slot1 }{ $size }

journal.window.transcripts.media.size.screen = pantalla{ $slot1 }{ $size }

journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until = puedes recuperarlo ahí hasta que se borre.

journal.window.transcripts.media.trash.copy.link.open.trash = abrir la papelera

journal.window.transcripts.media.video.error.code = código{ $slot1 }{ $code }

journal.window.transcripts.notice.age.days = { $count } d

journal.window.transcripts.notice.age.hours = { $count } h

journal.window.transcripts.notice.age.minutes = { $count } min

journal.window.transcripts.option.label.choose.a.segment = elegir un segmento

journal.window.transcripts.owner.desc.no.observations.were.found.for.this = no se encontró contenido para este día

journal.window.transcripts.owner.desc.now.pick.a.block.in.the = ahora elige un bloque en la columna de detalle para leerlo

journal.window.transcripts.owner.desc.pick.part.of.the.day.on = elige una parte del día a la izquierda y luego un bloque en el detalle para leerlo.

journal.window.transcripts.owner.desc.reload.to.try.again = recarga para volver a intentarlo.

journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen = algo salió mal al decodificar los datos de pantalla. vuelve a elegir el segmento.

journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript = algo salió mal al cargar la transcripción. vuelve a elegir el segmento, o actualiza la página.

journal.window.transcripts.owner.desc.this.segment.has.no.audio.content = este segmento no tiene contenido de audio

journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra = este segmento no tiene telemetría importada de { $slot1 }

journal.window.transcripts.owner.desc.this.segment.has.no.page.content = este segmento no tiene contenido de página

journal.window.transcripts.owner.desc.this.segment.has.no.photos = este segmento no tiene fotos

journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations = este segmento no tiene contenido de pantalla recibido

journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content = este segmento no tiene contenido de transcripción

journal.window.transcripts.owner.desc.try.again.in.a.moment = vuelve a intentarlo en un momento

journal.window.transcripts.owner.heading.couldn.t.load.body.context = no se pudo cargar el contexto del cuerpo

journal.window.transcripts.owner.heading.couldn.t.load.screen.entries = no se pudieron cargar las entradas de pantalla

journal.window.transcripts.owner.heading.couldn.t.load.this.segment = no se pudo cargar este segmento

journal.window.transcripts.owner.heading.no.audio.entries = no hay entradas de audio

journal.window.transcripts.owner.heading.no.page.entries = no hay entradas de página

journal.window.transcripts.owner.heading.no.photos = no hay fotos

journal.window.transcripts.owner.heading.no.screen.entries = no hay entradas de pantalla

journal.window.transcripts.owner.heading.no.signal.context = no hay contexto de señal

journal.window.transcripts.owner.heading.no.transcript.entries = no hay entradas de transcripción

journal.window.transcripts.owner.heading.nothing.here = no hay nada aquí

journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded = no se pudieron cargar las transcripciones.

journal.window.transcripts.owner.heading.your.day.at.a.glance = tu día de un vistazo

journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id = no se pudo copiar el id del flujo

journal.window.transcripts.owner.status.or.action.stream.id.copied = id del flujo copiado

journal.window.transcripts.photo.copy.captionlabel.your.note = tu nota

journal.window.transcripts.photo.copy.descriptionlabel.generated.description = descripción generada

journal.window.transcripts.photo.copy.label.photo = foto

journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet = el razonamiento todavía no está configurado, así que esta foto no se ha descrito.

journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking = configurar el razonamiento

journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described = no se pudo describir esta foto. la foto sigue en tu diario.

journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at = sin fecha en la foto · colocada a la hora de la importación

journal.window.transcripts.photo.copy.viewerlabel.photo.viewer = visor de fotos

journal.window.transcripts.response.detail.day.not.found = No se encontró el día

journal.window.transcripts.response.detail.day.stream.and.segment.name.one = el día, el flujo y la clave identifican un segmento

journal.window.transcripts.response.detail.failed.to.create.analysis.marker.detail = No se pudo crear el marcador de análisis:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.failed.to.start.analysis.detail = No se pudo iniciar el análisis:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.file.not.found = No se encontró el archivo

journal.window.transcripts.response.detail.invalid.day.format = Formato de día no válido

journal.window.transcripts.response.detail.invalid.delete.body = Contenido de la solicitud de eliminación no válido

journal.window.transcripts.response.detail.invalid.month.format = Formato de mes no válido

journal.window.transcripts.response.detail.invalid.segment.in.the.set = Segmento no válido en el conjunto

journal.window.transcripts.response.detail.invalid.segment.key.format = Formato de clave de segmento no válido

journal.window.transcripts.response.detail.invalid.segment.path = Ruta de segmento no válida

journal.window.transcripts.response.detail.invalid.stream.format = Formato de flujo no válido

journal.window.transcripts.response.detail.invalid.stretch.body = Contenido de la solicitud del tramo no válido

journal.window.transcripts.response.detail.modality.must.be.audio.screen.or = la modalidad debe ser { $slot1 }

journal.window.transcripts.response.detail.raw.media.is.no.longer.available = El contenido multimedia sin procesar ya no está disponible

journal.window.transcripts.response.detail.saying.who.said.a.line.needs = solo quien posee el diario puede indicar quién dijo una línea

journal.window.transcripts.response.detail.segment.directory.not.found = No se encontró el directorio del segmento

journal.window.transcripts.response.detail.segment.modality.is.already.analyzed = La modalidad del segmento ya está analizada

journal.window.transcripts.response.detail.segment.not.found = No se encontró el segmento

journal.window.transcripts.response.detail.source.and.sentence.id.name.the = la fuente y { $slot1 } identifican la línea

journal.window.transcripts.response.detail.speaker.is.kind.owner.kind.person = el hablante es { $slot1 }, { $slot2 } o { $slot3 }

journal.window.transcripts.response.detail.the.delete.task.stopped = la tarea de eliminación se detuvo

journal.window.transcripts.response.detail.the.preview.task.stopped = la tarea de vista previa se detuvo

journal.window.transcripts.response.detail.the.stretch.holds.no.segment = no hay segmentos en ese tramo

journal.window.transcripts.response.detail.the.stretch.task.stopped = la tarea del tramo se detuvo

journal.window.transcripts.response.detail.unregistered.media.extension = Extensión de contenido multimedia no registrada

journal.window.transcripts.response.detail.workout.not.found = No se encontró el entrenamiento

journal.window.transcripts.response.error.analysis.couldn.t.run.because.the = no se pudo ejecutar el análisis: el contenido multimedia sin procesar ya no está disponible.

journal.window.transcripts.response.error.choose.days.or.less = elige 31 días o menos.

journal.window.transcripts.response.error.nothing.from.that.time.could.go = nada de ese momento pudo ir a la papelera.

journal.window.transcripts.response.error.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.transcripts.response.error.only.you.can.say.who.said = solo tú puedes decir quién dijo una línea.

journal.window.transcripts.response.error.reason.nothing.was.deleted = { $reason }. no se eliminó nada.

journal.window.transcripts.response.error.that.action.isn.t.available.in = esa acción no está disponible en el estado actual.

journal.window.transcripts.response.error.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.transcripts.response.error.that.delete.couldn.t.be.read = no se pudo leer la solicitud de eliminación. no se eliminó nada.

journal.window.transcripts.response.error.that.file.couldn.t.be.read = no se pudo leer ese archivo.

journal.window.transcripts.response.error.that.file.isn.t.available = ese archivo no está disponible.

journal.window.transcripts.response.error.that.month.couldn.t.be.used = no se pudo usar ese mes.

journal.window.transcripts.response.error.that.path.couldn.t.be.used = no se pudo usar esa ruta.

journal.window.transcripts.response.error.that.request.didn.t.finish = esa solicitud no terminó.

journal.window.transcripts.response.error.that.segment.or.stream.couldn.t = ese segmento o flujo no se pudo usar.

journal.window.transcripts.response.error.that.stretch.couldn.t.be.read = no se pudo leer el tramo de la solicitud. no se eliminó nada.

journal.window.transcripts.response.error.that.workout.isn.t.in.your = ese entrenamiento no está en tu diario.

journal.window.transcripts.response.error.the.end.has.to.be.after = el fin tiene que ser posterior al inicio.

journal.window.transcripts.response.error.who.said.that.line.couldn.t = no se pudo guardar quién dijo esa línea.

journal.window.transcripts.response.error.your.journal.couldn.t.finish.that = tu diario no pudo terminar esa eliminación. recarga para revisar.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that = tu diario no pudo mover eso a la papelera, así que no se eliminó nada.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that.variant2 = tu diario no pudo mover eso a la papelera.

journal.window.transcripts.response.error.your.journal.couldn.t.read.what = tu diario no pudo determinar qué se eliminaría.

journal.window.transcripts.response.set.member.failed = tu diario no pudo moverlo a la papelera.

journal.window.transcripts.response.set.member.held = { $reason }.

journal.window.transcripts.response.set.member.missing = ese segmento no está en tu diario.

journal.window.transcripts.screenshot.copy.j1.screenshot = captura de pantalla

journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn = el texto de esta captura de pantalla todavía no se puede buscar. las de hoy van primero y después las anteriores.

journal.window.transcripts.screenshot.copy.j4.screenshots = capturas de pantalla

journal.window.transcripts.screenshot.copy.j5.screenshot = captura de pantalla

journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking = configurar el razonamiento

journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet = falta configurar el razonamiento para que puedas buscar el texto de esta captura de pantalla.

journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn = no se pudo habilitar la búsqueda del texto de esta captura. la captura de pantalla sigue en tu diario.

journal.window.transcripts.section.heading.body.context = contexto del cuerpo

journal.window.transcripts.section.heading.location = ubicación

journal.window.transcripts.section.heading.transcripts = transcripciones

journal.window.transcripts.signals.no = no

journal.window.transcripts.signals.row.accuracy = precisión

journal.window.transcripts.signals.row.button = botón

journal.window.transcripts.signals.row.camera = cámara

journal.window.transcripts.signals.row.camera.resolution = resolución de la cámara

journal.window.transcripts.signals.row.charging = en carga

journal.window.transcripts.signals.row.latest = más reciente

journal.window.transcripts.signals.row.latitude = latitud

journal.window.transcripts.signals.row.level = nivel de carga

journal.window.transcripts.signals.row.longitude = longitud

journal.window.transcripts.signals.row.microphone = micrófono

journal.window.transcripts.signals.row.raw.rows = filas en bruto

journal.window.transcripts.signals.row.speaker = altavoz

journal.window.transcripts.signals.row.unique.events = eventos únicos

journal.window.transcripts.signals.row.updates = actualizaciones

journal.window.transcripts.signals.row.video.recording = grabación de video

journal.window.transcripts.signals.row.wifi = wifi

journal.window.transcripts.signals.section.calendar.snapshot = instantánea del calendario

journal.window.transcripts.signals.section.device.capabilities = capacidades del dispositivo

journal.window.transcripts.signals.section.glasses.battery = batería de los lentes

journal.window.transcripts.signals.section.location = ubicación

journal.window.transcripts.signals.yes = sí

journal.window.transcripts.speaker.copy.action.unavailable = cambio de hablante no disponible

journal.window.transcripts.speaker.copy.already.correct = ya definido

journal.window.transcripts.speaker.copy.assign.label = agregar hablante

journal.window.transcripts.speaker.copy.change.label = cambiar hablante

journal.window.transcripts.speaker.copy.confidence.high = confianza alta

journal.window.transcripts.speaker.copy.confidence.unknown = confianza no disponible

journal.window.transcripts.speaker.copy.correct.busy = los archivos de hablante están ocupados

journal.window.transcripts.speaker.copy.correct.retry = reintentar el cambio de hablante

journal.window.transcripts.speaker.copy.hedge.maybe = ¿tal vez { $slot1 }?

journal.window.transcripts.speaker.copy.hedge.probable = probablemente { $slot1 }

journal.window.transcripts.speaker.copy.line.changed = esta línea cambió desde que se mostró. vuelve a cargar para verla como está ahora.

journal.window.transcripts.speaker.copy.line.only = solo esta línea

journal.window.transcripts.speaker.copy.line.only.body = tu respuesta es para esta línea, no para su voz. para enseñarle una voz a tu diario, o ordenar las voces que conoce, ve a { $slot1 }.

journal.window.transcripts.speaker.copy.line.only.link = hablantes

journal.window.transcripts.speaker.copy.line.owner = tu diario todavía no sabe qué persona eres, así que no puede marcar las líneas como tuyas.

journal.window.transcripts.speaker.copy.line.person = no se puede elegir a esa persona. elige a alguien más, o a alguien que no conoces.

journal.window.transcripts.speaker.copy.line.refused = no se pudo guardar esa respuesta

journal.window.transcripts.speaker.copy.line.source = esta línea no admite una respuesta sobre quién la dijo

journal.window.transcripts.speaker.copy.line.unreadable = no se pueden leer tus respuestas anteriores sobre quién habló aquí, así que esta no se guardó

journal.window.transcripts.speaker.copy.margin.acoustic = voz muy parecida

journal.window.transcripts.speaker.copy.margin.owner = voz muy parecida a la tuya

journal.window.transcripts.speaker.copy.no.embedding = muestra de voz no disponible

journal.window.transcripts.speaker.copy.owner.identity.required = configura tu identidad antes de etiquetarte

journal.window.transcripts.speaker.copy.owner.name = tú

journal.window.transcripts.speaker.copy.owner.set = tu respuesta

journal.window.transcripts.speaker.copy.owner.too.close = esa voz se parece demasiado a la tuya para guardarla ahí

journal.window.transcripts.speaker.copy.owner.unknown.chip = alguien que no conoces

journal.window.transcripts.speaker.copy.picker.empty = todavía no hay personas en tu diario

journal.window.transcripts.speaker.copy.picker.guess = volver a la sugerencia de tu diario

journal.window.transcripts.speaker.copy.picker.no.results = no hay personas que coincidan

journal.window.transcripts.speaker.copy.picker.owner = yo

journal.window.transcripts.speaker.copy.picker.search.placeholder = buscar una persona

journal.window.transcripts.speaker.copy.picker.title = elegir hablante

journal.window.transcripts.speaker.copy.picker.unknown = alguien que no conozco

journal.window.transcripts.speaker.copy.propagation.dismiss = descartar

journal.window.transcripts.speaker.copy.someone.else = enseñar esta voz…

journal.window.transcripts.speaker.copy.unknown.chip = voz desconocida

journal.window.transcripts.speaker.copy.voice.assistive = una voz sin nombre dondequiera que aparezca este número

journal.window.transcripts.speaker.copy.voice.chip = voz { $slot1 }

journal.window.transcripts.speaker.copy.voice.named.assistive = coincide con una voz que nombraste

journal.window.transcripts.speaker.copy.voice.named.count = { $slot1 } oraciones ahora muestran este nombre

journal.window.transcripts.speaker.copy.voice.named.one = 1 oración ahora muestra este nombre

journal.window.transcripts.speaker.copy.voice.scope = dondequiera que aparezca esta voz

journal.window.transcripts.speaker.copy.voice.scope.note = no se puede deshacer

journal.window.transcripts.speaker.warning.ambiguous = la fuente de la etiqueta de hablante es ambigua para este segmento

journal.window.transcripts.speaker.warning.unavailable = las etiquetas de hablante no están disponibles para este segmento

journal.window.transcripts.speaker.warning.unreadable = no se pueden leer tus respuestas sobre quién habló, así que no se nombra a nadie en este segmento

journal.window.transcripts.status.text.hide.location.segments = ocultar segmentos de ubicación

journal.window.transcripts.status.text.raw.json = { $slot1 } en bruto

journal.window.transcripts.status.text.screen.image = imagen de pantalla

journal.window.transcripts.status.text.untitled.event = Evento sin título

journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after = el fin tiene que ser posterior al inicio.

journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time = eliminar un tramo de tiempo

journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal = revisando qué hay en tu diario de ese momento…

journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go = nada de ese momento puede ir a la papelera.

journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that = tu diario no tiene nada de ese momento.

journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in = no se pudo revisar qué hay en tu diario de ese momento.

journal.window.transcripts.stretch.copy.from.from = de

journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash = este segmento está en la papelera

journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal = volvió a tu diario.

journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the = todavía se está moviendo a la papelera. vuelve a intentarlo desde ahí cuando termine.

journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go = nada de ese momento pudo ir a la papelera.

journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an = una parte viene de una importación que está en la papelera. recupera esa primero.

journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be = una parte no se pudo mover y sigue en tu diario. vuelve a eliminar este tramo para mover el resto.

journal.window.transcripts.stretch.copy.retry.try.again = reintentar

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that = no se pudo recuperar eso

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet = no se pudo recuperar eso todavía

journal.window.transcripts.stretch.copy.title.nothing.was.moved = no se movió nada

journal.window.transcripts.stretch.copy.to.to = a

journal.window.transcripts.stretch.copy.toolong.choose.days.or.less = elige 31 días o menos.

journal.window.transcripts.tab.names = nombres

journal.window.transcripts.tab.screen.text = texto de pantalla

journal.window.transcripts.tab.signals = señales

journal.window.transcripts.tab.transcript = transcripción

journal.window.transcripts.text.loading.body.context = cargando contexto del cuerpo…

journal.window.transcripts.text.loading.screen.entries = cargando entradas de pantalla…

journal.window.transcripts.text.loading.segment = cargando segmento…

journal.window.transcripts.text.loading.this.day = cargando este día…

journal.window.transcripts.timeline.midnight = medianoche

journal.window.transcripts.timeline.segment.start = segmento{ $slot1 }{ $time }

journal.window.transcripts.tooltip.close.esc = cerrar (esc)

journal.window.transcripts.tooltip.delete.segment = eliminar segmento

journal.window.transcripts.tooltip.drag.to.adjust.end = arrastrar para ajustar el fin

journal.window.transcripts.tooltip.drag.to.adjust.start = arrastrar para ajustar el inicio

journal.window.transcripts.tooltip.next.frame.right.arrow = fotograma siguiente (flecha derecha)

journal.window.transcripts.tooltip.previous.frame.left.arrow = fotograma anterior (flecha izquierda)

journal.window.transcripts.trash.copy.back.back = atrás

journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or = esto ya se está moviendo o borrando. recarga en un minuto para revisar.

journal.window.transcripts.trash.copy.cancel.cancel = cancelar

journal.window.transcripts.trash.copy.delete.delete = eliminar

journal.window.transcripts.trash.copy.done.done = listo

journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it = esto no se borró porque todavía se está importando. vuelve a intentarlo cuando termine.

journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again = esto no se borró. vuelve a intentarlo.

journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it = esto no se movió porque todavía se está importando. vuelve a intentarlo cuando termine.

journal.window.transcripts.trash.copy.message.it.may.already.be.back.in = puede que ya haya vuelto a tu diario. recarga para revisar.

journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload = puede que ya se haya borrado. recarga para revisar.

journal.window.transcripts.trash.copy.message.it.may.already.be.in.the = puede que ya esté en la papelera. recarga para revisar.

journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal = volvió a tu diario.

journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you = está en la papelera. puedes volver a intentarlo desde ahí.

journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash = sigue en la papelera. puedes volver a intentarlo desde ahí.

journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal = sigue en tu diario.

journal.window.transcripts.trash.copy.message.they.may.already.be.back.in = puede que ya hayan vuelto a tu diario. recarga para revisar.

journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload = puede que ya se hayan borrado. recarga para revisar.

journal.window.transcripts.trash.copy.message.they.may.already.be.in.the = puede que ya estén en la papelera. recarga para revisar.

journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal = volvieron a tu diario.

journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash = siguen en la papelera. puedes volver a intentarlo desde ahí.

journal.window.transcripts.trash.copy.opentrash.open.trash = abrir la papelera

journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again = esto no se movió. vuelve a intentarlo.

journal.window.transcripts.trash.copy.recover.recover = recuperar

journal.window.transcripts.trash.copy.select.select = seleccionar

journal.window.transcripts.trash.copy.selectall.select.all = seleccionar todo

journal.window.transcripts.trash.copy.title.couldn.t.erase.those = no se pudieron borrar esos segmentos

journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the = no se pudo mover eso a la papelera

journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the = no se pudieron mover esos segmentos a la papelera

journal.window.transcripts.trash.copy.title.couldn.t.recover.those = no se pudieron recuperar esos segmentos

journal.window.transcripts.trash.copy.title.moved.to.the.trash = se movió a la papelera

journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer = tu diario no respondió

journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had = un intento anterior de copiar el audio tuvo un problema.

journal.window.transcripts.visible.text.analysis.errored.for.this.segment = el análisis falló en este segmento

journal.window.transcripts.visible.text.analysis.request.failed = no se pudo completar la solicitud de análisis

journal.window.transcripts.visible.text.audio = audio

journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this = el audio puede estar incompleto en este segmento.

journal.window.transcripts.visible.text.audio.variant2 = audio:

journal.window.transcripts.visible.text.body.context = contexto del cuerpo

journal.window.transcripts.visible.text.body.data.present = hay datos del cuerpo.

journal.window.transcripts.visible.text.day = día

journal.window.transcripts.visible.text.day.rhythm = ritmo del día

journal.window.transcripts.visible.text.detail = detalle

journal.window.transcripts.visible.text.import = importación

journal.window.transcripts.visible.text.loading.screen.entries = cargando entradas de pantalla…

journal.window.transcripts.visible.text.loading.this.day = cargando este día…

journal.window.transcripts.visible.text.location.for.this.day.couldn.t = no se pudo cargar la ubicación de este día.

journal.window.transcripts.visible.text.no.body.context.in.this.window = no hay contexto del cuerpo en esta ventana.

journal.window.transcripts.visible.text.nothing.in.this.range = no hay nada en este rango

journal.window.transcripts.visible.text.now = ahora

journal.window.transcripts.visible.text.pages = páginas:

journal.window.transcripts.visible.text.rendering.screen.entries = Mostrando entradas de pantalla…

journal.window.transcripts.visible.text.screen = pantalla

journal.window.transcripts.visible.text.screen.variant2 = pantalla:

journal.window.transcripts.visible.text.show.fewer.entries = mostrar menos entradas

journal.window.transcripts.visible.text.show.full.output = mostrar la salida completa

journal.window.transcripts.visible.text.show.less.output = mostrar menos salida

journal.window.transcripts.visible.text.sleep = sueño

journal.window.transcripts.visible.text.still.working = todavía en curso…

journal.window.transcripts.visible.text.transcripts = transcripciones

journal.window.transcripts.visible.text.warning.details.unavailable = detalles de la advertencia no disponibles

journal.window.transcripts.visible.text.workout = entrenamiento

journal.window.transcripts.visible.text.your.browser.does.not.support.audio = Tu navegador no admite audio.

journal.window.transcripts.warning.detail.label = advertencia

journal.window.transcripts.warning.file.unknown = archivo desconocido

journal.window.transcripts.warning.time.unknown = hora desconocida

journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this = el audio puede estar incompleto en este segmento.

journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day = contexto del cuerpo no disponible para este periodo del día.

journal.window.transcripts.window.explanation.body.data.present.for.this.day = hay datos del cuerpo para este día.

journal.window.transcripts.window.explanation.body.during.this.hour = datos del cuerpo durante esta hora

journal.window.transcripts.window.explanation.body.during.this.segment = datos del cuerpo durante este segmento

journal.window.transcripts.window.explanation.failed.to.fetch.ranges = No se pudieron obtener los rangos

journal.window.transcripts.window.explanation.no.compact.body.context.in.this = no hay contexto compacto del cuerpo en este periodo del día.

journal.window.transcripts.window.explanation.photos.and.button.presses = fotos y pulsaciones de botones

journal.window.transcripts.window.explanation.this.segment.holds.location.only = este segmento solo guarda la ubicación.

journal.window.notes.transcript.edited = editada

journal.window.notes.transcript.removed = ya no está en la bóveda

journal.window.notes.transcript.removed.folder = ya no está en la carpeta

journal.window.notes.transcript.removed.words =
    { $quantity ->
        [one] se quitó { $count } palabra.
        [many] se quitaron { $count } palabras.
       *[other] se quitaron { $count } palabras.
    }

journal.window.notes.transcript.renamed = renombrada (ruta anterior: { $path })

journal.window.notes.transcript.source = Fuente: { $path }

journal.window.speakers.owner.line.labels.error.segment.unavailable = el segmento no admite etiquetas que pongas en sus líneas: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = las vistas de transcripción del segmento no coinciden en una sola fuente de audio (etiquetas: { $labelled }, página de transcripción: { $transcript_page })

journal.window.speakers.owner.line.labels.error.wrong.source = las líneas de { $requested } no se pueden etiquetar; la fuente etiquetada del segmento es { $labelled }

journal.window.speakers.owner.line.labels.error.no.lines = no se indicó ninguna línea

journal.window.speakers.owner.line.labels.error.line.not.found = la línea { $sentence_id } no es una línea de { $audio_source }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = la línea { $sentence_id } de { $audio_source } está guardada con el id de oración { $stored }, no con su número de línea

journal.window.speakers.owner.line.labels.error.person.not.found = no se encontró a la persona { $id }

journal.window.speakers.owner.line.labels.error.person.hidden = la persona { $id } está oculta

journal.window.speakers.owner.line.labels.error.person.merged = { $id } se fusionó en { $successor }

journal.window.speakers.owner.line.labels.error.not.a.person = { $id } no es una persona

journal.window.speakers.owner.line.labels.error.owner.not.admitted = la identidad de propietario del diario no está establecida

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = no se pueden leer las entidades del diario: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = no se pueden leer las etiquetas que pusiste en las líneas del segmento: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = una fusión de entidades interrumpida está en espera de recuperación

journal.window.speakers.owner.line.labels.error.lock = las etiquetas que pusiste en las líneas están en uso: { $detail }

journal.window.speakers.owner.line.labels.error.write = no se pudieron escribir las etiquetas que pusiste en las líneas: { $detail }

journal.window.speakers.wipe.error.path = no se pudo resolver la ruta del artefacto: { $error }

journal.window.speakers.wipe.error.read = no se pudo leer el directorio de artefactos en { $path }: { $source }

journal.window.speakers.wipe.error.not.utf8 = no se puede leer un nombre de tu diario: { $path }

journal.window.speakers.error.change.not.found = no se encontró ese cambio de hablante.

journal.window.speakers.error.change.recoverable = ese cambio de hablante no terminó. vuelve a intentarlo en un momento.

journal.window.speakers.error.change.repair.required = ese cambio de hablante se detuvo a la mitad y todavía no puede terminar.

journal.window.speakers.error.change.conflict = ese cambio de hablante no puede ejecutarse ahora.

journal.window.speakers.error.change.one.way = nombrar una voz no se puede deshacer.

journal.window.speakers.error.wipe.busy = tu diario está ocupado con grabaciones ahora; vuelve a intentarlo en un momento.

journal.window.speakers.error.wipe.held = tus voces no se pudieron borrar ahora, así que no se borró nada.

journal.window.speakers.error.task.conflict = esa tarea de hablante ya está en ejecución con opciones distintas.

journal.window.speakers.error.task.not.found = no se encontró esa tarea de hablante.

journal.window.speakers.error.files.busy = los archivos de hablante están ocupados. vuelve a intentarlo en un momento.

journal.window.speakers.error.attribution.owner.identity.invalid = no se pudo cambiar esa atribución de hablante porque la identidad de propietario configurada necesita atención.

journal.window.speakers.error.owner.confirm.identity.invalid = no se pudo confirmar esa voz de propietario porque la identidad de propietario configurada necesita atención.

journal.window.speakers.error.owner.confirm.review.required = Confirma esta voz candidata en la página de hablantes del navegador.

journal.window.speakers.error.status.owner.identity.invalid = no se pudo cargar el estado del hablante porque la identidad de propietario configurada necesita atención.

journal.window.speakers.cli.owner.candidate.guidance = Confirma esta voz candidata si es la tuya.

journal.window.speakers.cli.suggest.empty = No se encontraron sugerencias de curaduría de hablantes.

journal.window.speakers.cli.suggest.candidate.pair = Par de candidatos de hablante: similitud { $similarity } ({ $source_intervals } frente a { $target_intervals } intervalos)

journal.window.speakers.cli.suggest.low.confidence = Revisión de confianza baja: { $day }/{ $segment_key } — { $medium } de { $total } etiquetas son de confianza media o están sin resolver

journal.window.speakers.discovery.owner.voice.unavailable = tu voz tiene que configurarse antes de que pueda empezar la búsqueda de voces sin nombre.

journal.window.speakers.discovery.invalid.embeddings = se omitieron algunas muestras de voz porque no se podían usar.

journal.window.speakers.discovery.owner.identity.invalid = no se pudo empezar la búsqueda de voces sin nombre porque tu identidad de propietario configurada necesita atención.

journal.window.speakers.discovery.labels.busy = no se pudieron actualizar las etiquetas de hablante porque hay otra actualización en curso.

journal.window.speakers.discovery.voiceprint.busy = no se pudo actualizar esa voz porque hay otra actualización en curso.

journal.window.speakers.discovery.voice.not.found = no se encontró esa voz. vuelve a cargar la página.

journal.window.speakers.discovery.voice.changed = esa voz cambió desde que se cargó esta página. vuelve a cargar la página.

journal.window.speakers.discovery.voice.owner.unavailable = primero configura tu voz para evitar que se le asigne el nombre de otra persona.

journal.window.speakers.discovery.voice.principal = tu propia voz se configura por separado, no aquí.

journal.window.speakers.media.error.invalid.path = no se pudo usar esa ruta.

journal.window.speakers.media.error.file.not.found = ese archivo no está disponible.

journal.window.speakers.cli.suggest.import.linkable =
    { $meetings_quantity ->
        [one] se puede enlazar: { $name } ({ $entity_id }), se menciona en { $meetings } reunión
              días: { $days }
        [many] se puede enlazar: { $name } ({ $entity_id }), se menciona en { $meetings } reuniones
              días: { $days }
       *[other] se puede enlazar: { $name } ({ $entity_id }), se menciona en { $meetings } reuniones
              días: { $days }
    }

journal.window.transcripts.message.assistant = Asistente

journal.window.transcripts.message.unknown = Desconocido

journal.window.health.vitals.status.accessible = estado: { $status }

journal.window.health.accessible.name.status.loading = estado: cargando

journal.window.health.accessible.name.status.summary.metrics = indicadores del resumen de estado

journal.window.health.heading.status.state.couldn.t.be.loaded = no se pudo cargar el estado

journal.window.health.visible.text.status = estado

journal.window.transcripts.damaged.headline = { $damaged_quantity ->
    [one] no se pudo leer 1 línea dañada
    [many] no se pudieron leer { $damaged } líneas dañadas
   *[other] no se pudieron leer { $damaged } líneas dañadas
}

journal.window.transcripts.damaged.body.kept = { $valid_quantity ->
    [one] tu diario conservó 1 línea válida. { $damaged_quantity ->
        [one] no se cargó la línea dañada.
        [many] no se cargaron las líneas dañadas.
       *[other] no se cargaron las líneas dañadas.
    }
    [many] tu diario conservó { $valid } líneas válidas. { $damaged_quantity ->
        [one] no se cargó la línea dañada.
        [many] no se cargaron las líneas dañadas.
       *[other] no se cargaron las líneas dañadas.
    }
   *[other] tu diario conservó { $valid } líneas válidas. { $damaged_quantity ->
        [one] no se cargó la línea dañada.
        [many] no se cargaron las líneas dañadas.
       *[other] no se cargaron las líneas dañadas.
    }
}

journal.window.transcripts.damaged.body.kept.tail = { $valid_quantity ->
    [one] tu diario conservó 1 línea válida. { $damaged_quantity ->
        [one] no se cargó la línea dañada al final.
        [many] no se cargaron las líneas dañadas al final.
       *[other] no se cargaron las líneas dañadas al final.
    }
    [many] tu diario conservó { $valid } líneas válidas. { $damaged_quantity ->
        [one] no se cargó la línea dañada al final.
        [many] no se cargaron las líneas dañadas al final.
       *[other] no se cargaron las líneas dañadas al final.
    }
   *[other] tu diario conservó { $valid } líneas válidas. { $damaged_quantity ->
        [one] no se cargó la línea dañada al final.
        [many] no se cargaron las líneas dañadas al final.
       *[other] no se cargaron las líneas dañadas al final.
    }
}

journal.window.transcripts.damaged.body.none = { $damaged_quantity ->
    [one] no se cargó la línea dañada.
    [many] no se cargaron las líneas dañadas.
   *[other] no se cargaron las líneas dañadas.
}

journal.window.transcripts.damaged.body.none.tail = { $damaged_quantity ->
    [one] no se cargó la línea dañada al final.
    [many] no se cargaron las líneas dañadas al final.
   *[other] no se cargaron las líneas dañadas al final.
}

journal.window.transcripts.damaged.set.aside.action = { $damaged_quantity ->
    [one] apartar la línea dañada
    [many] apartar las líneas dañadas
   *[other] apartar las líneas dañadas
}

journal.window.transcripts.damaged.set.aside.busy = apartando…

journal.window.transcripts.damaged.set.aside.confirm.title = { $damaged_quantity ->
    [one] ¿apartar 1 línea dañada?
    [many] ¿apartar { $damaged } líneas dañadas?
   *[other] ¿apartar { $damaged } líneas dañadas?
}

journal.window.transcripts.damaged.set.aside.confirm.body = { $damaged_quantity ->
    [one] tu diario moverá la línea dañada a un archivo aparte en la misma carpeta y conservará todas las líneas válidas. no se elimina nada.
    [many] tu diario moverá las líneas dañadas a un archivo aparte en la misma carpeta y conservará todas las líneas válidas. no se elimina nada.
   *[other] tu diario moverá las líneas dañadas a un archivo aparte en la misma carpeta y conservará todas las líneas válidas. no se elimina nada.
}

journal.window.transcripts.damaged.set.aside.confirm.action = apartar

journal.window.transcripts.damaged.set.aside.failed = no se pudo apartar. vuelve a intentarlo.

journal.window.transcripts.damaged.details.trigger = detalles técnicos

journal.window.transcripts.damaged.details.row = { $damaged_quantity ->
    [one] { $file } · 1 dañada · { $valid_quantity ->
        [one] se conservó 1 válida
        [many] se conservaron { $valid } válidas
       *[other] se conservaron { $valid } válidas
    }
    [many] { $file } · { $damaged } dañadas · { $valid_quantity ->
        [one] se conservó 1 válida
        [many] se conservaron { $valid } válidas
       *[other] se conservaron { $valid } válidas
    }
   *[other] { $file } · { $damaged } dañadas · { $valid_quantity ->
        [one] se conservó 1 válida
        [many] se conservaron { $valid } válidas
       *[other] se conservaron { $valid } válidas
    }
}

journal.window.transcripts.damaged.details.row.tail = { $damaged_quantity ->
    [one] { $file } · 1 dañada al final · { $valid_quantity ->
        [one] se conservó 1 válida
        [many] se conservaron { $valid } válidas
       *[other] se conservaron { $valid } válidas
    }
    [many] { $file } · { $damaged } dañadas al final · { $valid_quantity ->
        [one] se conservó 1 válida
        [many] se conservaron { $valid } válidas
       *[other] se conservaron { $valid } válidas
    }
   *[other] { $file } · { $damaged } dañadas al final · { $valid_quantity ->
        [one] se conservó 1 válida
        [many] se conservaron { $valid } válidas
       *[other] se conservaron { $valid } válidas
    }
}

journal.window.transcripts.analysis.state.empty.no.audio = grabación vacía · no se encontró audio

journal.window.transcripts.analysis.state.empty.no.frames = grabación de pantalla vacía · no se encontraron fotogramas

journal.window.transcripts.analysis.state.empty.no.speech = no se detectó voz

journal.window.transcripts.analysis.state.empty.screen = nada que describir

journal.window.transcripts.analysis.state.empty.image = no se encontraron detalles en la foto

journal.window.transcripts.analysis.state.empty.other = no se encontró nada

journal.window.transcripts.analysis.state.failed.final = no se pudo leer este archivo

journal.window.transcripts.analysis.state.failed.audio = no se pudo transcribir esta grabación

journal.window.transcripts.analysis.state.failed.screen = no se pudo describir esta grabación de pantalla

journal.window.transcripts.analysis.state.failed.other = no se pudo procesar este segmento

journal.window.transcripts.analysis.state.purged = original no disponible

journal.window.transcripts.state.empty.no.audio.desc = este archivo de audio no tiene sonido que se pueda reproducir. volver a intentarlo no funcionará.

journal.window.transcripts.state.empty.no.frames.desc = esta grabación de pantalla no tiene fotogramas que se puedan leer. volver a intentarlo no funcionará.

journal.window.transcripts.state.empty.no.speech.desc = tu diario revisó esta grabación y no encontró palabras habladas.

journal.window.transcripts.state.empty.screen.desc = tu diario revisó esta grabación de pantalla y no encontró nada que describir.

journal.window.transcripts.state.empty.image.desc = tu diario revisó esta foto y no encontró detalles que agregar.

journal.window.transcripts.state.empty.other.desc = tu diario revisó este segmento y no encontró nada que agregar.

journal.window.transcripts.state.failed.final.audio.desc = el archivo de audio está dañado. volver a intentarlo no funcionará.

journal.window.transcripts.state.failed.final.screen.desc = el archivo de la grabación de pantalla está dañado. volver a intentarlo no funcionará.

journal.window.transcripts.state.failed.final.other.desc = este archivo está dañado. volver a intentarlo no funcionará.

journal.window.transcripts.state.failed.final.no.audio.stream.desc = este archivo no tiene pista de audio. volver a intentarlo no funcionará.

journal.window.transcripts.state.failed.final.exhausted.desc = no se pudo procesar este segmento tras varios intentos.

journal.window.transcripts.state.action.move.to.trash = mover segmento a la papelera

journal.window.transcripts.state.action.open.backup = abrir estado de la copia de seguridad

journal.window.transcripts.media.removal.missing.unrecorded.audio = falta el audio original de este segmento y no hay registro de que se haya eliminado.

journal.window.transcripts.media.removal.missing.unrecorded.screen = falta la grabación de pantalla original de este segmento y no hay registro de que se haya eliminado.

journal.window.health.backlog.media.error = no se pudo revisar el contenido multimedia en espera en este momento.

journal.window.health.importer.open.import = abrir importaciones

journal.window.health.work.hold.open.transcripts = abrir en recuerdos

journal.window.health.backlog.search.prune.guarded = { $quantity ->
    [one] { $gone } de { $indexed } día indexado no está en tu diario en este momento y la búsqueda todavía conserva sus entradas.
    [many] { $gone } de { $indexed } días indexados no están en tu diario en este momento y la búsqueda todavía conserva sus entradas.
   *[other] { $gone } de { $indexed } días indexados no están en tu diario en este momento y la búsqueda todavía conserva sus entradas.
}

journal.window.health.backlog.search.prune.guarded.generic = la búsqueda todavía conserva entradas de días que no están en tu diario en este momento.

journal.window.health.backlog.search.edges.failed = no se pudieron terminar de actualizar las conexiones para la búsqueda tras varios intentos.

journal.window.health.backlog.search.review.integrity = revisar en integridad del diario

journal.window.health.glance.integrity.attention = { $quantity ->
    [one] 1 problema de integridad del diario requiere atención.
    [many] { $count } problemas de integridad del diario requieren atención.
   *[other] { $count } problemas de integridad del diario requieren atención.
}

journal.window.health.glance.integrity.incomplete = la última revisión de integridad del diario no terminó.

journal.window.health.glance.integrity.unavailable = no se pudo leer la última revisión de integridad del diario.

journal.window.health.glance.integrity.action = revisar integridad

journal.window.health.integrity.heading = integridad del diario

journal.window.health.integrity.loading = revisando la integridad del diario…

journal.window.health.integrity.badge.ok = ok

journal.window.health.integrity.badge.not.checked = todavía sin revisar

journal.window.health.integrity.badge.incomplete = incompleta

journal.window.health.integrity.badge.unavailable = no disponible

journal.window.health.integrity.badge.needs.attention = necesita atención

journal.window.health.integrity.badge.maintenance = mantenimiento

journal.window.health.integrity.action.check.now = revisar ahora

journal.window.health.integrity.action.run.check.now = ejecutar revisión ahora

journal.window.health.integrity.action.finish.check = terminar revisión

journal.window.health.integrity.action.check.from.start = revisar desde el principio

journal.window.health.integrity.action.checking = revisando…

journal.window.health.integrity.action.verify.originals = verificar archivos originales

journal.window.health.integrity.action.verifying.originals = verificando archivos originales…

journal.window.health.integrity.action.working = procesando…

journal.window.health.integrity.action.failed = no se pudo completar esa acción en este momento. vuelve a intentarlo.

journal.window.health.integrity.check.failed = no se pudo ejecutar la revisión de integridad en este momento. vuelve a intentarlo.

journal.window.health.integrity.verify.failed = no se pudieron verificar los archivos originales en este momento. vuelve a intentarlo.

journal.window.health.integrity.headline.ok.routine = los registros de tu diario parecen intactos.

journal.window.health.integrity.headline.ok.checksums.full = los registros de tu diario parecen intactos y los originales verificados coincidieron.

journal.window.health.integrity.headline.ok.checksums.partial = los registros de tu diario parecen intactos y los originales verificados coincidieron.

journal.window.health.integrity.headline.incomplete = la revisión de integridad no terminó.

journal.window.health.integrity.headline.not.checked = todavía no se hizo ninguna revisión de integridad.

journal.window.health.integrity.headline.unavailable = no se pudo leer la última revisión de integridad.

journal.window.health.integrity.headline.needs.attention = { $quantity ->
    [one] 1 problema de integridad requiere tu atención.
    [many] { $count } problemas de integridad requieren tu atención.
   *[other] { $count } problemas de integridad requieren tu atención.
}

journal.window.health.integrity.headline.needs.attention.incomplete = { $quantity ->
    [one] se encontró 1 problema de integridad hasta ahora. { $total_quantity ->
        [one] la revisión se detuvo tras revisar { $checked } de { $total } día.
        [many] la revisión se detuvo tras revisar { $checked } de { $total } días.
       *[other] la revisión se detuvo tras revisar { $checked } de { $total } días.
    }
    [many] se encontraron { $count } problemas de integridad hasta ahora. { $total_quantity ->
        [one] la revisión se detuvo tras revisar { $checked } de { $total } día.
        [many] la revisión se detuvo tras revisar { $checked } de { $total } días.
       *[other] la revisión se detuvo tras revisar { $checked } de { $total } días.
    }
   *[other] se encontraron { $count } problemas de integridad hasta ahora. { $total_quantity ->
        [one] la revisión se detuvo tras revisar { $checked } de { $total } día.
        [many] la revisión se detuvo tras revisar { $checked } de { $total } días.
       *[other] la revisión se detuvo tras revisar { $checked } de { $total } días.
    }
}

journal.window.health.integrity.headline.needs.attention.unreadable = { $quantity ->
    [one] se encontró 1 problema de integridad y { $unreadable_quantity ->
        [one] no se pudo leer 1 día.
        [many] no se pudieron leer { $unreadable } días.
       *[other] no se pudieron leer { $unreadable } días.
    }
    [many] se encontraron { $count } problemas de integridad y { $unreadable_quantity ->
        [one] no se pudo leer 1 día.
        [many] no se pudieron leer { $unreadable } días.
       *[other] no se pudieron leer { $unreadable } días.
    }
   *[other] se encontraron { $count } problemas de integridad y { $unreadable_quantity ->
        [one] no se pudo leer 1 día.
        [many] no se pudieron leer { $unreadable } días.
       *[other] no se pudieron leer { $unreadable } días.
    }
}

journal.window.health.integrity.headline.maintenance = { $quantity ->
    [one] 1 elemento de mantenimiento por revisar.
    [many] { $count } elementos de mantenimiento por revisar.
   *[other] { $count } elementos de mantenimiento por revisar.
}

journal.window.health.integrity.meta.checked.days = { $quantity ->
    [one] se revisó { $checked } de { $total } día · { $when }.
    [many] se revisaron { $checked } de { $total } días · { $when }.
   *[other] se revisaron { $checked } de { $total } días · { $when }.
}

journal.window.health.integrity.meta.checked.none = todavía no hay días para revisar · { $when }.

journal.window.health.integrity.meta.disk.live = la revisión actual del disco detectó poco espacio. todavía no hay un resultado de la revisión de integridad.

journal.window.health.integrity.meta.incomplete.budget = { $total_quantity ->
    [one] se revisó { $checked } de { $total } día antes de llegar al límite de tiempo. { $quantity ->
        [one] todavía falta revisar { $remaining } día.
        [many] todavía faltan por revisar { $remaining } días.
       *[other] todavía faltan por revisar { $remaining } días.
    }
    [many] se revisaron { $checked } de { $total } días antes de llegar al límite de tiempo. { $quantity ->
        [one] todavía falta revisar { $remaining } día.
        [many] todavía faltan por revisar { $remaining } días.
       *[other] todavía faltan por revisar { $remaining } días.
    }
   *[other] se revisaron { $checked } de { $total } días antes de llegar al límite de tiempo. { $quantity ->
        [one] todavía falta revisar { $remaining } día.
        [many] todavía faltan por revisar { $remaining } días.
       *[other] todavía faltan por revisar { $remaining } días.
    }
}

journal.window.health.integrity.meta.incomplete.unreadable = { $total_quantity ->
    [one] se revisó { $checked } de { $total } día. { $quantity ->
        [one] no se pudo leer { $unreadable } día por un error del disco o de permisos.
        [many] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
       *[other] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
    }
    [many] se revisaron { $checked } de { $total } días. { $quantity ->
        [one] no se pudo leer { $unreadable } día por un error del disco o de permisos.
        [many] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
       *[other] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
    }
   *[other] se revisaron { $checked } de { $total } días. { $quantity ->
        [one] no se pudo leer { $unreadable } día por un error del disco o de permisos.
        [many] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
       *[other] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
    }
}

journal.window.health.integrity.meta.incomplete.both = { $total_quantity ->
    [one] se revisó { $checked } de { $total } día antes de que se detuviera la revisión y { $quantity ->
        [one] no se pudo leer { $unreadable } día por un error del disco o de permisos.
        [many] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
       *[other] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
    }
    [many] se revisaron { $checked } de { $total } días antes de que se detuviera la revisión y { $quantity ->
        [one] no se pudo leer { $unreadable } día por un error del disco o de permisos.
        [many] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
       *[other] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
    }
   *[other] se revisaron { $checked } de { $total } días antes de que se detuviera la revisión y { $quantity ->
        [one] no se pudo leer { $unreadable } día por un error del disco o de permisos.
        [many] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
       *[other] no se pudieron leer { $unreadable } días por un error del disco o de permisos.
    }
}

journal.window.health.integrity.scope.routine = esta revisión lee la estructura de los registros, las referencias y si están presentes y tienen contenido los archivos originales esperados. no vuelve a revisar el contenido de los originales.

journal.window.health.integrity.scope.checksums.full = { $quantity ->
    [one] se verificó la suma de verificación guardada de 1 original conservado · { $when }.
    [many] se verificaron las sumas guardadas de { $verified } originales conservados · { $when }.
   *[other] se verificaron las sumas guardadas de { $verified } originales conservados · { $when }.
}

journal.window.health.integrity.scope.checksums.mismatches = { $total_quantity ->
    [one] { $verified } de { $total } original conservado coincidió con su suma de verificación guardada · { $when }.
    [many] { $verified } de { $total } originales conservados coincidieron con sus sumas de verificación guardadas · { $when }.
   *[other] { $verified } de { $total } originales conservados coincidieron con sus sumas de verificación guardadas · { $when }.
}

journal.window.health.integrity.scope.checksums.none = no hay originales conservados que verificar · { $when }.

journal.window.health.integrity.scope.checksums.partial = { $total_quantity ->
    [one] se verificó { $verified } de { $total } original conservado · { $when }. { $quantity ->
        [one] { $older } archivo anterior no tiene una suma de verificación guardada y no se verificó.
        [many] { $older } archivos anteriores no tienen sumas de verificación guardadas y no se verificaron.
       *[other] { $older } archivos anteriores no tienen sumas de verificación guardadas y no se verificaron.
    }
    [many] se verificaron { $verified } de { $total } originales conservados · { $when }. { $quantity ->
        [one] { $older } archivo anterior no tiene una suma de verificación guardada y no se verificó.
        [many] { $older } archivos anteriores no tienen sumas de verificación guardadas y no se verificaron.
       *[other] { $older } archivos anteriores no tienen sumas de verificación guardadas y no se verificaron.
    }
   *[other] se verificaron { $verified } de { $total } originales conservados · { $when }. { $quantity ->
        [one] { $older } archivo anterior no tiene una suma de verificación guardada y no se verificó.
        [many] { $older } archivos anteriores no tienen sumas de verificación guardadas y no se verificaron.
       *[other] { $older } archivos anteriores no tienen sumas de verificación guardadas y no se verificaron.
    }
}

journal.window.health.integrity.scope.checksums.incomplete = { $total_quantity ->
    [one] se verificó { $verified } de { $total } original conservado que se alcanzó antes de que se detuviera la revisión · { $when }. no se pudo terminar de verificar todos los originales conservados de una vez.
    [many] se verificaron { $verified } de { $total } originales conservados que se alcanzaron antes de que se detuviera la revisión · { $when }. no se pudo terminar de verificar todos los originales conservados de una vez.
   *[other] se verificaron { $verified } de { $total } originales conservados que se alcanzaron antes de que se detuviera la revisión · { $when }. no se pudo terminar de verificar todos los originales conservados de una vez.
}

journal.window.health.integrity.scope.not.checked = tu diario revisa sus registros una vez al día por su cuenta. también puedes ejecutar una revisión ahora.

journal.window.health.integrity.scope.unavailable = no se pudo abrir el registro guardado de la revisión, así que tu diario no puede confirmar en este momento si sus registros están intactos.

journal.window.health.integrity.scope.unreadable.guidance = revisa los permisos de la carpeta donde está tu diario y vuelve a ejecutar la revisión.

journal.window.health.integrity.coverage.trigger = qué abarca esta revisión

journal.window.health.integrity.coverage.body = revisa la configuración, los registros de entidades y facetas retiradas, las definiciones de las facetas, los archivos guardados de transcripciones y registros línea por línea, el estado del índice de búsqueda, los archivos recibidos que se apartaron, el espacio en el disco y si están presentes y tienen contenido los archivos originales esperados. usa "verificar archivos originales" para revisar las sumas de verificación guardadas en el disco.

journal.window.health.integrity.details.trigger = detalles

journal.window.health.integrity.link.open.day = abrir { $day }

journal.window.health.integrity.link.open.backup = abrir estado de la copia de seguridad

journal.window.health.integrity.link.open.storage = abrir configuración de almacenamiento

journal.window.health.integrity.link.open.facets = abrir configuración de facetas

journal.window.health.integrity.link.open.import = abrir importaciones

journal.window.health.integrity.finding.damaged.transcript.title = { $quantity ->
    [one] 1 línea dañada en un archivo de transcripción o registro guardado
    [many] { $count } líneas dañadas en un archivo de transcripción o registro guardado
   *[other] { $count } líneas dañadas en un archivo de transcripción o registro guardado
}

journal.window.health.integrity.finding.damaged.transcript.body.kept = { $valid_quantity ->
    [one] 1 línea legible sigue intacta.
    [many] { $valid } líneas legibles siguen intactas.
   *[other] { $valid } líneas legibles siguen intactas.
}

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail = { $valid_quantity ->
    [one] hay daños al final del archivo. 1 línea legible sigue intacta.
    [many] hay daños al final del archivo. { $valid } líneas legibles siguen intactas.
   *[other] hay daños al final del archivo. { $valid } líneas legibles siguen intactas.
}

journal.window.health.integrity.finding.damaged.transcript.body.none = no se encontraron líneas legibles en este archivo.

journal.window.health.integrity.finding.damaged.transcript.action = { $quantity ->
    [one] apartar la línea dañada
    [many] apartar las líneas dañadas
   *[other] apartar las líneas dañadas
}

journal.window.health.integrity.finding.damaged.transcript.confirm.title = { $quantity ->
    [one] ¿apartar 1 línea dañada?
    [many] ¿apartar { $count } líneas dañadas?
   *[other] ¿apartar { $count } líneas dañadas?
}

journal.window.health.integrity.finding.damaged.transcript.confirm.body = { $quantity ->
    [one] tu diario moverá la línea dañada a un archivo aparte en la misma carpeta y conservará todas las líneas válidas. no se elimina nada.
    [many] tu diario moverá las líneas dañadas a un archivo aparte en la misma carpeta y conservará todas las líneas válidas. no se elimina nada.
   *[other] tu diario moverá las líneas dañadas a un archivo aparte en la misma carpeta y conservará todas las líneas válidas. no se elimina nada.
}

journal.window.health.integrity.finding.damaged.transcript.confirm.action = apartar

journal.window.health.integrity.finding.damaged.transcript.done = { $quantity ->
    [one] se movió la línea dañada a un archivo aparte.
    [many] se movieron las líneas dañadas a un archivo aparte.
   *[other] se movieron las líneas dañadas a un archivo aparte.
}

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · { $damaged } dañadas · { $valid } válidas

journal.window.health.integrity.finding.missing.original.title = falta el archivo original y no hay registro de que se haya eliminado

journal.window.health.integrity.finding.missing.original.body = este archivo original no está en el disco y no se registró su eliminación. la transcripción o el texto que se haya guardado queda intacto.

journal.window.health.integrity.finding.missing.original.action = registrar como faltante

journal.window.health.integrity.finding.missing.original.confirm.title = ¿registrar este original como faltante?

journal.window.health.integrity.finding.missing.original.confirm.body = esto quita la alerta de esta entrada y registra que falta el archivo original en el disco. la transcripción o el texto que se haya guardado queda intacto y en almacenamiento el archivo sigue contando como faltante sin registro de eliminación.

journal.window.health.integrity.finding.missing.original.confirm.action = registrar como faltante

journal.window.health.integrity.finding.missing.original.done = se registró el original como faltante.

journal.window.health.integrity.older.missing.summary = { $quantity ->
        [one] a 1 entrada anterior le falta su archivo original de antes de que se registraran las eliminaciones.
        [many] a { $count } de entradas anteriores les faltan archivos originales de antes de que se registraran las eliminaciones.
       *[other] a { $count } entradas anteriores les faltan archivos originales de antes de que se registraran las eliminaciones.
    }

journal.window.health.integrity.older.missing.trigger = revisar lista de anteriores

journal.window.health.integrity.older.missing.bulk.action = registrar todos como faltantes

journal.window.health.integrity.older.missing.bulk.confirm.title = { $quantity ->
    [one] ¿registrar 1 original anterior como faltante?
    [many] ¿registrar los { $count } originales anteriores como faltantes?
   *[other] ¿registrar los { $count } originales anteriores como faltantes?
}

journal.window.health.integrity.older.missing.bulk.confirm.body = esto registra estos originales anteriores que faltan para que dejen de aparecer en esta lista. las transcripciones o textos que se hayan guardado quedan intactos y en almacenamiento los originales siguen contando como faltantes sin registro de eliminación.

journal.window.health.integrity.older.missing.one.confirm.body = esto registra este original anterior que falta para que deje de aparecer en esta lista. la transcripción o el texto que se haya guardado queda intacto y en almacenamiento el original sigue contando como faltante sin registro de eliminación.

journal.window.health.integrity.older.missing.bulk.done = se registraron los originales anteriores que faltaban.

journal.window.health.integrity.finding.zero.byte.title = archivo vacío

journal.window.health.integrity.finding.zero.byte.body = este archivo original tiene 0 bytes en el disco, así que no contiene nada que abrir. restaura una copia de seguridad si la tienes o mueve el archivo a la papelera. la transcripción o el texto que se haya guardado queda intacto.

journal.window.health.integrity.finding.zero.byte.body.stays = este archivo tiene 0 bytes en el disco, así que no contiene nada que abrir. no es uno de los originales que tu diario conserva para este segmento, así que no se puede mover a la papelera desde aquí. restaura una copia de seguridad si la tienes.

journal.window.health.integrity.finding.checksum.mismatch.title = el archivo original cambió en el disco

journal.window.health.integrity.finding.checksum.mismatch.body.segment = este archivo original ya no coincide con la suma de verificación que se guardó cuando llegó. restaura una copia de seguridad si la tienes o mueve el archivo modificado a la papelera. la transcripción o el texto que se haya guardado queda intacto.

journal.window.health.integrity.finding.checksum.mismatch.body.import = este archivo conservado de una importación ya no coincide con la suma de verificación que se guardó cuando llegó. restaura una copia de seguridad o vuelve a importar el archivo de origen.

journal.window.health.integrity.finding.trash.original.action = mover el archivo original a la papelera

journal.window.health.integrity.finding.trash.original.confirm.title = ¿mover el archivo original a la papelera?

journal.window.health.integrity.finding.trash.original.confirm.body = esto mueve { $file } a la papelera, donde puedes recuperarlo hasta la fecha en que se borre. la transcripción o el texto que se haya guardado queda intacto.

journal.window.health.integrity.finding.trash.original.confirm.action = mover a la papelera

journal.window.health.integrity.finding.trash.original.done = se movió el archivo original a la papelera.

journal.window.health.integrity.finding.trash.original.not.damaged = no se movió nada. tu diario volvió a revisar { $file } y no pudo confirmar que esté dañado.

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = no se movió nada. tu diario volvió a revisar { $file } y no pudo confirmar que esté dañado, así que ya no está en esta lista.

journal.window.health.integrity.finding.quarantined.ingest.title = archivo recibido apartado

journal.window.health.integrity.finding.quarantined.ingest.body = tu diario apartó este archivo recibido porque no pudo ubicarlo automáticamente. descarga una copia para revisarlo o muévelo a la papelera.

journal.window.health.integrity.finding.quarantined.ingest.download = descargar copia

journal.window.health.integrity.finding.quarantined.ingest.trash = mover a la papelera

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = ¿mover a la papelera el archivo que se apartó?

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = esto mueve { $file } a la papelera, donde puedes recuperarlo hasta la fecha en que se borre.

journal.window.health.integrity.finding.quarantined.ingest.done = se movió a la papelera el archivo que se apartó.

journal.window.health.integrity.finding.damaged.core.title = no se pudo leer un archivo de datos del diario

journal.window.health.integrity.finding.damaged.core.body.config = no se pudo leer correctamente el archivo principal de configuración de tu diario. restáuralo desde una copia de seguridad si tienes una.

journal.window.health.integrity.finding.damaged.core.body.entities.retired = no se pudo leer correctamente el registro de entidades fusionadas y eliminadas. restáuralo desde una copia de seguridad si tienes una.

journal.window.health.integrity.finding.damaged.core.body.facets.retired = no se pudo leer correctamente el registro de facetas fusionadas y renombradas. restáuralo desde una copia de seguridad si tienes una.

journal.window.health.integrity.finding.damaged.core.body.facet = no se pudo leer correctamente un archivo de definición de faceta. restáuralo desde una copia de seguridad o revisa las facetas en la configuración.

journal.window.health.integrity.finding.damaged.core.body.other = no se pudo leer correctamente un registro del diario. restáuralo desde una copia de seguridad si tienes una.

journal.window.health.integrity.finding.heal.recurrence.title = tu diario tuvo que repararse más de una vez esta semana

journal.window.health.integrity.finding.heal.recurrence.body = las reparaciones repetidas pueden indicar que falla la unidad donde está tu diario o que otro programa sincroniza la misma carpeta. revisa si hay errores en la unidad y verifica que la carpeta del diario no esté dentro de una carpeta que se sincroniza con la nube.

journal.window.health.integrity.finding.low.disk.title = queda poco espacio donde está tu diario

journal.window.health.integrity.finding.low.disk.body = { $free } libres ({ $used } % ocupado). las grabaciones nuevas y las actualizaciones de búsqueda pueden detenerse si se llena la unidad.

journal.window.health.integrity.finding.low.disk.body.short = las grabaciones nuevas y las actualizaciones de búsqueda pueden detenerse si se llena la unidad.

journal.window.health.integrity.finding.search.title.prune.guarded = la búsqueda todavía conserva entradas de días que se quitaron

journal.window.health.integrity.finding.search.body.prune.guarded = desaparecieron muchos días de golpe, así que la búsqueda conservó sus entradas por si se había desconectado una unidad. límpialas cuando tengas la certeza de que esos días se quitaron a propósito.

journal.window.health.integrity.finding.search.action.clear.removed = limpiar las entradas de búsqueda de días que se quitaron

journal.window.health.integrity.finding.search.title.edges.failed = no se pudo terminar de actualizar las conexiones para la búsqueda

journal.window.health.integrity.finding.search.body.edges.failed = la búsqueda de texto completo sigue funcionando, pero las actualizaciones de conexiones fallaron varias veces.

journal.window.health.integrity.finding.search.action.update = actualizar búsqueda ahora

journal.window.health.integrity.finding.search.title.newer.generation = una versión más reciente del diario escribió el índice de búsqueda

journal.window.health.integrity.finding.search.body.newer.generation = actualiza tu diario para que la búsqueda pueda seguir actualizando este índice.

journal.window.health.integrity.finding.search.title.repeated.rebuild = la búsqueda tuvo que rehacerse más de una vez esta semana

journal.window.health.integrity.finding.search.body.repeated.rebuild = las reconstrucciones repetidas pueden indicar que falla la unidad donde está tu diario o que otro programa sincroniza la misma carpeta. revisa si hay errores en la unidad y verifica que la carpeta del diario no esté dentro de una carpeta que se sincroniza con la nube.

journal.window.health.integrity.finding.search.title.check.overdue = la revisión diaria de búsqueda no ha terminado recientemente

journal.window.health.integrity.finding.search.body.check.overdue = actualiza la búsqueda para que incluya los cambios y las eliminaciones recientes.

journal.window.health.integrity.finding.search.title.rebuild = la búsqueda no pudo terminar de actualizarse

journal.window.health.integrity.finding.search.body.rebuild = reconstruye la búsqueda desde tu diario en segundo plano. la búsqueda estará incompleta hasta que termine y nada cambia en tu diario.

journal.window.health.integrity.finding.search.action.rebuild = reconstruir la búsqueda

journal.window.health.integrity.finding.search.queued = actualización de búsqueda en cola en segundo plano. puedes salir de esta vista.

journal.window.health.integrity.finding.search.running = ya hay una actualización de búsqueda en curso.

journal.window.health.integrity.finding.undeclared.facet.action.add = agregar a la configuración

journal.window.health.integrity.finding.undeclared.facet.action.trash = mover a la papelera

journal.window.health.integrity.finding.undeclared.facet.confirm.title = ¿mover "{ $facet }" a la papelera?

journal.window.health.integrity.finding.undeclared.facet.confirm.body = esto mueve la faceta "{ $facet }" y todo lo guardado dentro de ella a la papelera. tus transcripciones diarias y archivos originales quedan intactos, y puedes recuperar la faceta de la papelera hasta la fecha en que se borre.

journal.window.health.integrity.finding.undeclared.facet.added = se agregó "{ $facet }" a la configuración.

journal.window.health.integrity.finding.undeclared.facet.trashed = se movió "{ $facet }" a la papelera.

journal.window.health.work.backfill.heading = importaciones e historial anterior

journal.window.health.work.backfill.progress = { $quantity ->
    [one] { $done } de { $total } elemento listo. primero van los días recientes.
    [many] { $done } de { $total } elementos listos. primero van los días recientes.
   *[other] { $done } de { $total } elementos listos. primero van los días recientes.
}

journal.window.health.work.backfill.paused = { $quantity ->
    [one] en pausa en { $done } de { $total } elemento. el trabajo de los días recientes continúa.
    [many] en pausa en { $done } de { $total } elementos. el trabajo de los días recientes continúa.
   *[other] en pausa en { $done } de { $total } elementos. el trabajo de los días recientes continúa.
}

journal.window.health.work.backfill.paused.empty = en pausa. el trabajo de los días recientes continúa.

journal.window.health.work.backfill.pause = pausar

journal.window.health.work.backfill.resume = reanudar

journal.window.health.work.band.paused = en pausa

journal.window.transcripts.photo.copy.pending = todavía no se describió esta foto. primero van las fotos de hoy y después las anteriores.

journal.window.transcripts.consent.trash.photo.library.stays = nada cambia en tu fototeca. las fotos eliminadas no vuelven en una sincronización posterior.

journal.window.transcripts.folder.activity.heading = actividad de la carpeta

journal.window.transcripts.folder.verb.added = se agregó

journal.window.transcripts.folder.verb.edited = se editó

journal.window.transcripts.folder.verb.revised = se revisó

journal.window.transcripts.folder.verb.renamed = se cambió el nombre

journal.window.transcripts.folder.verb.removed = se quitó

journal.window.transcripts.folder.origin = de { $domain }

journal.window.transcripts.folder.details.only = solo detalles

journal.window.transcripts.folder.revision = revisión

journal.window.transcripts.folder.summary.one.content = 1 archivo · con contenido

journal.window.transcripts.folder.summary.one.details = 1 archivo · solo detalles

journal.window.transcripts.folder.summary.all.content = { $count } archivos · todos con contenido

journal.window.transcripts.folder.summary.all.details = { $count } archivos · solo detalles

journal.window.transcripts.folder.summary.mixed = { $count } archivos · { $content } con contenido · { $details } con solo detalles

journal.window.transcripts.folder.delete.part = actividad de la carpeta

journal.window.transcripts.folder.delete.reassurance = nada cambia en tu carpeta.

journal.window.transcripts.folder.rail.label = carpeta

journal.window.health.work.hold.backfill.consolidation.label = entidades del historial anterior

journal.window.health.work.hold.backfill.consolidation.failed = no se pudieron terminar algunas actualizaciones.

journal.window.health.work.hold.backfill.consolidation.unreadable = no se pudo leer el estado de actualización.

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }ver qué está en espera →{ $waiting_link_end }

journal.window.health.work.hold.see.what.went.wrong = ver qué falló →

journal.window.health.work.hold.allow.older.work = permitir trabajo anterior →

journal.window.health.work.hold.retry.all.open = { $quantity ->
        [one] reintentar { $count }
        [many] reintentar todos los { $count }
       *[other] reintentar todos los { $count }
    }

journal.window.health.work.hold.retry.all.body = { $quantity ->
        [one] se volverá a intentar { $count } elemento apartado. si sigue sin poder ejecutarse, quedará apartado.
        [many] se volverán a intentar { $count } de elementos apartados. los que sigan sin poder ejecutarse quedarán apartados.
       *[other] se volverán a intentar { $count } elementos apartados. los que sigan sin poder ejecutarse quedarán apartados.
    }

journal.window.health.work.hold.retry.all.charge = tu proveedor puede cobrar por cada elemento que se ejecute.

journal.window.health.work.hold.retry.all.confirm = { $quantity ->
        [one] reintentar { $count }
        [many] reintentar { $count }
       *[other] reintentar { $count }
    }

journal.window.health.work.hold.retry.all.cancel = mantenerlos apartados

journal.window.health.work.hold.retry.all.progress = { $quantity ->
        [one] revisando { $done } de { $total }…
        [many] revisando { $done } de { $total }…
       *[other] revisando { $done } de { $total }…
    }

journal.window.health.work.hold.retry.all.result = { $total_quantity ->
        [one] { $saved_quantity ->
            [one] se guardó { $saved } de { $total } para reintentar.
            [many] se guardaron { $saved } de { $total } para reintentar.
           *[other] se guardaron { $saved } de { $total } para reintentar.
        }
        [many] { $saved_quantity ->
            [one] se guardó { $saved } de { $total } para reintentar.
            [many] se guardaron { $saved } de { $total } para reintentar.
           *[other] se guardaron { $saved } de { $total } para reintentar.
        }
       *[other] { $saved_quantity ->
            [one] se guardó { $saved } de { $total } para reintentar.
            [many] se guardaron { $saved } de { $total } para reintentar.
           *[other] se guardaron { $saved } de { $total } para reintentar.
        }
    }

journal.window.health.work.backfill.wait.daily = algunos elementos esperan el texto del día correspondiente.

journal.window.health.work.backfill.wait.retry = tu diario volverá a intentar algunos elementos después de una breve espera.

journal.window.health.work.backfill.wait.model = elige un modelo en razonamiento para continuar procesando.

journal.window.health.work.backfill.wait.schedule = elige cuándo puede procesar elementos anteriores tu diario.

journal.window.health.work.backfill.wait.offhours = los elementos anteriores esperan al procesamiento fuera de horario.

journal.window.health.work.backfill.wait.battery = la computadora donde funciona tu diario está usando la batería, así que el procesamiento está en pausa.

journal.window.health.work.backfill.wait.restore = el procesamiento espera a que tu diario termine de restaurarse.

journal.window.health.work.backfill.wait.sleep = el procesamiento espera a que despierte la computadora donde funciona tu diario.

journal.window.health.work.backfill.wait.unreadable = tu diario no pudo leer su configuración de procesamiento.

journal.window.health.work.backfill.wait.email = tu diario revisa archivos de correos más antiguos cuando se sincroniza el correo.

journal.window.health.work.backfill.wait.emailaction = abre la fuente de correo para ver qué necesita tu atención.

journal.window.transcripts.speech.bound.language = idioma hablado: { $language }

journal.window.transcripts.speech.origin.override = cambiado para esta grabación

journal.window.transcripts.speech.wait.downloading.heading = esperando archivos de habla en { $language }

journal.window.transcripts.speech.wait.downloading.body = la computadora de tu diario está descargando archivos de habla en { $language } ({ $received } de { $total }). puedes reproducir tu grabación arriba y se transcribirá automáticamente cuando estén listos.

journal.window.transcripts.speech.wait.downloading.received.only = la computadora de tu diario está descargando archivos de habla en { $language } ({ $received } descargados). puedes reproducir tu grabación arriba y se transcribirá automáticamente cuando estén listos.

journal.window.transcripts.speech.wait.downloading.preparing = la computadora de tu diario está preparando archivos de habla en { $language }. puedes reproducir tu grabación arriba y se transcribirá automáticamente cuando estén listos.

journal.window.transcripts.speech.wait.verifying.heading = revisando archivos de habla en { $language }

journal.window.transcripts.speech.wait.verifying.body = la computadora de tu diario está verificando la descarga antes de transcribir esta grabación.

journal.window.transcripts.speech.wait.offline.heading = esperando para reintentar la descarga de { $language }

journal.window.transcripts.speech.wait.offline.body = la descarga de { $language } está en pausa porque la computadora de tu diario no pudo conectar con updates.solstone.app ({ $saved } guardados). volverá a intentarlo automáticamente.

journal.window.transcripts.speech.wait.offline.body.zero.saved = la descarga de { $language } está en pausa porque la computadora de tu diario no pudo conectar con updates.solstone.app. volverá a intentarlo automáticamente.

journal.window.transcripts.speech.wait.metered.heading = esperando una conexión sin uso medido

journal.window.transcripts.speech.wait.metered.body = la computadora de tu diario está en una conexión de uso medido, así que la descarga de { $language } está en pausa. empezará en una red sin uso medido, o puedes iniciarla en la configuración de transcripción.

journal.window.transcripts.speech.wait.manual.heading = esperando archivos de habla en { $language }

journal.window.transcripts.speech.wait.manual.body = las descargas automáticas de paquetes de habla están desactivadas para este diario. instala { $language } en la configuración de transcripción para transcribir esta grabación.

journal.window.transcripts.speech.wait.suppressed.heading = los archivos de habla en { $language } están desactivados para este diario

journal.window.transcripts.speech.wait.suppressed.body = { $language } se quitó o canceló para este diario. instálalo en la configuración de transcripción para transcribir esta grabación, o elige otro idioma para esta grabación más abajo.

journal.window.transcripts.speech.wait.low.disk.heading = no hay suficiente espacio en la computadora de tu diario

journal.window.transcripts.speech.wait.low.disk.body = necesita alrededor de { $required } libres para instalar los archivos de habla en { $language } ({ $free } libres en este momento). libera espacio en esa computadora y luego vuelve a intentarlo en la configuración de transcripción.

journal.window.transcripts.speech.wait.failed.heading = no se pudieron preparar los archivos de habla en { $language }

journal.window.transcripts.speech.wait.failed.body = algo detuvo la configuración de { $language } en la computadora de tu diario. abre la configuración de transcripción para volver a intentarlo.

journal.window.transcripts.speech.wait.hosted.unavailable.heading = el procesamiento confidencial no transcribe { $language }

journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local = esta grabación se queda en tu diario y no se envía fuera. para transcribir { $language } en la computadora de tu diario, desactiva "transcribir el audio en el servicio" en la vista de razonamiento.

journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local = el procesamiento confidencial no puede transcribir { $language }, así que esta grabación se queda en tu diario y no se envía fuera.

journal.window.transcripts.speech.wait.lane.disabled.heading = la transcripción de voz no está activa

journal.window.transcripts.speech.wait.lane.disabled.body = esta grabación se queda en tu diario. revisa la configuración de transcripción o la página de razonamiento para elegir cómo se transcribe el audio.

journal.window.transcripts.speech.wait.target.unsupported.heading = la computadora de tu diario no puede transcribir { $language } de forma local

journal.window.transcripts.speech.wait.target.unsupported.body = esta grabación se queda en tu diario. puedes elegir otro idioma para esta grabación más abajo o mover tu diario a una computadora compatible.

journal.window.transcripts.speech.wait.unsupported.language.heading = la transcripción en { $language } no está disponible

journal.window.transcripts.speech.wait.unsupported.language.body = esta grabación se queda en tu diario y no se envía fuera. puedes elegir otro idioma para esta grabación más abajo.

journal.window.transcripts.speech.wait.unknown.heading = no se pudieron revisar los archivos de habla en { $language }

journal.window.transcripts.speech.wait.unknown.body = el estado local de { $language } no se pudo leer en la computadora de tu diario en este momento. esta grabación se queda en tu diario hasta que se pueda revisar el estado.

journal.window.transcripts.speech.wait.missing.original.trash.heading = el audio original está en la papelera

journal.window.transcripts.speech.wait.missing.original.trash = el audio original de esta grabación está en la papelera. recupéralo de la papelera antes de poder transcribirla.

journal.window.transcripts.speech.wait.missing.original.purged.heading = el audio original no está disponible

journal.window.transcripts.speech.wait.missing.original.purged = el audio original no está disponible en tu diario, así que esta grabación no se puede transcribir.

journal.window.transcripts.speech.retarget.trigger = cambiar el idioma de esta grabación

journal.window.transcripts.speech.retarget.source.label = fuente de audio

journal.window.transcripts.speech.retarget.language.label = idioma de esta grabación

journal.window.transcripts.speech.retarget.scope = cambia solo esta grabación. el valor predeterminado de tu diario sigue siendo { $default_language }.

journal.window.transcripts.speech.retarget.scope.generic = cambia solo esta grabación. el valor predeterminado de tu diario no cambia.

journal.window.transcripts.speech.retarget.lane.local = la transcripción de audio está configurada en la computadora de tu diario. el audio original está disponible.

journal.window.transcripts.speech.retarget.lane.confidential = la transcripción de audio está configurada en el procesamiento confidencial. el audio original está disponible.

journal.window.transcripts.speech.retarget.lane.disabled = el audio original está disponible. la transcripción de voz no está activa en este momento, así que esta grabación esperará hasta que esté activa.

journal.window.transcripts.speech.retarget.size.note.model.only = si { $language } todavía no está instalado y las descargas automáticas están permitidas para { $language }, la computadora de tu diario descarga alrededor de { $model_size } de archivos del modelo más el auxiliar local de habla.

journal.window.transcripts.speech.retarget.size.note.total = si { $language } todavía no está instalado y las descargas automáticas están permitidas para { $language }, la computadora de tu diario descarga alrededor de { $total_size } de archivos de habla.

journal.window.transcripts.speech.retarget.submit = usar { $language } para esta grabación

journal.window.transcripts.speech.retarget.cancel = conservar { $current_language }

journal.window.transcripts.speech.retarget.saved = se actualizó esta grabación a { $language }. el valor predeterminado de tu diario no cambia.

journal.window.transcripts.speech.retarget.error.already.analyzed = esta grabación terminó de transcribirse antes de que llegara tu cambio, así que su transcripción quedó como estaba escrita.

journal.window.transcripts.speech.retarget.error.missing.original = el audio original ya no está disponible, así que esta grabación no se puede actualizar.

journal.window.transcripts.speech.retarget.error.changed = esta grabación cambió mientras la estabas editando. se actualizó con el estado más reciente.

journal.window.transcripts.speech.retarget.error.refresh.failed = no se pudo actualizar el estado más reciente de esta grabación. vuelve a intentarlo en un momento.

journal.window.transcripts.speech.provenance.summary = detalles de la transcripción

journal.window.transcripts.speech.provenance.language = idioma hablado: { $language }

journal.window.transcripts.speech.provenance.timing.token.starts = la reproducción salta al inicio de cada frase hablada.

journal.window.transcripts.speech.provenance.timing.word.bounds = la reproducción salta a cada frase hablada, con la sincronización palabra por palabra guardada.

journal.window.transcripts.speech.provenance.timing.segment = la reproducción salta al inicio de esta grabación.
journal.window.transcripts.speech.retarget.size.note.zero.extra = { $language } usa archivos de habla que ya están en la computadora de tu diario, sin descarga adicional.

journal.window.transcripts.speech.provenance.hindi.script.note = las palabras en inglés al hablar en { $language } aparecen en devanagari tal como suenan.

journal.window.speakers.known.listen = escuchar

journal.window.speakers.known.inactive = no se usa para reconocer voces

journal.window.speakers.known.close.player = cerrar reproductor

journal.window.speakers.known.all.samples = { $samples_quantity ->
    [one] { $samples } muestra
    [many] todas las { $samples } muestras
   *[other] todas las { $samples } muestras
}

journal.window.speakers.known.sample.counter = muestra { $current } de { $total }

journal.window.speakers.known.sample.counter.capped = muestra { $current } de { $shown } ({ $total } guardadas)

journal.window.speakers.known.sample.prev = anterior

journal.window.speakers.known.sample.next = siguiente

journal.window.speakers.known.not.them.remove = no es { $name }, quitar

journal.window.speakers.known.not.them.remove.unnamed = no es esta persona, quitar

journal.window.speakers.known.open.recording = abrir grabación

journal.window.speakers.known.samples.loading = cargando muestras de voz…

journal.window.speakers.known.samples.empty = no se encontraron muestras de voz guardadas.

journal.window.speakers.known.samples.error = no se pudieron cargar las muestras de voz.

journal.window.health.work.retry.wait = el razonamiento falló varias veces. tu diario está esperando unos minutos antes de volver a intentarlo.

journal.window.transcripts.moment.nav.label = elementos del mismo momento

journal.window.transcripts.moment.nav.position = { $current } de { $total }

journal.window.transcripts.moment.stack.accessible = { $summary }, { $details }

journal.window.transcripts.moment.stack.items = { $count_quantity ->
    [one] { $count } elemento
    [many] { $count } de elementos
   *[other] { $count } elementos
    }

journal.window.transcripts.moment.stack.photos = { $count_quantity ->
    [one] { $count } foto
    [many] { $count } de fotos
   *[other] { $count } fotos
    }

journal.window.transcripts.moment.stack.screenshots = { $count_quantity ->
    [one] { $count } captura de pantalla
    [many] { $count } de capturas de pantalla
   *[other] { $count } capturas de pantalla
    }

journal.window.transcripts.social.kind.post = publicación de Bluesky

journal.window.transcripts.social.kind.reply = respuesta de Bluesky

journal.window.transcripts.social.kind.quote = cita de Bluesky

journal.window.transcripts.social.kind.repost = republicado

journal.window.transcripts.social.kind.like = me gusta

journal.window.transcripts.social.kind.article = artículo de Standard.site

journal.window.transcripts.social.reposted.by = republicado por { $account }

journal.window.transcripts.social.liked.by = le gustó a { $account }

journal.window.transcripts.social.originally.by = originalmente de { $author }

journal.window.transcripts.social.published.by = publicado por { $account }

journal.window.transcripts.social.written.by = escrito por { $byline }

journal.window.transcripts.social.open.bluesky = abrir en Bluesky

journal.window.transcripts.social.open.original = abrir original

journal.window.transcripts.social.open.current = abrir publicación actual

journal.window.transcripts.social.open.article = abrir artículo original

journal.window.transcripts.social.open.parent = abrir publicación respondida en Bluesky

journal.window.transcripts.social.open.local = ver en tu diario

journal.window.transcripts.social.thread.heading = hilo ({ $count } publicaciones en tu diario)

journal.window.transcripts.social.parent.missing = en respuesta a una publicación que no está en tu diario

journal.window.transcripts.social.target.newer = hay una versión más reciente de esta publicación en tu diario; la versión original referenciada aquí no está disponible.

journal.window.transcripts.social.target.unavailable = la publicación referenciada no está en tu diario.

journal.window.transcripts.social.target.redacted = la publicación referenciada no se incluye en esta vista.

journal.window.transcripts.social.cw.note = aviso de contenido: { $labels }

journal.window.transcripts.social.cw.show = mostrar

journal.window.transcripts.social.cw.hide = ocultar

journal.window.transcripts.social.alt.prefix = texto alternativo: { $alt }

journal.window.transcripts.social.alt.none = sin texto alternativo

journal.window.transcripts.social.no.text = publicación sin texto

journal.window.transcripts.social.att.pending = el archivo adjunto todavía está llegando

journal.window.transcripts.social.att.missing = archivo adjunto no disponible en el servidor de la cuenta

journal.window.transcripts.social.att.unsupported = tipo de archivo adjunto no compatible

journal.window.transcripts.social.article.meta.only = solo el título y los detalles del artículo estaban en el registro público. no se incluyó el texto completo del artículo.

journal.window.transcripts.social.article.rich.unsupported = el texto de este artículo está en un formato que tu diario todavía no puede leer; solo se trajeron el título y los detalles.

journal.window.transcripts.social.edited = actualizado: { $when }

journal.window.transcripts.social.removed.upstream = después se quitó el original de tu cuenta; tu diario conservó esta copia.

journal.window.transcripts.social.unliked.upstream = después se quitó el me gusta en Bluesky; tu diario conservó este elemento.

journal.window.transcripts.social.unreposted.upstream = después se quitó la republicación en Bluesky; tu diario conservó este elemento.

journal.window.transcripts.social.filter.label = Bluesky y Atmosphere

journal.window.transcripts.social.filter.all = todo

journal.window.transcripts.social.filter.writing = solo lo escrito

journal.window.transcripts.social.filter.reactions = reacciones

journal.window.transcripts.social.trash.note = nada cambia en Bluesky ni en tu cuenta. los elementos quitados no vuelven en una sincronización posterior, ni siquiera después de borrarse.
journal.window.health.work.hold.summary.all = { $quantity ->
    [one] { $total } elemento en espera en tu diario.
    [many] { $total } de elementos en espera en tu diario.
   *[other] { $total } elementos en espera en tu diario.
}
journal.window.health.work.inspection.unreadable = { $quantity ->
    [one] { $checked } de { $total } día revisado ({ $range }). { $unreadable_quantity ->
        [one] no se pudo leer { $unreadable } elemento.
        [many] no se pudieron leer { $unreadable } de elementos.
       *[other] no se pudieron leer { $unreadable } elementos.
    }
    [many] { $checked } de { $total } de días revisados ({ $range }). { $unreadable_quantity ->
        [one] no se pudo leer { $unreadable } elemento.
        [many] no se pudieron leer { $unreadable } de elementos.
       *[other] no se pudieron leer { $unreadable } elementos.
    }
   *[other] { $checked } de { $total } días revisados ({ $range }). { $unreadable_quantity ->
        [one] no se pudo leer { $unreadable } elemento.
        [many] no se pudieron leer { $unreadable } de elementos.
       *[other] no se pudieron leer { $unreadable } elementos.
    }
}
journal.window.transcripts.browse.after = línea siguiente
journal.window.transcripts.browse.all = todas las fuentes
journal.window.transcripts.browse.at = hora: { $time }
journal.window.transcripts.browse.back = volver al día
journal.window.transcripts.browse.before = línea anterior
journal.window.transcripts.browse.body = cuerpo
journal.window.transcripts.browse.choose = elegir una hora
journal.window.transcripts.browse.close = cerrar
journal.window.transcripts.browse.compareerror = no se pudieron comparar estos días
journal.window.transcripts.browse.day = día completo
journal.window.transcripts.browse.earlier = ventana anterior
journal.window.transcripts.browse.entries = entradas
journal.window.transcripts.browse.filtered = nada de esta fuente aquí
journal.window.transcripts.browse.four = 4 horas
journal.window.transcripts.browse.future = siguiente ({ $time })
journal.window.transcripts.browse.gap = no hay entradas en esta ventana
journal.window.transcripts.browse.generated = descripción generada
journal.window.transcripts.browse.go = ir
journal.window.transcripts.browse.half = 30 minutos
journal.window.transcripts.browse.hour = 1 hora
journal.window.transcripts.browse.hours = horas
journal.window.transcripts.browse.later = ventana posterior
journal.window.transcripts.browse.line = línea de vista previa { $line } de { $total }
journal.window.transcripts.browse.list = lista
journal.window.transcripts.browse.loading = cargando vistas previas
journal.window.transcripts.browse.locationerror = la ubicación no se cargó
journal.window.transcripts.browse.minute = ir a un minuto
journal.window.transcripts.browse.missing = sin vista previa
journal.window.transcripts.browse.more = mostrar más
journal.window.transcripts.browse.nearby = otras entradas a esta hora
journal.window.transcripts.browse.next = entrada siguiente
journal.window.transcripts.browse.none = sin entradas
journal.window.transcripts.browse.overview = resumen del día
journal.window.transcripts.browse.past = anterior ({ $time })
journal.window.transcripts.browse.photos = fotos
journal.window.transcripts.browse.position = entrada { $current } de { $total }
journal.window.transcripts.browse.prev = entrada anterior
journal.window.transcripts.browse.previews = vistas previas
journal.window.transcripts.browse.previewserror = las vistas previas no se cargaron
journal.window.transcripts.browse.prompt = elige una entrada para leerla aquí.
journal.window.transcripts.browse.quarter = 15 minutos
journal.window.transcripts.browse.retry = reintentar
journal.window.transcripts.browse.screen = texto de pantalla
journal.window.transcripts.browse.sources = fuentes
journal.window.transcripts.browse.time = ir a una hora
journal.window.transcripts.browse.unknown = fuente desconocida
journal.window.transcripts.browse.untimed = sin hora registrada
journal.window.transcripts.browse.week = misma hora toda la semana
journal.window.transcripts.browse.window = ventana de tiempo
journal.window.transcripts.transaction.failed = tu diario no pudo resumir estas transacciones.
journal.window.transcripts.transaction.mixed = hora desconocida para algunas transacciones
journal.window.transcripts.transaction.retry = no se pudieron cargar estas transacciones. cierra y vuelve a abrir los detalles para reintentar.
journal.window.transcripts.transaction.rows = detalles de las transacciones
journal.window.transcripts.transaction.source = Lunch Money
journal.window.transcripts.transaction.summary = resumen generado
journal.window.transcripts.transaction.waiting = tu diario todavía no ha resumido estas transacciones.

journal.window.health.action.pause.backfill.save.failed = no se pudo guardar esa configuración en este momento.
journal.window.health.glance.device.security = la app de solstone en { $device } necesita una actualización de seguridad.
journal.window.health.glance.devices.inspect = inspeccionar dispositivo
journal.window.health.glance.devices.security = { $quantity ->
    [one] la app de solstone en 1 dispositivo necesita una actualización de seguridad: { $devices }.
    [many] la app de solstone en { $count } de dispositivos necesita una actualización de seguridad: { $devices }.
   *[other] la app de solstone en { $count } dispositivos necesita una actualización de seguridad: { $devices }.
}
journal.window.health.status.not.adding = sin agregar
journal.window.notifications.kind.security = seguridad
journal.window.transcripts.browse.entries.count = { $quantity ->
    [one] { $count } entrada
    [many] { $count } de entradas
   *[other] { $count } entradas
}
journal.window.transcripts.glow.delete.part.tapped = notas por toque
journal.window.transcripts.glow.tapped.label = por toque

journal.window.health.devices.recently.quiet = en silencio desde hace poco

journal.window.health.glance.work.retry = { $quantity ->
        [one] { $count } elemento apartado se puede volver a intentar.
        [many] { $count } de elementos apartados se pueden volver a intentar.
       *[other] { $count } elementos apartados se pueden volver a intentar.
    }

journal.window.health.integrity.facets.body = agregar una faceta la devuelve a tus vistas. mover una a la papelera también lleva todo lo guardado dentro de ella, y puedes recuperarla ahí hasta su fecha de borrado.

journal.window.health.integrity.facets.files = { $quantity ->
        [one] { $count } archivo
        [many] { $count } de archivos
       *[other] { $count } archivos
    }

journal.window.health.integrity.facets.newest = más reciente: { $day }

journal.window.health.integrity.facets.title = { $quantity ->
        [one] { $count } faceta en tu diario no está en tu configuración
        [many] { $count } de facetas en tu diario no están en tu configuración
       *[other] { $count } facetas en tu diario no están en tu configuración
    }

journal.window.health.label.view.set.aside = ver elementos apartados

journal.window.health.work.done = tu diario está al día con todo lo que hay desde { $day }.

journal.window.health.work.done.aside = tu diario está al día con todo lo que hay desde { $day }, excepto por los elementos apartados de abajo.

journal.window.health.work.hold.day.count = { $quantity ->
        [one] { $day }: { $count } paso no terminó.
        [many] { $day }: { $count } de pasos no terminaron.
       *[other] { $day }: { $count } pasos no terminaron.
    }

journal.window.health.work.hold.day.steps = { $quantity ->
        [one] { $day }: { $count } paso no terminó ({ $steps }).
        [many] { $day }: { $count } de pasos no terminaron ({ $steps }).
       *[other] { $day }: { $count } pasos no terminaron ({ $steps }).
    }

journal.window.health.work.hold.silent.files = { $quantity ->
        [one] { $day }: { $count } archivo no tiene pista de audio, así que volver a intentarlo no ayudará.
        [many] { $day }: { $count } de archivos no tienen pista de audio, así que volver a intentarlo no ayudará.
       *[other] { $day }: { $count } archivos no tienen pista de audio, así que volver a intentarlo no ayudará.
    }

journal.window.health.work.hold.unreadable.files = { $quantity ->
        [one] { $day }: { $count } archivo no se pudo leer, y volver a intentarlo no ayudará.
        [many] { $day }: { $count } de archivos no se pudieron leer, y volver a intentarlo no ayudará.
       *[other] { $day }: { $count } archivos no se pudieron leer, y volver a intentarlo no ayudará.
    }

journal.window.health.work.inspection.incomplete.days = { $quantity ->
        [one] { $checked } de { $total } día revisado ({ $range }).
        [many] { $checked } de { $total } de días revisados ({ $range }).
       *[other] { $checked } de { $total } días revisados ({ $range }).
    }

journal.window.health.work.unchecked.days = no se pudo completar la revisión de { $days }.

journal.window.health.work.unchecked.more = { $quantity ->
        [one] no se pudieron revisar { $days } y { $count } día más.
        [many] no se pudieron revisar { $days } y { $count } de días más.
       *[other] no se pudieron revisar { $days } y { $count } días más.
    }

journal.window.notifications.mark.all = { $count ->
    [one] marcar 1 como leída
    [many] marcar las { $count } como leídas
   *[other] marcar las { $count } como leídas
}

journal.window.notifications.notice.unread = no leída

journal.window.notifications.settled = no queda nada por hacer aquí.

journal.window.notifications.settled.day = no queda nada por hacer aquí. esto se resolvió el { $day }.

journal.window.notifications.unread.count = { $count ->
    [one] { $count } no leída
    [many] { $count } no leídas
   *[other] { $count } no leídas
    }

journal.window.speakers.day.discovery.more = { $count_quantity ->
        [one] mostrar { $count } más
        [many] mostrar { $count } más
       *[other] mostrar { $count } más
    }

journal.window.speakers.owner.reveal.evidence.standard = evidencia estándar

journal.window.speakers.owner.reveal.evidence.strong = evidencia sólida

journal.window.speakers.quality.details = detalles

journal.window.speakers.quality.segments.aside = { $count_quantity ->
        [one] { $count } segmento quedó apartado por ahora.
        [many] { $count } de segmentos quedaron apartados por ahora.
       *[other] { $count } segmentos quedaron apartados por ahora.
    }

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
        [one] { $count } segmento todavía no se revisó en busca de nombres.
        [many] { $count } de segmentos todavía no se revisaron en busca de nombres.
       *[other] { $count } segmentos todavía no se revisaron en busca de nombres.
    }

journal.window.speakers.quality.sentence.named = { $named_quantity ->
        [one] en { $days_quantity ->
            [one] el último { $days } día
            [many] los últimos { $days } de días
           *[other] los últimos { $days } días
        }, { $named } de { $total_quantity ->
            [one] { $total } línea
            [many] { $total } de líneas
           *[other] { $total } líneas
        } tiene nombre. no hay nombres sugeridos por revisar.
        [many] en { $days_quantity ->
            [one] el último { $days } día
            [many] los últimos { $days } de días
           *[other] los últimos { $days } días
        }, { $named } de { $total_quantity ->
            [one] { $total } línea
            [many] { $total } de líneas
           *[other] { $total } líneas
        } tienen nombre. no hay nombres sugeridos por revisar.
       *[other] en { $days_quantity ->
            [one] el último { $days } día
            [many] los últimos { $days } de días
           *[other] los últimos { $days } días
        }, { $named } de { $total_quantity ->
            [one] { $total } línea
            [many] { $total } de líneas
           *[other] { $total } líneas
        } tienen nombre. no hay nombres sugeridos por revisar.
    }

journal.window.speakers.quality.sentence.none = { $days_quantity ->
        [one] no hay líneas por nombrar en el último { $days } día.
        [many] no hay líneas por nombrar en los últimos { $days } de días.
       *[other] no hay líneas por nombrar en los últimos { $days } días.
    }

journal.window.speakers.quality.sentence.review = { $named_quantity ->
        [one] en { $days_quantity ->
            [one] el último { $days } día
            [many] los últimos { $days } de días
           *[other] los últimos { $days } días
        }, { $named } de { $total_quantity ->
            [one] { $total } línea
            [many] { $total } de líneas
           *[other] { $total } líneas
        } tiene nombre y { $review_quantity ->
            [one] { $review } necesita revisión
            [many] { $review } necesitan revisión
           *[other] { $review } necesitan revisión
        }.
        [many] en { $days_quantity ->
            [one] el último { $days } día
            [many] los últimos { $days } de días
           *[other] los últimos { $days } días
        }, { $named } de { $total_quantity ->
            [one] { $total } línea
            [many] { $total } de líneas
           *[other] { $total } líneas
        } tienen nombre y { $review_quantity ->
            [one] { $review } necesita revisión
            [many] { $review } necesitan revisión
           *[other] { $review } necesitan revisión
        }.
       *[other] en { $days_quantity ->
            [one] el último { $days } día
            [many] los últimos { $days } de días
           *[other] los últimos { $days } días
        }, { $named } de { $total_quantity ->
            [one] { $total } línea
            [many] { $total } de líneas
           *[other] { $total } líneas
        } tienen nombre y { $review_quantity ->
            [one] { $review } necesita revisión
            [many] { $review } necesitan revisión
           *[other] { $review } necesitan revisión
        }.
    }

journal.window.speakers.segment.lines.named = { $total_quantity ->
        [one] { $named } de { $total } línea con nombre
        [many] { $named } de { $total } de líneas con nombre
       *[other] { $named } de { $total } líneas con nombre
    }

journal.window.speakers.segment.times = { $start_time } – { $end_time }

journal.window.transcripts.desktop.active = computadora en uso

journal.window.transcripts.desktop.idle = computadora inactiva

journal.window.transcripts.desktop.locked = computadora bloqueada

journal.window.transcripts.desktop.terminal = terminal

journal.window.transcripts.desktop.unavailable = no se pudo leer parte de la actividad del escritorio

journal.window.transcripts.social.row.like = te gustó una publicación

journal.window.transcripts.social.row.like.author = te gustó una publicación de { $author }

journal.window.transcripts.social.row.repost = republicaste una publicación

journal.window.transcripts.social.row.repost.author = republicaste una publicación de { $author }

journal.window.health.device.capture.offline.adding = { $device } está agregando datos a tu diario.

journal.window.health.device.capture.offline.last.added = { $device } agregó datos a tu diario por última vez { $age }.

journal.window.health.disclosure.label.review.items.on.hold = revisar elementos apartados

journal.window.health.history.left.excluded = estos conteos omiten las importaciones, los elementos apartados y la última semana.

journal.window.health.history.left.outputs = { $quantity ->
    [one] falta { $count } resultado diario
    [many] faltan { $count } de resultados diarios
    *[other] faltan { $count } resultados diarios
    }

journal.window.health.history.left.segments = { $quantity ->
    [one] falta { $count } segmento
    [many] faltan { $count } de segmentos
    *[other] faltan { $count } segmentos
    }

journal.window.health.history.summary.current = días hasta { $through_day }: { $metrics }.

journal.window.health.history.summary.stale = en la última revisión, días hasta { $through_day }: { $metrics }.

journal.window.health.integrity.facets.activities = { $quantity ->
    [one] { $count } actividad
    [many] { $count } de actividades
    *[other] { $count } actividades
    }

journal.window.health.integrity.facets.leftover.body = { $quantity ->
    [one] tu diario creó esta carpeta cuando no pudo archivar una actividad en una de tus facetas. puedes dejarla como está. si la mueves a la papelera también se mueve todo lo que contiene, y puedes recuperarla ahí hasta su fecha de borrado.
    [many] tu diario creó estas carpetas cuando no pudo archivar una actividad en una de tus facetas. puedes dejarlas como están. si mueves una a la papelera también se mueve todo lo que contiene, y puedes recuperarla ahí hasta su fecha de borrado.
   *[other] tu diario creó estas carpetas cuando no pudo archivar una actividad en una de tus facetas. puedes dejarlas como están. si mueves una a la papelera también se mueve todo lo que contiene, y puedes recuperarla ahí hasta su fecha de borrado.
    }

journal.window.health.integrity.facets.leftover.confirm.body = esto mueve la carpeta "{ $facet }" y todo lo que contiene a la papelera. tus transcripciones diarias y archivos originales quedan intactos, y puedes recuperar la carpeta hasta su fecha de borrado.

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
    [one] la actividad ({ $count })
    [many] todas: { $count } de actividades
    *[other] todas: { $count } actividades
    }

journal.window.health.integrity.facets.leftover.move.changed = "{ $facet }" se cambió o se silenció, así que no se movió nada. vuelve a elegir una faceta.

journal.window.health.integrity.facets.leftover.move.confirm.action = mover a "{ $facet }"

journal.window.health.integrity.facets.leftover.move.confirm.body = la carpeta y sus demás archivos se quedan donde están. cualquier agente con permiso para leer "{ $facet }" podrá leer lo que muevas ahí. los agentes no obtienen ningún acceso nuevo a tus transcripciones. no podrás mover estas actividades a otra faceta después.

journal.window.health.integrity.facets.leftover.move.confirm.cancel = dejar como está

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
    [one] ¿mover { $count } actividad a "{ $facet }"?
    [many] ¿mover { $count } de actividades a "{ $facet }"?
    *[other] ¿mover { $count } actividades a "{ $facet }"?
    }

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
    [one] { $count } actividad se quedó en la carpeta, normalmente porque "{ $facet }" ya tiene una del mismo tipo y de la misma hora. puedes dejarla ahí.
    [many] { $count } de actividades se quedaron en la carpeta, normalmente porque "{ $facet }" ya tiene actividades del mismo tipo y de las mismas horas. puedes dejarlas ahí.
    *[other] { $count } actividades se quedaron en la carpeta, normalmente porque "{ $facet }" ya tiene actividades del mismo tipo y de las mismas horas. puedes dejarlas ahí.
    }

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
    [one] se movió { $count } actividad a "{ $facet }". la carpeta y sus demás archivos siguen aquí.
    [many] se movieron { $count } de actividades a "{ $facet }". la carpeta y sus demás archivos siguen aquí.
    *[other] se movieron { $count } actividades a "{ $facet }". la carpeta y sus demás archivos siguen aquí.
    }

journal.window.health.integrity.facets.leftover.move.facet.choose = elegir una faceta

journal.window.health.integrity.facets.leftover.move.facet.label = mover a

journal.window.health.integrity.facets.leftover.move.facet.missing = primero elige una faceta.

journal.window.health.integrity.facets.leftover.move.facet.none = ninguna de tus facetas puede recibir actividades. agrega o reactiva una en configuración.

journal.window.health.integrity.facets.leftover.move.gone = esta carpeta cambió después de la última revisión. revisa de nuevo para ver qué hay ahora.

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · oculta

journal.window.health.integrity.facets.leftover.move.load.failed = no se pudieron mostrar las actividades de esta carpeta. vuelve a intentarlo y, si sigue pasando, busca ayuda.

journal.window.health.integrity.facets.leftover.move.none.chosen = primero elige al menos una actividad.

journal.window.health.integrity.facets.leftover.move.none.left = no quedan actividades en esta carpeta.

journal.window.health.integrity.facets.leftover.move.open = mover actividades a una faceta

journal.window.health.integrity.facets.leftover.move.submit = mover actividades

journal.window.health.integrity.facets.leftover.move.unfinished = no se pudo terminar de mover las actividades y algunas podrían estar en ambos lugares. mueve de nuevo lo que falte a "{ $facet }". si sigue pasando, busca ayuda.

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
    [one] { $count } día en esta carpeta tiene un registro dañado, así que no se pueden mover sus actividades.
    [many] { $count } de días en esta carpeta tienen un registro dañado, así que no se pueden mover sus actividades.
    *[other] { $count } días en esta carpeta tienen un registro dañado, así que no se pueden mover sus actividades.
    }

journal.window.health.integrity.facets.leftover.name = carpeta "{ $folder }"

journal.window.health.integrity.facets.leftover.title = { $quantity ->
    [one] { $count } carpeta que creó tu diario
    [many] { $count } de carpetas que creó tu diario
   *[other] { $count } carpetas que creó tu diario
}

journal.window.health.search.checked.elapsed = { $quantity ->
    [one] última revisión hace { $count } hora
    [many] última revisión hace { $count } de horas
    *[other] última revisión hace { $count } horas
    }

journal.window.health.search.checked.recent = última revisión hace menos de una hora

journal.window.health.search.checked.removed = { $quantity ->
    [one] { $count } entrada quitada de la búsqueda
    [many] { $count } de entradas quitadas de la búsqueda
    *[other] { $count } entradas quitadas de la búsqueda
    }

journal.window.health.search.checked.updated = { $quantity ->
    [one] { $count } entrada actualizada en la búsqueda
    [many] { $count } de entradas actualizadas en la búsqueda
    *[other] { $count } entradas actualizadas en la búsqueda
    }

journal.window.health.work.hold.files.aside = { $quantity ->
    [one] no se puede procesar { $count } archivo, y volver a intentarlo no ayudará.
    [many] { $days_quantity ->
        [one] no se pueden procesar { $count } de archivos de { $days } día, y volver a intentarlo no ayudará.
        [many] no se pueden procesar { $count } de archivos de { $days } de días, y volver a intentarlo no ayudará.
       *[other] no se pueden procesar { $count } de archivos de { $days } días, y volver a intentarlo no ayudará.
    }
   *[other] { $days_quantity ->
        [one] no se pueden procesar { $count } archivos de { $days } día, y volver a intentarlo no ayudará.
        [many] no se pueden procesar { $count } archivos de { $days } de días, y volver a intentarlo no ayudará.
       *[other] no se pueden procesar { $count } archivos de { $days } días, y volver a intentarlo no ayudará.
    }
}

journal.window.health.work.hold.summary.aside = { $quantity ->
    [one] { $total } elemento apartado en tu diario.
    [many] { $total } de elementos apartados en tu diario.
    *[other] { $total } elementos apartados en tu diario.
    }

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
    [one] { $total } elemento apartado en tu diario · puedes reintentar { $retryable }.
    [many] { $total } de elementos apartados en tu diario · puedes reintentar { $retryable }.
    *[other] { $total } elementos apartados en tu diario · puedes reintentar { $retryable }.
    }

journal.window.speakers.who.voice.changed = la lista de voces cambió desde que abriste esta voz. búscala en "voces sin nombre".

journal.window.transcripts.browse.absent = no hay nada de esta fuente en este día

journal.window.transcripts.stretch.receipt.erase.when = { $when ->
    [today] se borra hoy a menos que lo recuperes.
    [tomorrow] se borra mañana a menos que lo recuperes.
   *[date] se borra el { $erase_day } a menos que lo recuperes.
    }

journal.window.transcripts.stretch.removed.erase.when = { $when ->
    [today] se borra hoy a menos que lo recuperes.
    [tomorrow] se borra mañana a menos que lo recuperes.
   *[date] se borra el { $erase_day } a menos que lo recuperes.
    }

journal.window.transcripts.stretch.removed.range.and.when = { $when ->
    [today] se movió con todo lo de { $date_range } y solo vuelve junto con todo eso. se borra hoy a menos que lo recuperes.
    [tomorrow] se movió con todo lo de { $date_range } y solo vuelve junto con todo eso. se borra mañana a menos que lo recuperes.
   *[date] se movió con todo lo de { $date_range } y solo vuelve junto con todo eso. se borra el { $erase_day } a menos que lo recuperes.
    }

journal.window.transcripts.terminal.empty = esta entrada de terminal no tiene texto.

journal.window.transcripts.trash.receipt.segment.erase.when = { $when ->
    [today] se borra hoy a menos que lo recuperes.
    [tomorrow] se borra mañana a menos que lo recuperes.
   *[date] se borra el { $erase_day } a menos que lo recuperes.
    }

journal.window.transcripts.trash.receipt.segments.erase.when = { $when ->
    [today] se borran hoy a menos que los recuperes.
    [tomorrow] se borran mañana a menos que los recuperes.
   *[date] se borran el { $erase_day } a menos que los recuperes.
    }

journal.window.health.integrity.facets.fold = { $quantity ->
    [one] { $count } carpeta de faceta sobrante
    [many] { $count } de carpetas de facetas sobrantes
   *[other] { $count } carpetas de facetas sobrantes
}

journal.window.health.integrity.facets.leftover.move.like = mover actividades a "{ $facet }"

journal.window.health.integrity.facets.like = nombre parecido al de tu faceta "{ $facet }"

journal.window.health.integrity.facets.like.muted = nombre parecido al de tu faceta silenciada "{ $facet }"

journal.window.transcripts.browse.dayerror = no se pudo cargar este día.

journal.window.transcripts.browse.entry.absent = la entrada a la que apunta este enlace no está en tu diario.

journal.window.transcripts.browse.entry.error = no se pudo cargar esta entrada.

journal.window.transcripts.browse.entry.loading = cargando entrada…

journal.window.transcripts.browse.start.heading = todavía no hay nada aquí.

journal.window.transcripts.browse.start.invite = configura la app de solstone en un dispositivo y la app recibe lo que compartes con ella. todo va a tu diario.

journal.window.transcripts.browse.start.waiting = la app de solstone está vinculada. lo que recibe va a tu diario y lo verás aquí.

journal.window.transcripts.consent.trash.copy.imported.content = contenido importado

journal.window.transcripts.stretch.copy.waits.rest = una parte sigue en tu diario porque hay una importación u otra eliminación en curso. elimina este tramo otra vez cuando termine.

journal.window.transcripts.trash.copy.waits.erase = no se borró porque sigue en curso una importación u otra eliminación. vuelve a intentarlo cuando termine.

journal.window.transcripts.trash.copy.waits.move = no se movió porque sigue en curso una importación u otra eliminación. vuelve a intentarlo cuando termine.

journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that = otros segmentos de ese tramo que se queden en la papelera hasta sus fechas de borrado

journal.window.transcripts.attachment.sender = de { $sender }

journal.window.health.capture.audio.quiet = en silencio

journal.window.speakers.heading.named.here = personas nombradas aquí

journal.window.speakers.line.picked = { $name }, todavía sin guardar

journal.window.speakers.line.search.hint = escribe un nombre para buscar a otra persona

journal.window.speakers.line.search.more = { $count_quantity ->
        [one] 1 coincidencia más. sigue escribiendo para acotar la búsqueda.
        [many] { $count } de coincidencias más. sigue escribiendo para acotar la búsqueda.
        *[other] { $count } coincidencias más. sigue escribiendo para acotar la búsqueda.
    }

journal.window.speakers.named.line.count = { $count_quantity ->
        [one] 1 línea
        [many] { $count } de líneas
        *[other] { $count } líneas
    }

journal.window.transcripts.state.failed.final.audio.part = parte del audio de esta grabación no se pudo convertir en texto. tu diario no volverá a intentarlo.

journal.window.transcripts.state.failed.final.screen.part = parte de lo que hubo en pantalla en esta grabación no se pudo describir. tu diario no volverá a intentarlo.

journal.window.dashboard.lock.other = puede que el diario que respondió no sea tuyo. todo lo que tenías abierto está oculto, no perdido. elige "reintentar". si sigues viendo esto, elige "ir a hoy" para empezar de nuevo en el diario que respondió.

journal.window.dashboard.lock.unsure = no se puede confirmar si este es tu diario

journal.window.search.status.changed = esta búsqueda fue para "{ $query }". la cambiaste desde entonces, así que busca de nuevo.

journal.window.search.status.changed.no.words = cambiaste esta búsqueda desde que se ejecutó, así que busca de nuevo.

journal.window.speakers.copy.exit.off.list = sacar esta voz de la lista

journal.window.speakers.copy.not.person.off.list.done = entendido, no es una persona. ya no está en la lista y volverá si aparece muchas más veces.

journal.window.speakers.copy.off.list.done = ya no está en la lista y volverá si aparece muchas más veces.

journal.window.speakers.day.up = volver a hablantes

journal.window.speakers.known.fix.lines = corregir quién dijo qué

journal.window.transcripts.analysis.state.waiting.language = en espera de transcripción

journal.window.transcripts.browse.dayerror.remedy = vuelve a intentarlo. si esto sigue pasando, pide ayuda.

journal.window.transcripts.browse.entry.ambiguous = este enlace podría apuntar a una entrada que no se pudo leer, así que no se abrió.

journal.window.transcripts.browse.entry.unreadable = no se pudo leer la entrada a la que apunta este enlace.

journal.window.transcripts.browse.partial = { $quantity ->
        [one] no se pudo leer { $count } entrada de este día, así que este día no está completo. revisa los permisos de carpeta o el acceso al disco en la computadora de tu diario y vuelve a intentarlo. si esto sigue pasando, pide ayuda.
        [many] no se pudieron leer { $count } de entradas de este día, así que este día no está completo. revisa los permisos de carpeta o el acceso al disco en la computadora de tu diario y vuelve a intentarlo. si esto sigue pasando, pide ayuda.
       *[other] no se pudieron leer { $count } entradas de este día, así que este día no está completo. revisa los permisos de carpeta o el acceso al disco en la computadora de tu diario y vuelve a intentarlo. si esto sigue pasando, pide ayuda.
    }

journal.window.transcripts.browse.partial.heading = no se pudo leer parte de este día.

journal.window.transcripts.browse.partial.region = aviso de día incompleto

journal.window.transcripts.browse.partial.resolved = se cargaron todas las entradas de este día.

journal.window.transcripts.speech.wait.not.offered.yet.body = esta grabación de audio se queda en tu diario. mientras espera, no se envía a transcribir. cuando la transcripción en { $language } esté lista para tu diario, se transcribe automáticamente. si en ella se habla otro idioma, elígelo abajo.

journal.window.transcripts.speech.wait.not.offered.yet.heading = en espera de transcripción en { $language }

journal.window.notifications.security.original = aviso original: { $title }

journal.window.notifications.security.resolved = aviso de actualización de seguridad resuelto

journal.window.notifications.security.withdrawn = aviso de actualización de seguridad retirado

journal.window.transcripts.folder.group.all = todos con { $extensions }

journal.window.transcripts.folder.group.files = {
    $files_quantity ->
        [one] { $files } archivo
        [many] { $files } de archivos
       *[other] { $files } archivos
}

journal.window.transcripts.folder.group.mostly = en su mayoría { $extensions }

journal.window.transcripts.folder.group.moved = {
    $files_quantity ->
        [one] { $files } archivo de { $from } a { $folder }
        [many] { $files } de archivos de { $from } a { $folder }
       *[other] { $files } archivos de { $from } a { $folder }
}

journal.window.transcripts.folder.group.place = {
    $files_quantity ->
        [one] { $files } archivo en { $folder }
        [many] { $files } de archivos en { $folder }
       *[other] { $files } archivos en { $folder }
}

journal.window.transcripts.folder.group.show = mostrar archivos

journal.window.transcripts.folder.group.subfolders = {
    $more_quantity ->
        [one] { $folders } y { $more } carpeta más
        [many] { $folders } y { $more } de carpetas más
       *[other] { $folders } y { $more } carpetas más
}

journal.window.transcripts.folder.verb.lastchanged = último cambio

journal.window.transcripts.folder.verb.moved = se movió

journal.window.transcripts.social.kind.whitewind.article = artículo de WhiteWind

journal.window.notifications.security.resolved.device = aviso de actualización de seguridad para "{ $device_name }" resuelto

journal.window.notifications.security.withdrawn.device = aviso de actualización de seguridad para "{ $device_name }" retirado

journal.window.speakers.source.system = audio del sistema

journal.window.speakers.source.imported = importado

journal.window.health.backlog.media.checking = revisando qué grabaciones todavía necesitan trabajo…

journal.window.health.backlog.media.refresh = la última revisión de segmentos empezó { $age }. revisando de nuevo…

journal.window.health.retry.muted = la faceta { $facet } está silenciada. deja de silenciarla antes de volver a intentarlo.

journal.window.health.retry.no.activity = no hay actividad en facetas sin silenciar ese día, así que no hay nada que reintentar.

journal.window.health.search.refresh = la última revisión de la búsqueda empezó { $age }. revisando de nuevo…

journal.window.speakers.error.voice.required = vuelve a abrir la voz. en la terminal, ejecuta `solstone call speakers presence CLUSTER_ID`. luego intenta de nuevo nombrar o descartar la voz con `--lines-digest CODE`.

journal.window.speakers.error.voice.update = actualiza solstone para nombrar esta voz.

journal.window.speakers.line.confirm.refresh = se confirmó el hablante. tu diario actualizará el resumen.

journal.window.speakers.line.correct.refresh = línea corregida. tu diario actualizará el resumen.

journal.window.transcripts.browse.gap.source = nada de esta fuente ({ $span })

journal.window.transcripts.browse.gap.span = nada ({ $span })
