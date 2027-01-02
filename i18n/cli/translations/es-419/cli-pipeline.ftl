journal.cli.client.error.malformed = no se pudo leer la respuesta del diario.

journal.cli.client.error.target.unavailable.v2 = no se pudo conectar con el diario seleccionado. asegúrate de que tu diario esté en ejecución (ejecuta { $up_cmd }, abre la app del diario o revisa { $doctor_cmd }), o define { $variable } para elegir un puerto TCP. para conectar un agente de programación, ejecuta { $mcp_cmd }.

journal.cli.client.error.timeout = El diario no respondió a tiempo.

journal.cli.client.error.unreachable = no se pudo conectar con tu diario por { $http }.

journal.cli.client.error.unreachable.v2 = no se pudo conectar con tu diario por { $http }. asegúrate de que tu diario esté en ejecución (ejecuta { $up_cmd }, abre la app del diario o revisa { $doctor_cmd }). para conectar un agente de programación, ejecuta { $mcp_cmd }.

journal.cli.client.error.unreadable = El diario devolvió un error ilegible.

journal.cli.client.error.not.set.up = tu diario todavía no está configurado. termina la configuración inicial y vuelve a intentarlo.

journal.cli.client.port.invalid = { $variable } debe ser un entero de 1 a 65535.

journal.cli.backup.destination.backend.prefix = El repositorio debe empezar con { $backend }: (por ejemplo { $example }).

journal.cli.backup.destination.hosted = { $company } opera el almacenamiento de tu copia de seguridad, así que no hay un destino que cambiar aquí. adminístralo en el portal de servicios.

journal.cli.backup.destination.refused.auth.failed = el destino rechazó las credenciales. no se guardó nada.

journal.cli.backup.destination.refused.bucket.not.found = estas credenciales no pueden abrir un bucket con ese nombre. revisa el nombre del bucket en el repositorio. no se guardó nada.

journal.cli.backup.destination.refused.locked = la copia de seguridad de ahí está ocupada. vuelve a intentarlo en breve. no se guardó nada.

journal.cli.backup.destination.refused.other = no se pudo abrir el destino. revisa el repositorio y las credenciales, luego vuelve a intentarlo. no se guardó nada.

journal.cli.backup.destination.refused.repo.missing = no se encontró una copia de seguridad ahí con estas credenciales. no se guardó nada.

journal.cli.backup.destination.refused.repository.key.refused = ya hay una copia de seguridad ahí que tu clave de recuperación no puede abrir. elige otro destino. no se guardó nada.

journal.cli.backup.destination.refused.timeout = el destino no respondió a tiempo. revisa el repositorio y las credenciales, luego vuelve a intentarlo. no se guardó nada.

journal.cli.backup.destination.setup.failed = no se pudo configurar una copia de seguridad ahí ({ $reason }). no se guardó nada.

journal.cli.backup.destination.switch.confirm = para cambiar, vuelve a ejecutar con { $confirm_new_repository_flag }.

journal.cli.backup.destination.switch.lead = ese es un repositorio distinto. tu copia de seguridad existente se queda donde está, intacta, y tu diario no hará copias de seguridad en ella ni restaurará desde ella.

journal.cli.backup.enable.complete = Copia de seguridad activada.

journal.cli.backup.enable.complete.key = Copia de seguridad activada. Tu clave de recuperación:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = Tu clave de recuperación (anótala: es la única forma de restaurar):{ $line_break }{ $key_grid }{ $line_break }Para confirmar, pasa la clave al comando con una tubería: { $command_enable }

journal.cli.backup.enable.destination.required = Primero establece un destino: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = La clave de recuperación no coincidió.

journal.cli.backup.enable.repository.missing = No se encontró el repositorio. Inicialízalo antes o establece { $recovery_setting } en la configuración.

journal.cli.backup.error = Error: { $message }

journal.cli.backup.help.destination = uso: { $syntax }

journal.cli.backup.help.offload = uso: { $syntax }

journal.cli.backup.help.recovery.key = uso: { $syntax }

journal.cli.backup.help.root = uso: { $syntax }

journal.cli.backup.hosted.field = Falta { $name }.

journal.cli.backup.init.code = Falló la inicialización del repositorio ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = falló la inicialización del repositorio.

journal.cli.backup.init.retained = falló la inicialización del repositorio; revisa el estado guardado de la operación.

journal.cli.backup.input.io = { $stdin_stream }: error de E/S.

journal.cli.backup.input.json = { $json_format } no válido en { $stdin_stream }: { $error }

journal.cli.backup.input.limit = la solicitud de { $stdin_stream } supera el límite de entrada de { $json_format }.

journal.cli.backup.input.object = se esperaba un objeto { $json_format } en { $stdin_stream }.

journal.cli.backup.offload.preview.held = no está disponible la vista previa de solo lectura del traslado. no se inició ningún traslado.

journal.cli.backup.offload.restore.day.invalid = Día no válido.

journal.cli.backup.offload.restore.day.or.all = Usa un día o { $all_flag }, no ambos.

journal.cli.backup.offload.restore.day.required = Proporciona un día o { $all_flag }.

journal.cli.backup.offload.restore.heading = restauración de archivos trasladados a la copia de seguridad:

journal.cli.backup.offload.restore.reason.archive.unbound = tu diario no puede saber en qué copia de seguridad están algunos archivos, así que no los restauró

journal.cli.backup.offload.restore.reason.backup.not.ready = tu copia de seguridad no está configurada, así que no se pueden recuperar los archivos trasladados

journal.cli.backup.offload.restore.reason.destination.admission.failed = tu diario no pudo abrir tu copia de seguridad

journal.cli.backup.offload.restore.reason.failed = la restauración se detuvo antes de terminar

journal.cli.backup.offload.restore.reason.insufficient.free.space = no hay suficiente espacio libre en esta computadora para recuperar los archivos

journal.cli.backup.offload.restore.reason.ledger.degraded = no se pudo leer parte del registro de lo que hay en tu copia de seguridad, así que tu diario no puede saber qué restaurar

journal.cli.backup.offload.restore.reason.legacy.read.failed = no se pudo leer la copia de seguridad del contenido multimedia que trasladó una versión anterior de tu diario, así que no se restauró

journal.cli.backup.offload.restore.reason.legacy.review.held = no se pudo cotejar con tu copia de seguridad el contenido multimedia que trasladó una versión anterior de tu diario. por eso no se restauró

journal.cli.backup.offload.restore.reason.legacy.verification.failed = la copia de seguridad del contenido multimedia que trasladó una versión anterior de tu diario no coincidía con su registro. por eso no se restauró

journal.cli.backup.offload.restore.reason.locked = tu diario o tu copia de seguridad estaban ocupados, así que se detuvo la restauración. vuelve a intentarlo en unos minutos y, si vuelve a pasar, pide ayuda

journal.cli.backup.offload.restore.reason.missing.file.after.restore = falta un archivo que debía volver con la restauración

journal.cli.backup.offload.restore.reason.nothing.to.restore = no había nada trasladado que restaurar

journal.cli.backup.offload.restore.reason.rclone.unavailable = el programa { $rclone_program } no está disponible

journal.cli.backup.offload.restore.reason.repo.missing = tu diario no pudo encontrar tu copia de seguridad en su destino

journal.cli.backup.offload.restore.reason.restic.unavailable = el programa de copia de seguridad { $restic_program } no está disponible

journal.cli.backup.offload.restore.reason.restore.conflict = ya hay un archivo distinto en el lugar de al menos uno de los archivos a restaurar. se conservó el archivo que ya estaba y no se restauró su copia

journal.cli.backup.offload.restore.reason.restore.held = tu diario no pudo seguir con la restauración

journal.cli.backup.offload.restore.reason.restore.not.published = esta vez no se pudo volver a poner al menos un archivo en tu diario y no se puso nada en su lugar, así que vuelve a intentarlo más tarde

journal.cli.backup.offload.restore.reason.segment.identity = tu diario no pudo hacer coincidir algunos archivos con ninguna de sus grabaciones, así que no los restauró

journal.cli.backup.offload.restore.reason.segment.missing = la grabación a la que pertenecen algunos archivos ya no está en tu diario, así que no se restauraron

journal.cli.backup.offload.restore.reason.stream.marker.failed = los archivos se restauraron, pero después falló la actualización de los registros del diario

journal.cli.backup.offload.restore.reason.timeout = tu copia de seguridad tardó demasiado en responder, así que se detuvo la restauración

journal.cli.backup.offload.restore.reason.unknown.code = se detuvo sin un motivo ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = un archivo restaurado no coincide con lo esperado y podría estar dañado

journal.cli.backup.offload.restore.unfinished = la restauración no se completó correctamente. vuelve a intentarlo más tarde.

journal.cli.backup.offload.status.heading = traslado a la copia de seguridad:

journal.cli.backup.offload.status.invalid = estado de traslado no válido.

journal.cli.backup.offload.use.installed = ejecuta `{ $command_offload_run }` con el comando { $program } instalado.

journal.cli.backup.output.json = no se pudo generar la salida en { $json_format }.

journal.cli.backup.pause.already = la copia de seguridad ya está en pausa.

journal.cli.backup.pause.complete = copia de seguridad en pausa. ejecuta `{ $command_resume }` para iniciarla de nuevo.

journal.cli.backup.pause.off = la copia de seguridad está desactivada, así que no hay nada que pausar.

journal.cli.backup.payload.backend = Falta el tipo de almacenamiento.

journal.cli.backup.payload.credential = Falta la credencial: { $key }.

journal.cli.backup.payload.credentials = Faltan las credenciales.

journal.cli.backup.payload.recovery.key = Falta { $key_field }.

journal.cli.backup.payload.repository = Falta el repositorio.

journal.cli.backup.payload.unsupported = Tipo de almacenamiento no admitido.

journal.cli.backup.prune.complete = Limpieza según la política de retención completada.

journal.cli.backup.prune.detail.failure.rclone.unavailable = Falló la limpieza: el programa { $rclone_program } no está disponible. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = Falló la limpieza: el programa de copia de seguridad { $restic_program } no está disponible. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = Falló la limpieza: el destino denegó el permiso para esta escritura.

journal.cli.backup.prune.failure.auth.failed = Falló la limpieza: la clave de la copia de seguridad no pudo abrir el destino.

journal.cli.backup.prune.failure.binding.invalid = falló la limpieza: se rechazó el enlace de tu diario con la copia de seguridad cifrada.

journal.cli.backup.prune.failure.binding.superseded = Falló la limpieza: otra copia de tu diario tomó el control de la copia de seguridad cifrada.

journal.cli.backup.prune.failure.broker.error = Falló la limpieza: el servicio de copia de seguridad que { $company } opera no pudo completar la solicitud.

journal.cli.backup.prune.failure.broker.unreachable = Falló la limpieza: no se pudo conectar con el servicio de copia de seguridad que opera { $company }.

journal.cli.backup.prune.failure.bucket.not.found = Falló la limpieza: tus credenciales no permiten abrir el bucket indicado en el repositorio.

journal.cli.backup.prune.failure.failed = Falló la limpieza: se detuvo con un error.

journal.cli.backup.prune.failure.journal.path.unresolved = Falló la limpieza: no se pudo encontrar tu diario.

journal.cli.backup.prune.failure.locked = Falló la limpieza: la copia de seguridad en el destino está bloqueada, normalmente por una ejecución que sigue en curso o por una que se interrumpió.

journal.cli.backup.prune.failure.rclone.unavailable = Falló la limpieza: el programa { $rclone_program } no está disponible.

journal.cli.backup.prune.failure.repo.exists = Falló la limpieza: ya hay una copia de seguridad ahí.

journal.cli.backup.prune.failure.repo.missing = Falló la limpieza: no se pudo encontrar el destino de tu copia de seguridad.

journal.cli.backup.prune.failure.repository.unsupported = Falló la limpieza: el repositorio de tu configuración no tiene el prefijo de su tipo de almacenamiento ({ $s3_backend } o { $b2_backend }).

journal.cli.backup.prune.failure.restic.unavailable = Falló la limpieza: el programa de copia de seguridad { $restic_program } no está disponible.

journal.cli.backup.prune.failure.timeout = Falló la limpieza: se ejecutó demasiado tiempo y se detuvo.

journal.cli.backup.prune.failure.unknown.code = Falló la limpieza: se detuvo sin un motivo ({ $code }).

journal.cli.backup.prune.failure.unreachable = Falló la limpieza: no se pudo conectar con el destino.

journal.cli.backup.prune.skipped = Se omitió la limpieza (está desactivada o sin configurar).

journal.cli.backup.recovery.key.missing = No hay una clave de recuperación configurada.

journal.cli.backup.restore.already.set.up = no se pudo iniciar la restauración: tu diario ya está configurado y no se puede sobrescribir. para usar una copia de seguridad, elige restaurar al configurar un diario nuevo.

journal.cli.backup.restore.complete = restauración completada: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = la restauración terminó con un problema: { $counters }. la copia de seguridad no pasó la verificación de integridad y podría estar dañada. tu diario no quedó configurado para usarla ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = la restauración terminó con un problema: { $counters }; la revisión posterior no pudo confirmar que la copia de seguridad esté intacta, así que tu diario no quedó configurado con la copia de seguridad ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = la restauración terminó con un problema: { $counters }. se completó, pero la evidencia es limitada ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = la restauración terminó con un problema: { $counters }; el resumen de la restauración faltaba o estaba mal formado ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = la restauración falló: { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = la restauración falló: no se pudo reconstruir tu diario a partir de los archivos restaurados; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = la restauración falló: no se pudo conectar con el destino de la copia de seguridad; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = la restauración falló: el destino de la copia de seguridad no es válido; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = la restauración falló: no se pudo guardar el diario restaurado en su destino; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = la restauración falló: no se pudo completar el escaneo del diario restaurado; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = la restauración falló: no hay suficiente espacio libre para esta restauración, así que no cambió nada; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = la restauración falló: no se pudieron revisar los archivos restaurados; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = la restauración falló: la copia de seguridad no pasó la verificación de integridad y podría estar dañada. tu diario no quedó configurado para usarla; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = la restauración falló: la revisión posterior no pudo confirmar que la copia de seguridad esté intacta, así que tu diario todavía no está listo para usarse; { $counters }. ejecuta la misma restauración de nuevo, o inicia un diario nuevo en su lugar.

journal.cli.backup.restore.failure.invalid.key = la restauración falló: la clave de recuperación ingresada no coincide con esta copia de seguridad; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = falló la restauración: tu diario ya está configurado y no se puede sobrescribir. para usar una copia de seguridad, elige restaurar al configurar un diario nuevo; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = la restauración falló: no se encontró una copia de seguridad de tu diario; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = la restauración falló: no se pudo guardar la confirmación de recuperación; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = la restauración falló: no se pudo guardar la clave de recuperación; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = la restauración falló: el programa de copia de seguridad { $restic_program } no está disponible; { $counters }.

journal.cli.backup.restore.failure.restore.failed = la restauración falló: la restauración no se completó; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = la restauración falló: no se pudieron escribir archivos durante la restauración; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = la restauración falló: no se pudo registrar el resultado de la restauración; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = la restauración falló: la restauración terminó, pero falta su resumen; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = la restauración falló: la lista de copias de seguridad no es válida; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = la restauración falló: no se pudo obtener la lista de copias de seguridad; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = la restauración falló: no se pudo leer la lista de copias de seguridad; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = la restauración falló: más de una copia de seguridad coincidió y no se pudo elegir ninguna automáticamente; { $counters }.

journal.cli.backup.restore.failure.unknown.code = la restauración falló: se detuvo sin un motivo ({ $code }); { $counters }.

journal.cli.backup.restore.recording.failure.body.rebuild.failed = También falló el registro del resultado: no se pudo reconstruir tu diario a partir de los archivos restaurados.

journal.cli.backup.restore.recording.failure.destination.admission.failed = Tampoco se pudo registrar el resultado: no se pudo conectar con el destino de la copia de seguridad.

journal.cli.backup.restore.recording.failure.destination.invalid = También falló el registro del resultado: el destino de la copia de seguridad no es válido.

journal.cli.backup.restore.recording.failure.destination.publish.failed = También falló el registro del resultado: no se pudo guardar el diario restaurado en su destino.

journal.cli.backup.restore.recording.failure.full.scan.failed = También falló el registro del resultado: un escaneo completo del diario restaurado falló.

journal.cli.backup.restore.recording.failure.insufficient.free.space = También falló el registro del resultado: no hay suficiente espacio libre para esta restauración, así que no cambió nada.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = También falló el registro del resultado: no se pudieron revisar los archivos restaurados.

journal.cli.backup.restore.recording.failure.integrity.failed = Tampoco se pudo registrar el resultado: la copia de seguridad no pasó la verificación de integridad y podría estar dañada. tu diario no quedó configurado para usarla.

journal.cli.backup.restore.recording.failure.integrity.unverified = También falló el registro del resultado: la revisión posterior no pudo confirmar que la copia de seguridad esté intacta, así que tu diario todavía no está listo para usarse.

journal.cli.backup.restore.recording.failure.invalid.key = También falló el registro del resultado: la clave de recuperación ingresada no coincide con esta copia de seguridad.

journal.cli.backup.restore.recording.failure.journal.already.set.up = tampoco se pudo registrar el resultado: tu diario ya está configurado y no se puede sobrescribir. para usar una copia de seguridad, elige restaurar al configurar un diario nuevo.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = También falló el registro del resultado: no se encontró una copia de seguridad de tu diario.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = También falló el registro del resultado: no se pudo guardar la confirmación de recuperación.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = También falló el registro del resultado: no se pudo guardar la clave de recuperación.

journal.cli.backup.restore.recording.failure.restic.unavailable = También falló el registro del resultado: el programa de copia de seguridad { $restic_program } no está disponible.

journal.cli.backup.restore.recording.failure.restore.failed = También falló el registro del resultado: la restauración no se completó.

journal.cli.backup.restore.recording.failure.restore.io.failed = También falló el registro del resultado: no se pudieron escribir archivos durante la restauración.

journal.cli.backup.restore.recording.failure.restore.record.failed = También falló el registro del resultado: no se pudo registrar el resultado de la restauración.

journal.cli.backup.restore.recording.failure.restore.summary.missing = También falló el registro del resultado: la restauración terminó, pero falta su resumen.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = También falló el registro del resultado: la lista de copias de seguridad no es válida.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = También falló el registro del resultado: no se pudo obtener la lista de copias de seguridad.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = También falló el registro del resultado: no se pudo leer la lista de copias de seguridad.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = También falló el registro del resultado: más de una copia de seguridad coincidió y no se pudo elegir ninguna automáticamente.

journal.cli.backup.restore.recording.failure.unknown.code = También falló el registro del resultado: se detuvo sin un motivo ({ $code }).

journal.cli.backup.restore.unrecorded = la restauración se completó, pero falló el registro del resultado: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = se reanudó la copia de seguridad. la próxima se ejecuta en su horario habitual.

journal.cli.backup.resume.not.paused = la copia de seguridad no está en pausa.

journal.cli.backup.rotation.failed = Falló la rotación de la clave de recuperación.

journal.cli.backup.rotation.failure.access = La rotación falló: el destino denegó el permiso para esta escritura.

journal.cli.backup.rotation.failure.auth.failed = La rotación falló: la clave de la copia de seguridad no pudo abrir el destino.

journal.cli.backup.rotation.failure.binding.invalid = la rotación falló: se rechazó el enlace de tu diario con la copia de seguridad cifrada.

journal.cli.backup.rotation.failure.binding.superseded = La rotación falló: otra copia de tu diario tomó el control de la copia de seguridad cifrada.

journal.cli.backup.rotation.failure.broker.error = La rotación falló: el servicio de copia de seguridad que opera { $company } no pudo completar la solicitud.

journal.cli.backup.rotation.failure.broker.unreachable = La rotación falló: no se pudo conectar con el servicio de copia de seguridad que opera { $company }.

journal.cli.backup.rotation.failure.bucket.not.found = La rotación falló: tus credenciales no permiten abrir el bucket indicado en el repositorio.

journal.cli.backup.rotation.failure.failed = La rotación falló: se detuvo con un error.

journal.cli.backup.rotation.failure.journal.path.unresolved = La rotación falló: no se pudo encontrar tu diario.

journal.cli.backup.rotation.failure.locked = La rotación falló: la copia de seguridad en el destino está bloqueada, por lo general por una ejecución en curso o una interrumpida.

journal.cli.backup.rotation.failure.rclone.unavailable = La rotación falló: el programa { $rclone_program } no está disponible.

journal.cli.backup.rotation.failure.repo.exists = La rotación falló: ya hay una copia de seguridad ahí.

journal.cli.backup.rotation.failure.repo.missing = La rotación falló: no se pudo encontrar el destino de tu copia de seguridad.

journal.cli.backup.rotation.failure.repository.unsupported = La rotación falló: el repositorio de tu configuración no tiene el prefijo de su tipo de almacenamiento ({ $s3_backend } o { $b2_backend }).

journal.cli.backup.rotation.failure.restic.unavailable = La rotación falló: el programa de copia de seguridad { $restic_program } no está disponible.

journal.cli.backup.rotation.failure.timeout = La rotación falló: se ejecutó demasiado tiempo y se detuvo.

journal.cli.backup.rotation.failure.unknown.code = La rotación falló: se detuvo sin un motivo ({ $code }).

journal.cli.backup.rotation.failure.unreachable = La rotación falló: no se pudo conectar con el destino.

journal.cli.backup.rotation.key = Nueva clave de recuperación (anótala):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = Se omitió la rotación de la clave de recuperación (copia de seguridad no configurada).

journal.cli.backup.run.complete = Copia de seguridad completada (instantánea { $snapshot }).

journal.cli.backup.run.failure.access = La copia de seguridad falló: el destino denegó el permiso para esta escritura.

journal.cli.backup.run.failure.auth.failed = La copia de seguridad falló: la clave de la copia de seguridad no pudo abrir el destino.

journal.cli.backup.run.failure.binding.invalid = la copia de seguridad falló: se rechazó el enlace de tu diario con la copia de seguridad cifrada.

journal.cli.backup.run.failure.binding.superseded = La copia de seguridad falló: otra copia de tu diario se hizo cargo de la copia de seguridad cifrada.

journal.cli.backup.run.failure.broker.error = La copia de seguridad falló: el servicio de copia de seguridad que opera { $company } no pudo completar la solicitud.

journal.cli.backup.run.failure.broker.unreachable = La copia de seguridad falló: sin conexión con el servicio de copia de seguridad de { $company }.

journal.cli.backup.run.failure.bucket.not.found = La copia de seguridad falló: tus credenciales no permiten abrir el bucket indicado en el repositorio.

journal.cli.backup.run.failure.failed = La copia de seguridad falló: se detuvo con un error.


journal.cli.backup.run.failure.journal.path.unresolved = La copia de seguridad falló: no se pudo encontrar tu diario.

journal.cli.backup.run.failure.locked = La copia de seguridad falló: la copia de seguridad en el destino está bloqueada, por lo general por una ejecución en curso o una interrumpida.

journal.cli.backup.run.failure.rclone.unavailable = La copia de seguridad falló: el programa { $rclone_program } no está disponible.

journal.cli.backup.run.failure.repo.exists = La copia de seguridad falló: ya hay una copia de seguridad ahí.

journal.cli.backup.run.failure.repo.missing = La copia de seguridad falló: no se pudo encontrar el destino de tu copia de seguridad.

journal.cli.backup.run.failure.repository.unsupported = La copia de seguridad falló: el repositorio de tu configuración no tiene el prefijo de su tipo de almacenamiento ({ $s3_backend } o { $b2_backend }).

journal.cli.backup.run.failure.restic.unavailable = La copia de seguridad falló: el programa de copia de seguridad { $restic_program } no está disponible.

journal.cli.backup.run.failure.timeout = La copia de seguridad falló: se ejecutó demasiado tiempo y se detuvo.

journal.cli.backup.run.failure.unknown.code = La copia de seguridad falló: se detuvo sin un motivo ({ $code }).

journal.cli.backup.run.failure.unreachable = La copia de seguridad falló: no se pudo conectar con el destino.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
        [one] Copia de seguridad parcial (instantánea { $snapshot }). No se pudo leer 1 archivo y quedó fuera de la copia. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        [many] Copia de seguridad parcial (instantánea { $snapshot }). { $count } archivos quedaron fuera de la copia porque no se pudieron leer. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
       *[other] Copia de seguridad parcial (instantánea { $snapshot }). { $count } archivos quedaron fuera de la copia porque no se pudieron leer. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        }

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
        [one] Copia de seguridad parcial (instantánea { $snapshot }). No se pudo leer 1 archivo y quedó fuera de la copia. El primero: { $reason }. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        [many] Copia de seguridad parcial (instantánea { $snapshot }). { $count } archivos quedaron fuera de la copia porque no se pudieron leer. El primero: { $reason }. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
       *[other] Copia de seguridad parcial (instantánea { $snapshot }). { $count } archivos quedaron fuera de la copia porque no se pudieron leer. El primero: { $reason }. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        }

journal.cli.backup.run.partial.snapshot.unmeasured = Copia de seguridad parcial (instantánea { $snapshot }). algunos archivos no se pudieron leer y no están en la copia. Ejecuta `{ $command_run }` de nuevo al resolverlo.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
        [one] Copia de seguridad parcial. No se pudo leer 1 archivo y quedó fuera de la copia. tampoco se pudo confirmar la instantánea. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        [many] Copia de seguridad parcial. { $count } archivos quedaron fuera de la copia porque no se pudieron leer. tampoco se pudo confirmar la instantánea. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
       *[other] Copia de seguridad parcial. { $count } archivos quedaron fuera de la copia porque no se pudieron leer. tampoco se pudo confirmar la instantánea. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        }

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
        [one] Copia de seguridad parcial. No se pudo leer 1 archivo y quedó fuera de la copia. tampoco se pudo confirmar la instantánea. El primero: { $reason }. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        [many] Copia de seguridad parcial. { $count } archivos quedaron fuera de la copia porque no se pudieron leer. tampoco se pudo confirmar la instantánea. El primero: { $reason }. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
       *[other] Copia de seguridad parcial. { $count } archivos quedaron fuera de la copia porque no se pudieron leer. tampoco se pudo confirmar la instantánea. El primero: { $reason }. Ejecuta `{ $command }` de nuevo cuando se resuelva el problema.
        }

journal.cli.backup.run.partial.unconfirmed.unmeasured = Copia de seguridad parcial. algunos archivos no se pudieron leer y no están en la copia; tampoco se pudo confirmar la instantánea. Ejecuta `{ $command_run }` de nuevo al resolverlo.

journal.cli.backup.run.skipped = Copia de seguridad omitida (no activada o no configurada).

journal.cli.backup.teardown.backup.only.held = tu copia de seguridad guarda la única copia de parte de tu contenido multimedia. por eso no se hizo ningún cambio en ella. restaura todo desde la página de copia de seguridad y luego vuelve a intentarlo.

journal.cli.backup.teardown.confirm = Para desactivar y eliminar la copia, debes usar { $yes_flag }. Se quitarán todas las instantáneas.

journal.cli.backup.teardown.prelaunch.held = desactivar y eliminar tu copia de seguridad no está disponible aquí. no hubo cambios en la copia de seguridad.

journal.cli.backup.usage.destination = { $command }: error: argumentos no reconocidos: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: error: los siguientes argumentos son obligatorios: { $required }

journal.cli.backup.usage.missing.offload = { $command }: error: los siguientes argumentos son obligatorios: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: error: los siguientes argumentos son obligatorios: { $required }

journal.cli.backup.usage.missing.root = { $command }: error: los siguientes argumentos son obligatorios: { $required }

journal.cli.backup.usage.offload = { $command }: error: argumentos no reconocidos: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: error: argumentos no reconocidos: { $arguments }

journal.cli.backup.usage.root = { $command }: error: argumentos no reconocidos: { $arguments }

journal.cli.backup.config.canonical.recovery.characters = la clave de recuperación canónica contiene caracteres { $Crockford } no válidos

journal.cli.backup.config.canonical.recovery.length = la clave de recuperación canónica debe tener exactamente 64 caracteres

journal.cli.backup.config.entropy = no se pudo generar la clave de copia de seguridad.

journal.cli.backup.config.hosted.delete = no se pudo eliminar la información guardada sobre tu copia de seguridad cifrada.

journal.cli.backup.config.hosted.read = no se pudo leer la información guardada sobre tu copia de seguridad cifrada.

journal.cli.backup.config.hosted.write = no se pudo guardar la información sobre tu copia de seguridad cifrada.

journal.cli.backup.config.invalid.destination.shape = el destino de la copia de seguridad debe ser un objeto { $JSON }

journal.cli.backup.config.invalid.mode = el modo de la copia de seguridad debe ser { $byo } o { $operated }

journal.cli.backup.config.invalid.offload.bytes = los valores en bytes del traslado a la copia de seguridad deben ser enteros positivos o null

journal.cli.backup.config.invalid.offload.enabled = el campo enabled del traslado a la copia de seguridad debe ser booleano

journal.cli.backup.config.invalid.offload.shape = el traslado a la copia de seguridad debe incluir { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = el estado del traslado a la copia de seguridad debe ser { $ok_value }, { $skipped_value }, { $stalled_value } o { $error_value }

journal.cli.backup.config.invalid.restore.counters = los contadores de restauración de copia de seguridad deben ser enteros no negativos

journal.cli.backup.config.invalid.restore.scope = el alcance de la restauración de copia de seguridad debe ser { $day_value }, { $all_value } o { $journal_value }

journal.cli.backup.config.invalid.restore.status = el estado de la restauración de copia de seguridad debe ser { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } o { $error_value }

journal.cli.backup.config.invalid.retention.shape = la retención de copia de seguridad debe incluir { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = los valores de retención de copia de seguridad deben ser enteros no negativos

journal.cli.backup.config.invalid.verification.status = el estado de la verificación de copia de seguridad debe ser { $ok_value }, { $skipped_value } o { $error_value }

journal.cli.backup.config.lock.timeout = no se pudo obtener el bloqueo de { $path } en { $seconds } s

journal.cli.backup.config.missing.credential = falta la credencial de copia de seguridad: { $key }

journal.cli.backup.config.recovery.parse = una vez normalizada, la clave de recuperación debe tener exactamente 64 caracteres { $Crockford }

journal.cli.backup.config.stored.keys = si se especifican, las claves de copia de seguridad deben ser cadenas

journal.cli.backup.config.teardown.recovery.corrupt = el registro de la desactivación y eliminación de tu copia de seguridad está dañado o no es válido.

journal.cli.backup.config.teardown.recovery.delete = no se pudo eliminar el registro de la desactivación y eliminación de tu copia de seguridad.

journal.cli.backup.config.teardown.recovery.read = no se pudo leer el registro de la desactivación y eliminación de tu copia de seguridad.

journal.cli.backup.config.teardown.recovery.write = no se pudo guardar el registro de la desactivación y eliminación de tu copia de seguridad.

journal.cli.backup.config.unsupported.backend = tipo de almacenamiento para la copia de seguridad no admitido

journal.cli.backup.offload.status.overflow = desbordamiento del total de estado de multimedia

journal.cli.backup.offload.media.byte.overflow = desbordamiento del total de bytes multimedia

journal.cli.backup.offload.media.file.overflow = desbordamiento del total de archivos multimedia

journal.cli.importer.facebook.added = elementos agregados: { $value }

journal.cli.importer.facebook.album = fotos agregadas a Facebook

journal.cli.importer.facebook.albumpicturesadded = fotos incluidas que están solo en tus álbumes, cada una registrada en tu diario con la fecha en que se agregó a Facebook: { $value }

journal.cli.importer.facebook.albumpicturesleft = fotos de tus álbumes omitidas porque tu diario no pudo determinar cuáles están también en tus publicaciones: { $value }

journal.cli.importer.facebook.already = ya se habían traído antes: { $value }

journal.cli.importer.facebook.archived = publicación archivada de Facebook

journal.cli.importer.facebook.chatpicturesadded = fotos incluidas con tus chats: { $value }

journal.cli.importer.facebook.chatpicturesheld = fotos de chats que no se agregaron porque ellas o sus mensajes ya se habían traído: { $value }

journal.cli.importer.facebook.chatpicturesleft = fotos de chats omitidas porque tu diario no puede saber con certeza a qué chat o mensaje pertenecen: { $value }

journal.cli.importer.facebook.chatpicturesover = fotos omitidas porque solo se pueden traer 20 de cada cinco minutos de un chat: { $value }

journal.cli.importer.facebook.chats = chats de Messenger que no se trajeron: { $value }

journal.cli.importer.facebook.comment = comentario de Facebook

journal.cli.importer.facebook.dated = fecha que le pusiste: { $value }

journal.cli.importer.facebook.description = traer tus publicaciones, comentarios, eventos y chats de Messenger desde una exportación de Facebook

journal.cli.importer.facebook.edited = editados desde que los trajiste por primera vez, se dejaron como estaban: { $value }

journal.cli.importer.facebook.event = evento de Facebook

journal.cli.importer.facebook.friend = nueva amistad en Facebook

journal.cli.importer.facebook.going = dijiste que asistirías

journal.cli.importer.facebook.group = grupo: { $value }

journal.cli.importer.facebook.groupcomment = comentario en un grupo de Facebook

journal.cli.importer.facebook.groupjoin = te uniste a un grupo de Facebook

journal.cli.importer.facebook.grouppost = publicación en un grupo de Facebook

journal.cli.importer.facebook.held = ¿es un chat que ya trajiste, u otro chat de esta exportación? { $value }

journal.cli.importer.facebook.heldchoose = sin responder, dejarlo fuera

journal.cli.importer.facebook.heldlater = más chats sobre los que preguntarte, fuera por ahora: { $value }. importa esta exportación otra vez para responder sobre ellos.

journal.cli.importer.facebook.heldseparate = no, un chat aparte

journal.cli.importer.facebook.heldthat = sí, el mismo chat que { $value }

journal.cli.importer.facebook.heldwaiting = chats que quedan fuera hasta que respondas sobre ellos: { $value }

journal.cli.importer.facebook.hosted = organizaste este evento

journal.cli.importer.facebook.html = esta exportación está en formato HTML. exporta tu información de nuevo y elige JSON como formato.

journal.cli.importer.facebook.inalbum = álbum: { $value }

journal.cli.importer.facebook.media = fotos, videos y archivos de audio que no se trajeron: { $value }

journal.cli.importer.facebook.mediaonly = este ZIP solo tiene fotos y videos. en la vista de importaciones, empieza con el ZIP que tiene tus publicaciones o chats y agrégale este antes de iniciar la importación.

journal.cli.importer.facebook.messages = mensajes para agregar: { $value }

journal.cli.importer.facebook.messagesadded = mensajes agregados: { $value }

journal.cli.importer.facebook.messagesalready = mensajes que ya se habían traído antes: { $value }

journal.cli.importer.facebook.messagesedited = mensajes editados desde que los trajiste por primera vez, se dejaron como estaban: { $value }

journal.cli.importer.facebook.messagesundated = mensajes que quedaron fuera porque no tienen una fecha utilizable: { $value }

journal.cli.importer.facebook.newchats = chats de Messenger con mensajes para agregar: { $value }

journal.cli.importer.facebook.nothing = no hay publicaciones, comentarios, eventos ni chats para traer de esta exportación.

journal.cli.importer.facebook.notyours = chats en los que nunca escribiste, quedaron fuera: { $value }

journal.cli.importer.facebook.otherpage = publicación de Facebook en otra página o perfil

journal.cli.importer.facebook.otherpeople = publicaciones de otras personas en tu biografía que quedaron fuera: { $value }

journal.cli.importer.facebook.partial = continuar sin los archivos que no se pudieron leer

journal.cli.importer.facebook.picturechoice = fotos de tus publicaciones y álbumes

journal.cli.importer.facebook.picturechoicechats = fotos de esta exportación

journal.cli.importer.facebook.pictures = fotos y videos que no se trajeron: { $value }

journal.cli.importer.facebook.picturesadded = fotos incluidas con tus publicaciones: { $value }

journal.cli.importer.facebook.pictureselsewhere = fotos que no se encontraron, pero podrían estar en otro ZIP de esta exportación: { $value }

journal.cli.importer.facebook.picturesheld = fotos que no se agregaron porque sus publicaciones ya se habían traído: { $value }

journal.cli.importer.facebook.picturesinchats = traer copias pequeñas de las fotos de tus publicaciones, de tus álbumes y de los chats que traigas

journal.cli.importer.facebook.picturesmissing = fotos omitidas porque no se encontraron: { $value }

journal.cli.importer.facebook.picturesnone = dejarlas fuera

journal.cli.importer.facebook.picturesnoroom = no hay espacio suficiente para estas fotos en la computadora donde está tu diario. libera espacio o deja las fotos fuera.

journal.cli.importer.facebook.picturesonposts = traer copias pequeñas de las fotos de tus publicaciones y álbumes

journal.cli.importer.facebook.picturesover = fotos omitidas porque solo se pueden traer 20 de cada cinco minutos de publicaciones: { $value }

journal.cli.importer.facebook.picturesposts = traer copias pequeñas

journal.cli.importer.facebook.picturesunusable = fotos omitidas por ser demasiado grandes, animadas o ilegibles: { $value }

journal.cli.importer.facebook.place = lugar: { $value }

journal.cli.importer.facebook.post = publicación de Facebook

journal.cli.importer.facebook.reach = desde cuándo traer los chats de Messenger

journal.cli.importer.facebook.reachall = todo

journal.cli.importer.facebook.reachchoose = elige desde cuándo

journal.cli.importer.facebook.reachfive = los últimos 5 años

journal.cli.importer.facebook.reachnone = no traer chats

journal.cli.importer.facebook.reachone = el último año

journal.cli.importer.facebook.reachthree = los últimos 3 años

journal.cli.importer.facebook.reaction = reacción de Facebook

journal.cli.importer.facebook.reel = reel de Facebook

journal.cli.importer.facebook.several = este ZIP contiene más de una exportación de Facebook. importa cada exportación en su propio ZIP.

journal.cli.importer.facebook.small = incluir reacciones, nuevos amigos y grupos a los que te uniste

journal.cli.importer.facebook.smallfound = reacciones, nuevos amigos y grupos a los que te uniste que quedaron fuera: { $value }

journal.cli.importer.facebook.span = fechas en esta exportación: { $value }

journal.cli.importer.facebook.story = historia de Facebook

journal.cli.importer.facebook.trash = publicaciones en tu papelera de Facebook que quedaron fuera: { $value }

journal.cli.importer.facebook.twoyou = chat que quedó fuera porque dos personas en él tienen tu nombre: { $value }

journal.cli.importer.facebook.undated = elementos que quedaron fuera porque no tienen una fecha utilizable: { $value }

journal.cli.importer.facebook.unnamed = chat sin nombre

journal.cli.importer.facebook.unreadable = no se pudieron leer estos archivos: { $value }

journal.cli.importer.facebook.unrecognized = elementos que quedaron fuera porque el diario todavía no puede leerlos: { $value }

journal.cli.importer.facebook.unsent = mensajes anulados, quedaron fuera: { $value }

journal.cli.importer.facebook.upcoming = eventos que aún no han ocurrido y quedaron fuera: { $value }. importa una exportación posterior para agregarlos.

journal.cli.importer.facebook.who = ¿cuál de estos nombres es el tuyo en estos chats?

journal.cli.importer.facebook.whochoose = elige tu nombre

journal.cli.importer.facebook.whosure = { $value } (en todos los chats)

journal.cli.importer.facebook.with = personas etiquetadas: { $value }

journal.cli.importer.facebook.wordless = mensajes sin palabras, como fotos y stickers, quedaron fuera: { $value }

journal.cli.importer.facebook.yourname = tu nombre en estos chats: { $value }

journal.cli.setup.retarget.config.unreadable = no se pudo leer la configuración guardada del diario: { $error }

journal.cli.setup.retarget.rollback.failed = la configuración inicial falló y no se pudo restaurar la asociación guardada anterior del diario: { $error }

journal.cli.think.argument.integer = argumento { $option }: valor entero no válido

journal.cli.think.argument.unknown = argumentos no reconocidos: { $argument }

journal.cli.think.argument.value = la opción { $option } requiere un valor

journal.cli.think.error = { $command }: { $message }

journal.cli.think.help = uso: { $syntax }

journal.cli.think.host.sense.missing = el ejecutor de Sense alojado no está disponible

journal.cli.think.sense.conflict = { $sense_batch_flag } es incompatible con { $options }

journal.cli.think.sense.day = { $sense_batch_flag } requiere { $day_flag }

journal.cli.think.updated.conflict = { $updated_flag } es incompatible con { $options }

journal.cli.think.usage.error = uso: { $syntax }{ $line_break }{ $command }: error: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } es incompatible con { $segment_flag }, { $segments_flag } y { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } requiere { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } requiere { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } es incompatible con { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } y { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } requiere { $day_flag } y no se puede combinar con otro modo de razonamiento

journal.cli.think.validation.facet.requires.activity = { $facet_flag } requiere { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } es incompatible con { $segments_flag } y { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } requiere { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 no funciona con varios procesos de { $segments_flag }; usa un valor positivo para { $jobs_flag } o indica { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } no se puede combinar con { $activity_flag }

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } es incompatible con { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } requiere { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } requiere { $day_flag } y { $segment_flag } y no se puede combinar con otro modo de razonamiento

journal.cli.think.validation.retry.unit = { $retry_unit_flag } requiere { $day_flag } y { $retry_cause_flag } sin otro modo de razonamiento

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } debe estar entre 1 y 32

journal.cli.think.validation.segments.incompatible = { $segments_flag } es incompatible con { $segment_flag } y { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } es incompatible con { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } y { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } es incompatible con { $segment_flag }, { $segments_flag }, { $activity_flag } y { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } requiere una solicitud diaria desde cero

journal.cli.think.plan.activity.count = segmentos: { $segments }

journal.cli.think.plan.activity.empty = Ningún agente coincide con el tipo de actividad '{ $kind }'

journal.cli.think.plan.activity.heading =
    { $operation ->
        [refresh] Día { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (actualizar)
       *[ordinary] Día { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
    }

journal.cli.think.plan.activity.missing = No se encontró la actividad: { $activity } en la faceta '{ $facet }' el { $day }

journal.cli.think.plan.activity.type = tipo:     { $kind }

journal.cli.think.plan.cadence = Día { $day } — agentes de cadencia

journal.cli.think.plan.cadence.fire = { $segments ->
        [one] { $activities ->
            [one] ejecutar  { $name } — intervalo: { $segments } segmento, { $activities } actividad
            [many] ejecutar  { $name } — intervalo: { $segments } segmento, { $activities } actividades
           *[other] ejecutar  { $name } — intervalo: { $segments } segmento, { $activities } actividades
        }
        [many] { $activities ->
            [one] ejecutar  { $name } — intervalo: { $segments } segmentos, { $activities } actividad
            [many] ejecutar  { $name } — intervalo: { $segments } segmentos, { $activities } actividades
           *[other] ejecutar  { $name } — intervalo: { $segments } segmentos, { $activities } actividades
        }
       *[other] { $activities ->
            [one] ejecutar  { $name } — intervalo: { $segments } segmentos, { $activities } actividad
            [many] ejecutar  { $name } — intervalo: { $segments } segmentos, { $activities } actividades
           *[other] ejecutar  { $name } — intervalo: { $segments } segmentos, { $activities } actividades
        }
    }

journal.cli.think.plan.cadence.idle = no-op { $name } — no hay trabajo nuevo desde la última ejecución de cadencia

journal.cli.think.plan.cadence.skip = omitir  { $name } — el intervalo todavía no se cumple ({ $seconds } s < { $minutes } min)

journal.cli.think.plan.day = Día { $day }

journal.cli.think.plan.day.refresh = Día { $day } (actualizar)

journal.cli.think.plan.day.segment = Día { $day } segmento { $segment }

journal.cli.think.plan.day.segment.refresh = Día { $day } segmento { $segment } (actualizar)

journal.cli.think.plan.empty.cadence = No hay indicaciones para la programación: { $cadence }

journal.cli.think.plan.empty.weekly = No hay indicaciones para la programación: { $weekly }

journal.cli.think.plan.flush = Día { $day } { $flush_flag } segmento { $segment }

journal.cli.think.plan.flush.empty = Ningún agente elegible para flush

journal.cli.think.plan.flush.talent =
    { $kind ->
        [generate] gen  { $name }
       *[agent] agent  { $name }
    }

journal.cli.think.plan.idle = segmentos inactivos: escribir solo stubs (a menos que { $refresh_flag })

journal.cli.think.plan.orchestrator = orquestador de Sense (lineal):

journal.cli.think.plan.post.indexer = Fase posterior: { $command }

journal.cli.think.plan.post.stats = Fase posterior: { $command }

journal.cli.think.plan.pre = Fase previa:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = Prioridad { $priority }:

journal.cli.think.plan.reprocess =
    { $count ->
        [one] Día { $day } — reprocesar { $count } segmento
        [many] Día { $day } — reprocesar { $count } segmentos
       *[other] Día { $day } — reprocesar { $count } segmentos
    }

journal.cli.think.plan.schedule.empty = No hay indicaciones para la programación: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = omitir { $name } — sin actividad: { $facets }

journal.cli.think.plan.state = máquina de estados de la actividad: actualizaciones por segmento

journal.cli.think.plan.step.entities = { $presence ->
        [existing] { $step }. { $name } ({ $kind }/{ $format }) (ya existe) — siempre si el segmento tiene actividad
        [new] { $step }. { $name } ({ $kind }/{ $format }) (nuevo) — siempre si el segmento tiene actividad
       *[plain] { $step }. { $name } ({ $kind }/{ $format }) — siempre si el segmento tiene actividad
    }

journal.cli.think.plan.step.possible = { $presence ->
        [existing] { $step }. { $name } ({ $kind }/{ $format }) (ya existe) — si hay una transcripción del habla (nunca bloquea el segmento)
        [new] { $step }. { $name } ({ $kind }/{ $format }) (nuevo) — si hay una transcripción del habla (nunca bloquea el segmento)
       *[plain] { $step }. { $name } ({ $kind }/{ $format }) — si hay una transcripción del habla (nunca bloquea el segmento)
    }

journal.cli.think.plan.step.screen =
    { $presence ->
        [existing] { $step }. { $name } ({ $kind }/{ $format }) (ya existe) — si { $recommend_screen_record }
        [new] { $step }. { $name } ({ $kind }/{ $format }) (nuevo) — si { $recommend_screen_record }
       *[plain] { $step }. { $name } ({ $kind }/{ $format }) — si { $recommend_screen_record }
    }

journal.cli.think.plan.step.sense =
    { $presence ->
        [existing] { $step }. { $name } ({ $kind }/{ $format }) (ya existe) — obligatorio
        [new] { $step }. { $name } ({ $kind }/{ $format }) (nuevo) — obligatorio
       *[plain] { $step }. { $name } ({ $kind }/{ $format }) — obligatorio
    }

journal.cli.think.plan.step.speaker.voices = { $presence ->
        [existing] { $step }. { $name } ({ $kind }/{ $format }) (ya existe), si hay vectores de audio
        [new] { $step }. { $name } ({ $kind }/{ $format }) (nuevo), si hay vectores de audio
       *[plain] { $step }. { $name } ({ $kind }/{ $format }), si hay vectores de audio
    }

journal.cli.think.plan.table.facet =
    { $row ->
        [generator_existing] gen  { $name }/{ $facet } (ya existe)
        [generator_new] gen  { $name }/{ $facet } (nuevo)
        [generator_plain] gen  { $name }/{ $facet }
        [agent_existing] agent  { $name }/{ $facet } (ya existe)
        [agent_new] agent  { $name }/{ $facet } (nuevo)
       *[agent_plain] agent  { $name }/{ $facet }
    }

journal.cli.think.plan.table.talent =
    { $row ->
        [generator_existing] gen  { $name } (ya existe)
        [generator_new] gen  { $name } (nuevo)
        [generator_plain] gen  { $name }
        [agent_existing] agent  { $name } (ya existe)
        [agent_new] agent  { $name } (nuevo)
       *[agent_plain] agent  { $name }
    }

journal.cli.think.plan.total =
    { $total ->
        [one] Total: { $total } agente
        [many] Total: { $total } agentes
       *[other] Total: { $total } agentes
    }

journal.cli.think.plan.weekly = Día { $day } — agentes semanales

journal.cli.think.sense.complete = Procesamiento por lotes finalizado

journal.cli.think.sense.day.missing = No se encontró el directorio del día: { $path }

journal.cli.think.sense.deferred = { $quantity ->
        [one] Procesamiento por lotes aplazado: { $deferred } de { $ran } manejador en espera; se volverá a intentar procesar los archivos pendientes
        [many] Procesamiento por lotes aplazado: { $deferred } de { $ran } manejadores en espera; se volverá a intentar procesar los archivos pendientes
       *[other] Procesamiento por lotes aplazado: { $deferred } de { $ran } manejadores en espera; se volverá a intentar procesar los archivos pendientes
    }

journal.cli.think.sense.files = { $quantity ->
        [one] Se encontró { $count } archivo pendiente de procesar ({ $extensions })
        [many] Se encontraron { $count } archivos pendientes de procesar ({ $extensions })
       *[other] Se encontraron { $count } archivos pendientes de procesar ({ $extensions })
    }

journal.cli.think.sense.nothing = No se encontraron archivos sin procesar en { $path }

journal.cli.think.sense.processing.day = { $quantity ->
        [one] Procesando archivos del día { $day } con { $jobs } trabajo en paralelo
        [many] Procesando archivos del día { $day } con { $jobs } trabajos en paralelo
       *[other] Procesando archivos del día { $day } con { $jobs } trabajos en paralelo
    }

journal.cli.think.sense.processing.segment = { $quantity ->
        [one] Procesando archivos del día { $day } (segmento: { $segment }) con { $jobs } trabajo en paralelo
        [many] Procesando archivos del día { $day } (segmento: { $segment }) con { $jobs } trabajos en paralelo
       *[other] Procesando archivos del día { $day } (segmento: { $segment }) con { $jobs } trabajos en paralelo
    }

journal.cli.think.outcome.completed = { $command }: { $count } completados

journal.cli.think.outcome.failed = { $command }: { $count } fallidos

journal.cli.think.reprocess.record = no se pudo registrar el resultado del reproceso: { $error }

journal.cli.think.activity.blocked = actividad bloqueada

journal.cli.think.activity.body.data = esta actividad proviene de un entrenamiento de { $provider } y contiene datos del cuerpo; no pasa por ningún otro procesamiento.

journal.cli.think.activity.malformed = la declaración de la faceta está mal formada. corrígela y luego reintenta con { $reactivate_flag }.

journal.cli.think.activity.missing = falta la faceta de destino. después de restaurar su declaración, reintenta con { $reactivate_flag }; si no, reclasifica el segmento de origen.

journal.cli.think.activity.muted.blocked = la faceta de destino está silenciada. desactiva el silencio y luego reintenta la actividad bloqueada con { $reactivate_flag }.

journal.cli.think.activity.muted.retry = la faceta de destino está silenciada. deja de silenciarla para reanudar el procesamiento de la actividad.

journal.cli.think.activity.owner.field.held = la persona propietaria del diario bloqueó los resultados de la actividad

journal.cli.think.activity.pending = reintento de actividad pendiente

journal.cli.think.activity.read.blocked = no se pudo leer la declaración de la faceta. después de restaurar el acceso, reintenta la actividad bloqueada con { $reactivate_flag }.

journal.cli.think.activity.read.retry = no se pudo leer la declaración de la faceta. se reintentará procesar la actividad automáticamente.

journal.cli.think.activity.record.missing = no existe un registro de actividad para esta clasificación. después de corregir la declaración, reprocesa el segmento de origen.

journal.cli.think.activity.replaced = se reemplazó la faceta de destino. reclasifica el segmento de origen; un resultado anterior no se puede aplicar al reemplazo.

journal.cli.think.activity.settled = { $facet }/{ $activity } finalizada: viene de un entrenamiento de { $provider }; son datos del cuerpo y no se procesan más.

journal.cli.think.activity.routing = corrige la declaración y luego reprocesa este segmento de origen.

journal.cli.think.daily.blockers.more = { $names }, +{ $count } más

journal.cli.think.daily.incomplete = { $units ->
        [one] { $blockers ->
            [one] { $phase } ({ $units } unidad diaria sin finalizar; { $blockers } bloqueo de segmento pendiente{ $details })
            [many] { $phase } ({ $units } unidad diaria sin finalizar; { $blockers } bloqueos de segmentos pendientes{ $details })
           *[other] { $phase } ({ $units } unidad diaria sin finalizar; { $blockers } bloqueos de segmentos pendientes{ $details })
        }
        [many] { $blockers ->
            [one] { $phase } ({ $units } unidades diarias sin finalizar; { $blockers } bloqueo de segmento pendiente{ $details })
            [many] { $phase } ({ $units } unidades diarias sin finalizar; { $blockers } bloqueos de segmentos pendientes{ $details })
           *[other] { $phase } ({ $units } unidades diarias sin finalizar; { $blockers } bloqueos de segmentos pendientes{ $details })
        }
       *[other] { $blockers ->
            [one] { $phase } ({ $units } unidades diarias sin finalizar; { $blockers } bloqueo de segmento pendiente{ $details })
            [many] { $phase } ({ $units } unidades diarias sin finalizar; { $blockers } bloqueos de segmentos pendientes{ $details })
           *[other] { $phase } ({ $units } unidades diarias sin finalizar; { $blockers } bloqueos de segmentos pendientes{ $details })
        }
    }

journal.cli.think.daily.incomplete.record = { $phase } (unidades diarias sin finalizar: { $units }; bloqueos de segmentos pendientes: { $blockers }{ $details })

journal.cli.think.log.name.answers = respuestas sobre nombres: { $answers } modificadas, { $judged } actividades reevaluadas, { $changed } con cambios, { $waiting } en espera

journal.cli.think.log.provider =
    { $left ->
        [one] el proveedor de razonamiento no está disponible; { $left } segmento espera la próxima ejecución
        [many] el proveedor de razonamiento no está disponible; { $left } segmentos esperan la próxima ejecución
       *[other] el proveedor de razonamiento no está disponible; { $left } segmentos esperan la próxima ejecución
    }

journal.cli.think.preflight.disk = El disco de tu diario se quedó sin espacio ({ $detail }). Libera espacio en ese disco y vuelve a iniciar tu diario.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; usa la ejecución supervisada o cierra ese proceso normalmente

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; usa la ejecución supervisada o cierra el proceso actual normalmente

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.plan.cadence.fire.record = ejecutar  { $name } — intervalo: segmentos: { $segments }, actividades: { $activities }

journal.cli.think.plan.reprocess.record = Día { $day } — reprocesar { $count } segmentos

journal.cli.think.plan.total.record = Total: { $total } agentes

journal.cli.think.retry.activity.changed = cambió el permiso para reintentar la actividad

journal.cli.think.retry.activity.released = la actividad ya no está apartada

journal.cli.think.retry.daily.changed = cambió el permiso del reintento diario

journal.cli.think.retry.daily.missing = falta el permiso diario

journal.cli.think.retry.daily.released = la unidad diaria ya no está retenida

journal.cli.think.retry.daily.terminal.missing = falta el registro de cierre diario

journal.cli.think.retry.daily.unresolved = el reintento diario sigue sin resolver

journal.cli.think.retry.daily.unused = el escritor diario no consumió el permiso de reintento

journal.cli.think.retry.day.mismatch = el día del reintento no coincide

journal.cli.think.retry.evidence.missing = falta la evidencia del reintento

journal.cli.think.retry.permission.changed = cambió el permiso de reintento

journal.cli.think.retry.raw.released = la salida nativa ya no está retenida

journal.cli.think.retry.segment.changed = cambió el permiso para reintentar el segmento

journal.cli.think.activity.retry.identity = no coincide la identidad del trabajo de actividad

journal.cli.think.activity.retry.kind = no es trabajo de actividad

journal.cli.think.activity.retry.muted = la faceta de la actividad está silenciada

journal.cli.think.log.budget = el resultado de think supera el tamaño máximo de una entrada del registro operativo

journal.cli.think.log.day.format = el día debe ser { $date_format }

journal.cli.think.log.day.local = día local no válido

journal.cli.think.log.failed = falló el registro de ejecución de think { $path }: { $detail }

journal.cli.think.log.failure.lock = bloqueo de errores inválido en el registro de ejecución de think

journal.cli.think.log.lock = se invalidó el bloqueo del registro de ejecución de think

journal.cli.think.log.reconciliation = falló la conciliación del reintento: { $error }

journal.cli.think.priority.environment = prioridad de trabajo no válida: { $error }

journal.cli.think.priority.syntax = prioridad de trabajo no válida; se esperaba un nivel del 1 al 6 y la hora de origen

journal.cli.think.cancelled = se canceló el razonamiento

journal.cli.think.repair.segment.missing = falta el segmento de reparación

journal.cli.think.sense.error.delete = no se pudo eliminar { $path }: { $error }

journal.cli.think.sense.error.deleted.dirty = el reproceso quitó { $path } pero no guardó la marca de reproceso del día { $day }: { $detail }

journal.cli.think.sense.error.failed = fallaron { $failed } de { $ran } ejecuciones

journal.cli.think.sense.error.held = la concesión del lote de sense para el día { $day } la tiene otro proceso

journal.cli.think.sense.error.join = El proceso de Sense no terminó correctamente

journal.cli.think.sense.error.lease = error de la concesión del lote de sense: { $error }

journal.cli.think.sense.error.runtime = entorno de ejecución de callosum para el lote no disponible

journal.cli.think.sense.error.scan = no se pudo examinar { $path }: { $error }

journal.cli.think.sense.error.timeout = se agotó el tiempo del lote de sense después de { $duration }

journal.cli.think.sense.refused = se denegó el lote de sense: { $reason }

journal.cli.think.sense.retry.changed = cambiaron las entradas del reintento nativo

journal.cli.think.sense.retry.handler = manejador de reintento nativo desconocido

journal.cli.think.sense.retry.kind = el reintento no es análisis nativo

journal.cli.think.sense.retry.mismatch = el manejador del fallo nativo no coincide con su fuente

journal.cli.think.wait.cortex = falló la espera de cortex: { $error }

journal.cli.think.wait.failed = falló la espera: { $error }

journal.cli.think.health.day.invalid = día no válido { $day }; se esperaba { $date_format }

journal.cli.think.health.directory = no se puede leer el directorio { $path }: { $detail }

journal.cli.think.health.marker = error del marcador de estado: { $detail }

journal.cli.think.health.marker.atomic = no se pudo publicar el marcador de estado: { $error }

journal.cli.think.health.marker.fingerprint = no se pudo leer la huella del marcador de estado: { $detail }

journal.cli.think.health.marker.io = falló la E/S del marcador de estado en { $path }: { $error }

journal.cli.think.health.marker.lock = no se pudo obtener el bloqueo del marcador de estado: { $error }

journal.cli.think.health.marker.malformed = el marcador de estado está mal formado: { $path }

journal.cli.think.health.metadata = no se pueden leer los metadatos del archivo { $path }: { $detail }

journal.cli.think.health.read = error de E/S del diario: { $detail }

journal.cli.think.health.source = error de fuente del registro de estado: { $detail }

journal.cli.think.phase.exit = código de salida { $code }

journal.cli.think.phase.segment.prerequisites = cambiaron los prerrequisitos del segmento

journal.cli.think.activity.day.missing = falta el archivo del día de la actividad: { $path }

journal.cli.think.activity.row.missing = falta la fila de la actividad: { $path }

journal.cli.think.health.progress.unreadable = el progreso del segmento contiene registros ilegibles

journal.cli.think.intent.gone = la solicitud destructiva ya no está en espera

journal.cli.think.retry.talent.disabled = el talento retenido ya no está activado

journal.cli.think.retry.talent.dispatch = no se pudo enviar a ejecutar el talento retenido

journal.cli.think.retry.talent.segment.missing = el segmento ya no existe

journal.cli.think.retry.talent.skipped = no se pudo reintentar el talento retenido

journal.cli.think.activity.state = no se guardó el estado de la actividad: { $error }

journal.cli.think.activity.state.segment = { $segment }: no se guardó el estado de la actividad: { $error }

journal.cli.think.activity.work.pending = trabajo de actividad pendiente: { $failures }

journal.cli.think.health.marker.stream = el marcador de estado del flujo está mal formado

journal.cli.think.phase.daily.prerequisites = el trabajo diario está en espera de los prerrequisitos de su segmento

journal.cli.think.settle.save = no se guardó el estado de consolidación de actividad: { $error }

journal.cli.think.markdown.entities = Entidades de Sense

journal.cli.think.markdown.objects = Objetos

journal.cli.think.markdown.partial.input = No cupo toda la entrada. Este resultado se escribió usando solo la parte que cupo.

journal.cli.think.markdown.partial.story = Esta historia, y todo lo guardado con ella, se escribió a partir de una parte de la actividad, no de toda.

journal.cli.think.markdown.quotes = Citas

journal.cli.think.markdown.speaker = Hablante { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · terminal

journal.cli.think.markdown.terminal.notice = texto mostrado en tu terminal. esto indica qué estaba visible, no qué leíste, escribiste o hiciste. las contraseñas y otros secretos se ocultan en la medida de lo posible; lo que dejas fuera de las descripciones de pantalla no se quita de este texto.

journal.cli.think.markdown.topics = Temas

journal.cli.think.markdown.object.both =
    { $frames ->
        [one] { $photos ->
            [one] { $class }: en { $frames } fotograma y { $photos } foto
            [many] { $class }: en { $frames } fotograma y { $photos } fotos
           *[other] { $class }: en { $frames } fotograma y { $photos } fotos
        }
        [many] { $photos ->
            [one] { $class }: en { $frames } fotogramas y { $photos } foto
            [many] { $class }: en { $frames } fotogramas y { $photos } fotos
           *[other] { $class }: en { $frames } fotogramas y { $photos } fotos
        }
       *[other] { $photos ->
            [one] { $class }: en { $frames } fotogramas y { $photos } foto
            [many] { $class }: en { $frames } fotogramas y { $photos } fotos
           *[other] { $class }: en { $frames } fotogramas y { $photos } fotos
        }
    }

journal.cli.think.markdown.object.both.maximum =
    { $frames ->
        [one] { $photos ->
            [one] { $class }: en { $frames } fotograma y { $photos } foto, hasta { $most } a la vez
            [many] { $class }: en { $frames } fotograma y { $photos } fotos, hasta { $most } a la vez
           *[other] { $class }: en { $frames } fotograma y { $photos } fotos, hasta { $most } a la vez
        }
        [many] { $photos ->
            [one] { $class }: en { $frames } fotogramas y { $photos } foto, hasta { $most } a la vez
            [many] { $class }: en { $frames } fotogramas y { $photos } fotos, hasta { $most } a la vez
           *[other] { $class }: en { $frames } fotogramas y { $photos } fotos, hasta { $most } a la vez
        }
       *[other] { $photos ->
            [one] { $class }: en { $frames } fotogramas y { $photos } foto, hasta { $most } a la vez
            [many] { $class }: en { $frames } fotogramas y { $photos } fotos, hasta { $most } a la vez
           *[other] { $class }: en { $frames } fotogramas y { $photos } fotos, hasta { $most } a la vez
        }
    }

journal.cli.think.markdown.object.frames =
    { $frames ->
        [one] { $class }: en { $frames } fotograma
        [many] { $class }: en { $frames } fotogramas
       *[other] { $class }: en { $frames } fotogramas
    }

journal.cli.think.markdown.object.frames.maximum =
    { $frames ->
        [one] { $class }: en { $frames } fotograma, hasta { $most } a la vez
        [many] { $class }: en { $frames } fotogramas, hasta { $most } a la vez
       *[other] { $class }: en { $frames } fotogramas, hasta { $most } a la vez
    }

journal.cli.think.markdown.object.photos =
    { $photos ->
        [one] { $class }: en { $photos } foto
        [many] { $class }: en { $photos } fotos
       *[other] { $class }: en { $photos } fotos
    }

journal.cli.think.markdown.object.photos.maximum =
    { $photos ->
        [one] { $class }: en { $photos } foto, hasta { $most } a la vez
        [many] { $class }: en { $photos } fotos, hasta { $most } a la vez
       *[other] { $class }: en { $photos } fotos, hasta { $most } a la vez
    }

journal.cli.think.markdown.partial.counts = Se omitió: { $details }

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.sense.entities = ### Entidades

journal.cli.think.markdown.sense.facets = ### Facetas

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **Hablantes:** { $names }

journal.cli.think.retry.raw.coordinate.invalid = coordenada de reintento nativo no válida

journal.cli.think.retry.raw.coordinate.utf8 = coordenada de reintento no UTF8

journal.cli.think.retry.raw.fingerprint.invalid = la huella de la entrada del fallo nativo está malformada

journal.cli.think.retry.raw.handler.missing = el fallo nativo no tiene manejador

journal.cli.think.retry.raw.header.incomplete = el encabezado de procesamiento nativo está incompleto

journal.cli.think.retry.raw.header.kind = el encabezado de procesamiento nativo no es un objeto

journal.cli.think.retry.raw.kind = no es análisis nativo

journal.cli.think.retry.raw.parent.missing = la salida nativa no tiene directorio superior

journal.cli.think.retry.raw.permission.unused = el escritor nativo no consumió el permiso de reintento

journal.cli.think.retry.raw.receipt.changed = cambió la constancia de cierre del procesamiento nativo

journal.cli.think.retry.raw.receipt.missing = falta la constancia de cierre del procesamiento nativo

journal.cli.think.retry.raw.receipt.unpublished = el proceso nativo no publicó la constancia de cierre de este reintento

journal.cli.think.retry.raw.receipt.unreadable = la constancia de cierre del procesamiento nativo es ilegible

journal.cli.think.retry.raw.record.malformed = el registro de procesamiento nativo está malformado

journal.cli.think.retry.raw.schema.unknown = el esquema de procesamiento nativo no se reconoce

journal.cli.think.retry.raw.source.invalid = el fallo nativo no tiene un nombre de archivo de origen seguro

journal.cli.think.retry.raw.source.mismatch = la fuente del fallo nativo no coincide con su salida

journal.cli.think.activity.fingerprint.failed = no se puede calcular la huella de las entradas de la actividad

journal.cli.think.activity.repair.required = requiere reparación

journal.cli.think.activity.work.malformed = trabajo de actividad mal formado: { $path }

journal.cli.think.activity.work.running = la entrada anterior de la actividad sigue en ejecución

journal.cli.think.activity.work.unreadable = no se puede leer el trabajo de actividad { $path }: { $error }

journal.cli.think.activity.work.version = versión de trabajo de actividad no admitida

journal.cli.think.daily.inputs.changed = la entrada en bruto cambió durante el procesamiento del día completo

journal.cli.think.daily.location.packet = no hay un paquete guardado para reutilizar la ubicación del día

journal.cli.think.daily.location.read = no se pudo leer la ubicación diaria

journal.cli.think.daily.snapshot.changed = la evidencia diaria cambió antes de la preparación

journal.cli.think.daily.snapshot.changed.after = la evidencia diaria o el contrato cambió durante la preparación

journal.cli.think.daily.snapshot.freeze = preparación de la entrada diaria: { $error }

journal.cli.think.daily.snapshot.parent = el directorio raíz del talento no tiene directorio superior

journal.cli.think.daily.snapshot.removed = se quitó el talento diario durante la preparación

journal.cli.think.routing.log.malformed = no se pudo leer la recuperación de enrutamiento: registros de estado mal formados

journal.cli.think.routing.source.invalid = la fuente de enrutamiento conservada no es válida

journal.cli.think.segment.ambiguous =
    { $count ->
        [one] segmento ambiguo { $day }/{ $segment }: { $count } flujo comparte este nombre
        [many] segmento ambiguo { $day }/{ $segment }: { $count } flujos comparten este nombre
       *[other] segmento ambiguo { $day }/{ $segment }: { $count } flujos comparten este nombre
    }

journal.cli.think.sense.config.concurrency = sense: valor no válido para { $handler }.{ $setting }; se usa 1

journal.cli.think.sense.config.read = sense: configuración del diario no disponible: { $error }

journal.cli.think.sense.config.runtime = sense: valor no válido para { $handler }.{ $setting }; se usa { $seconds } s

journal.cli.think.sense.priority.encoding = { $variable } contiene UTF-8 no válido

journal.cli.think.sense.worker.authority = la autorización de inicio de { $handler } no estaba bajo gestión

journal.cli.think.sense.worker.deferred = aplazado (código { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } terminó con código { $code }

journal.cli.think.sense.worker.failed = falló (código { $code })

journal.cli.think.sense.worker.launch = falló el arranque de { $handler }

journal.cli.think.sense.worker.log.tail = sense: diagnóstico del manejador log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: diagnóstico del manejador log={ $log } ilegible: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } salió con código 0 pero dejó la salida incompleta (análisis incompleto): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } salió con código 0 sin un archivo de salida regular: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } salió con código 0 pero dejó la salida incompleta ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } salió con código 0, pero no se pudo leer la salida { $path }: { $error }

journal.cli.think.sense.worker.pool = grupo de procesos de { $handler } no disponible

journal.cli.think.sense.worker.program.executable = falló current_exe del despachador de { $handler }: { $error }

journal.cli.think.sense.worker.program.missing = falta el despachador de { $handler }: { $path }

journal.cli.think.sense.worker.program.nonexecutable = el despachador de { $handler } no es ejecutable: { $path }

journal.cli.think.sense.worker.program.nonregular = el despachador de { $handler } no es un archivo: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: quedaron procesos sin terminar handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: falló la terminación gestionada handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout después de { $seconds } s

journal.cli.think.sense.worker.watchdog = falló el watchdog o la espera del proceso

journal.cli.think.updated.capability = la puesta al día no está disponible en esta plataforma

journal.cli.think.updated.io = falló la E/S de puesta al día en { $path }: { $error }

journal.cli.think.updated.marker = error del marcador de puesta al día: { $error }

journal.cli.think.updated.path = error de la ruta del diario en la puesta al día: { $error }

journal.cli.think.updated.state = el estado de puesta al día tiene un formato incorrecto: { $detail }

journal.cli.think.sense.interrupted.write = no se pudo registrar el evento { $event } en { $path }: { $error }

journal.cli.think.sense.lease.skip = La concesión del lote de Sense para { $day } está ocupada; se omite el recorrido

journal.cli.think.sense.worker.launch.failed = sense: falló el inicio de { $handler }: { $error }

journal.cli.think.log.activity.join = { $command }: { $day }/{ $segment } tardío se unió a su actividad abierta

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } no avanza el estado en vivo de la actividad

journal.cli.think.log.activity.replay = { $command }: { $day }/{ $segment } llegó tarde y se reprocesa con el día de su flujo

journal.cli.think.log.activity.turn = avanzando el estado de la actividad de { $stream } sin su turno: { $error }

journal.cli.think.log.cadence.read = No se pudo cargar el estado de cadencia: { $error }

journal.cli.think.log.cadence.set.aside = No se pudo cargar el estado de cadencia: se apartó el archivo dañado

journal.cli.think.log.daily.search = no se pudo inspeccionar el trabajo de búsqueda antes del razonamiento diario: { $error }

journal.cli.think.log.display.metadata = no se pudieron guardar los metadatos de visualización de { $path }: { $error }

journal.cli.think.log.held.release = no se pudo liberar { $name } de la retención para { $segment }: { $error }

journal.cli.think.log.segment.turn = razonamiento de { $day }/{ $segment } sin su turno: { $error }

journal.cli.think.log.provider.record = el proveedor de razonamiento no está disponible; { $left } segmentos esperan la próxima ejecución

journal.cli.transcribe.batch.day = { $count ->
        [one] { $verb }: no se pudo leer { $count } día
        [many] { $verb }: no se pudieron leer { $count } días
       *[other] { $verb }: no se pudieron leer { $count } días
    }

journal.cli.transcribe.batch.day.record = { $verb }: días que no se pudieron leer: { $count }

journal.cli.transcribe.batch.failed = transcripción: fallos: { $failed }

journal.cli.transcribe.config.backend = valor no válido para { $key } en la configuración del diario; opciones: { $backends }

journal.cli.transcribe.file.failed = { $file }: falló la transcripción ({ $reason }); detalles: { $output }

journal.cli.transcribe.owner.running = tu diario está en marcha y transcribe las grabaciones por sí mismo. en su lugar, importa la grabación con '{ $import }'.

journal.cli.transcribe.owner.stopped = tu diario está detenido. inícialo con '{ $up }' y luego importa la grabación con '{ $import }'. tu diario la transcribe.

journal.cli.transcribe.summary = procesados: { $processed }, omitidos: { $skipped } (ya transcritos)

journal.cli.transcribe.summary.deferred = procesados: { $processed }, omitidos: { $skipped } (ya transcritos), aplazados: { $deferred } (proveedor no disponible todavía, se reintentará)

journal.cli.transcribe.summary.deferred.failed = procesados: { $processed }, omitidos: { $skipped } (ya transcritos), aplazados: { $deferred } (proveedor no disponible todavía, se reintentará), fallidos: { $failed }

journal.cli.transcribe.summary.failed = procesados: { $processed }, omitidos: { $skipped } (ya transcritos), fallidos: { $failed }

journal.cli.transcribe.feed.failure = no se pudieron añadir candidatos a hablante desde { $path }: { $detail }

journal.cli.transcribe.feed.parse = no se pudo analizar la transcripción: { $detail }

journal.cli.transcribe.feed.pool.lock = falló el bloqueo del conjunto de candidatos: { $detail }

journal.cli.transcribe.feed.pool.read = falló la lectura del conjunto de candidatos: { $detail }

journal.cli.transcribe.feed.pool.width = la dimensión del centroide del conjunto de candidatos no coincide

journal.cli.transcribe.feed.pool.write = falló la escritura del conjunto de candidatos: { $detail }

journal.cli.transcribe.feed.read = no se pudo leer la transcripción: { $detail }

journal.cli.transcribe.feed.unreadable = no se pudo leer la transcripción completa o las representaciones vectoriales

journal.cli.transcribe.audio.directory = El archivo de audio debe estar en un directorio de segmento ({ $pattern }), pero el directorio padre es: { $parent }

journal.cli.transcribe.audio.format = Formato de audio no admitido: { $extension }. Formatos admitidos: { $formats }

journal.cli.transcribe.audio.missing = No se encontró el archivo de audio.{ $line_break }  Ruta absoluta probada:           { $absolute }{ $line_break }  Ruta relativa al diario probada: { $relative }

journal.cli.transcribe.backend.choice = argumento { $backend_flag }: opción no válida: '{ $backend }' (elige entre { $choices })

journal.cli.transcribe.backend.duplicate = argumento { $backend_flag }: solo se puede especificar una vez

journal.cli.transcribe.claim.input.cancelled = se canceló la verificación de la entrada de procesamiento

journal.cli.transcribe.claim.input.changed.commit = la entrada de procesamiento cambió antes de la publicación

journal.cli.transcribe.claim.input.changed.open = la entrada de procesamiento cambió al abrir

journal.cli.transcribe.claim.input.changed.read = la entrada de procesamiento cambió al leer

journal.cli.transcribe.claim.input.no.attempt = no hay un intento de generar salida para esta entrada

journal.cli.transcribe.claim.input.not.file = la entrada de procesamiento no es un archivo regular

journal.cli.transcribe.claim.lock.invalid = entrada de bloqueo persistente no válida { $name }

journal.cli.transcribe.claim.lock.missing = falta el directorio padre del bloqueo persistente: { $path }

journal.cli.transcribe.claim.lock.mode = permisos de la entrada de bloqueo persistente: { $mode }, se esperaba 600: { $path }

journal.cli.transcribe.claim.lock.namespace = la entrada del bloqueo persistente cambió al adquirirlo: { $path }

journal.cli.transcribe.claim.lock.parent.changed = el directorio padre cambió al adquirir el bloqueo persistente: { $path }

journal.cli.transcribe.claim.parent.missing = falta el directorio padre

journal.cli.transcribe.claim.root.absent = la raíz del diario no existe

journal.cli.transcribe.claim.root.absolute = la ruta raíz del diario debe ser absoluta

journal.cli.transcribe.claim.root.ancestor = un directorio superior de la raíz canónica del diario no usa UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = la ruta raíz canónica del diario no es absoluta

journal.cli.transcribe.claim.root.changed = la fuente del diario cambió al abrirla

journal.cli.transcribe.claim.root.component = la raíz canónica del diario no tiene componente final

journal.cli.transcribe.claim.root.directory = la raíz del diario no es un directorio

journal.cli.transcribe.claim.root.invalid = raíz del diario no válida { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = raíz del diario no admitida { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = ninguno de estos intentos de generar salida abarca el segmento

journal.cli.transcribe.claim.target.name = falta el nombre del objetivo del bloqueo

journal.cli.transcribe.error.asset.absent = no se encontró el recurso no vacío { $asset } del modelo; se buscó en { $paths }

journal.cli.transcribe.error.asset.digest = el recurso { $asset } del modelo en { $path } tiene { $code_sha256 } { $actual }; se esperaba { $expected }

journal.cli.transcribe.error.asset.executable = no se pudo determinar el ejecutable actual: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } no ofrece el recurso no vacío { $asset } del modelo

journal.cli.transcribe.error.audio.budget = { $path } superó el límite de { $limit } muestras decodificadas

journal.cli.transcribe.error.audio.corrupt = entrada de audio corrupta { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = la entrada de audio está vacía: { $path }

journal.cli.transcribe.error.audio.ffmpeg = error de { $code_ffmpeg } para { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteración ({ $flushed } muestra recuperada; { $remaining } aún en el búfer)
        [many] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteración ({ $flushed } muestras recuperadas; { $remaining } aún en el búfer)
        *[other] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteración ({ $flushed } muestras recuperadas; { $remaining } aún en el búfer)
    }
    [many] { $flushed ->
        [one] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteraciones ({ $flushed } muestra recuperada; { $remaining } aún en el búfer)
        [many] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteraciones ({ $flushed } muestras recuperadas; { $remaining } aún en el búfer)
        *[other] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteraciones ({ $flushed } muestras recuperadas; { $remaining } aún en el búfer)
    }
    *[other] { $flushed ->
        [one] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteraciones ({ $flushed } muestra recuperada; { $remaining } aún en el búfer)
        [many] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteraciones ({ $flushed } muestras recuperadas; { $remaining } aún en el búfer)
        *[other] no se pudo vaciar por completo el remuestreador de { $path } tras { $iterations } iteraciones ({ $flushed } muestras recuperadas; { $remaining } aún en el búfer)
    }
}

journal.cli.transcribe.error.audio.io = error de { $code_i_o } para { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = frecuencia de muestreo de { $code_wav } no válida: { $rate }

journal.cli.transcribe.error.audio.samples = no se decodificaron muestras de audio de { $path }

journal.cli.transcribe.error.audio.sidecar.create = no se puede crear el sidecar { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = no se pudo sincronizar con el disco el sidecar { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.write = no se puede escribir el sidecar { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.stream = no hay flujo de audio en { $path }

journal.cli.transcribe.error.audio.wav.size =
    { $samples ->
        [one] los datos WAV son demasiado grandes para un campo { $riff_u32 }: { $samples } muestra
        [many] los datos WAV son demasiado grandes para un campo { $riff_u32 }: { $samples } muestras
       *[other] los datos WAV son demasiado grandes para un campo { $riff_u32 }: { $samples } muestras
    }

journal.cli.transcribe.error.backend.memory = no hay un backend { $code_stt } viable (memoria disponible: { $available }, mínimo local: { $floor })

journal.cli.transcribe.error.backend.platform = el backend { $code_stt } no está disponible en esta plataforma: { $backend }

journal.cli.transcribe.error.cancelled = se canceló la transcripción incrustada antes de la publicación

journal.cli.transcribe.error.claim = no se pudo reservar en exclusiva la transcripción de { $path }: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = el manejo de audio confidencial está desactivado

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = la vía confidencial bloquea el backend { $code_stt } { $backend }; el audio sin procesar debe quedarse en local

journal.cli.transcribe.error.confidential.failure = transcripción confidencial { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = el { $code_stt } alojado devolvió { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = el { $code_stt } alojado devolvió { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = falló la comprobación de admisión al procesamiento confidencial

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = el canal de atestación confidencial no está listo

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = el punto de conexión confidencial no tiene credencial

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = la vía confidencial no tiene un punto de conexión { $code_byo } confidencial

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = la vía confidencial ya no está activa

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = una entrada de palabra estaba en blanco

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = a una entrada de palabra le faltaba una clave obligatoria

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = a una entrada de palabra le faltaba `end`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = a una entrada de palabra le faltaba `start`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = a una entrada de palabra le faltaba `word`

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = una entrada de palabra no era un objeto

journal.cli.transcribe.error.confidential.word.contract = la respuesta del { $code_stt } alojado no respetó el formato detallado de { $code_json }: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = la respuesta no tenía un arreglo de palabras

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = la respuesta tenía texto, pero no marcas de tiempo por palabra

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = la respuesta no era un objeto

journal.cli.transcribe.error.confidential.word.response.was.not.json = la respuesta no era { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = el campo `{ $key }` de la palabra no era un número finito (se encontró { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = el { $code_json } del auxiliar no era un objeto

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = la respuesta del auxiliar tiene { $key } no válido

journal.cli.transcribe.error.coreml.helper.response.missing.key = a la respuesta del auxiliar le falta { $key }

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = a la respuesta del auxiliar le falta { $code_token_timings }

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = el auxiliar devolvió texto de la transcripción sin marcas de tiempo por token

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = no se obtuvieron palabras de las marcas de tiempo por token del auxiliar

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = el { $code_json } de la versión del auxiliar no era un objeto

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = a la respuesta de la versión del auxiliar le falta { $field }

journal.cli.transcribe.error.coreml.missing.stderr.pipe = falta la tubería { $code_stderr }

journal.cli.transcribe.error.coreml.missing.stdout.pipe = falta la tubería { $code_stdout }

journal.cli.transcribe.error.coreml.name.reader.panicked = el lector de { $name } sufrió un panic

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = el modelo { $code_parakeet } { $code_coreml } todavía no está instalado: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = el auxiliar de { $code_parakeet } terminó con { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = falta el auxiliar de { $code_parakeet }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = el auxiliar de { $code_parakeet } no es un archivo: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = el auxiliar de { $code_parakeet } no es ejecutable: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = se agotó el tiempo de espera del auxiliar de { $code_parakeet }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = se agotó el tiempo del auxiliar de { $code_parakeet } tras { $seconds } s

journal.cli.transcribe.error.coreml.publication.busy = el bloqueo de publicación de { $code_parakeet } { $code_coreml } está ocupado

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = la marca de tiempo del token debe ser un objeto

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = opciones de dispositivo admitidas: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } solo se admite en linux y windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = el auxiliar { $code_parakeet } todavía no está listo.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = la respuesta tiene texto, pero no marcas de tiempo por palabra

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = la marca de tiempo de la palabra contiene un valor numérico no válido

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = el texto de la marca de tiempo de la palabra estaba vacío

journal.cli.transcribe.error.input.inspect = no se pudo inspeccionar la entrada { $path }: { $detail }

journal.cli.transcribe.error.orphan = no se pudo quitar el { $code_npz } huérfano { $path }: { $detail }

journal.cli.transcribe.error.payload.parent = el destino de la transcripción no tiene directorio padre

journal.cli.transcribe.error.process.admission = no se autorizó el inicio del proceso alojado: { $reason }

journal.cli.transcribe.error.process.capability = función no disponible en este sistema: { $needed }

journal.cli.transcribe.error.process.command = no se puede lanzar un comando vacío

journal.cli.transcribe.error.process.confirm = falló la confirmación después de iniciar el proceso con pid { $pid }: { $error }

journal.cli.transcribe.error.process.explicit = esta autorización no está declarada como no administrada

journal.cli.transcribe.error.process.identity = no se pudo obtener la identidad del proceso con pid { $pid } desde su inicio

journal.cli.transcribe.error.process.log = no se pudo preparar el registro operativo: { $error }

journal.cli.transcribe.error.process.output = la salida del proceso hijo no está disponible

journal.cli.transcribe.error.process.spawn = no se pudo lanzar el proceso hijo: { $error }

journal.cli.transcribe.error.process.terminate = no se pudo terminar el proceso hijo: { $error }

journal.cli.transcribe.error.process.unowned.reason = el motivo de { $code_explicitlyunowned } no puede estar vacío

journal.cli.transcribe.error.speaker.analysis = falló el análisis de hablante: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = un enunciado de la transcripción completa no tiene un { $field } válido

journal.cli.transcribe.error.terminal.payload = no se pudieron preparar los datos del resultado final: { $detail }

journal.cli.transcribe.error.terminal.payload.path = no se pudieron preparar o quitar los datos finales { $path }: { $detail }

journal.cli.transcribe.error.terminal.request = no se pudo serializar la solicitud de escritura del resultado final: { $detail }

journal.cli.transcribe.error.transcript.payload = no se pudieron preparar los datos de la transcripción: { $detail }

journal.cli.transcribe.error.transcript.payload.path = no se pudieron preparar o quitar los datos de la transcripción { $path }: { $detail }

journal.cli.transcribe.error.transcript.request = no se pudo serializar la solicitud de escritura de la transcripción: { $detail }

journal.cli.transcribe.error.vad.contract.exit = error en el contrato del auxiliar { $code_vad } (código { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = error en el contrato del auxiliar { $code_vad } (código { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = error en el contrato del auxiliar { $code_vad } (sin código de salida): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = error en el contrato del auxiliar { $code_vad } (sin código de salida): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = no se pudo crear el directorio de entrada de { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = no se pudo quitar el directorio de entrada de { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = no se pudo quitar el directorio de entrada de { $code_vad }: la entrada sigue en uso

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = no se pudo enviar la solicitud de { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = no se pudo serializar la solicitud de { $code_vad }: { $error }

journal.cli.transcribe.error.vad.error.empty = la respuesta de error de { $code_vad } estaba vacía

journal.cli.transcribe.error.vad.error.many = la respuesta de error de { $code_vad } tenía más de una línea

journal.cli.transcribe.error.vad.error.utf8 = la respuesta de error de { $code_vad } no estaba en { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = auxiliar { $code_vad }: { $reason } (código de salida { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = no se pudo lanzar el auxiliar { $code_vad } { $path }: { $detail }

journal.cli.transcribe.error.vad.response.empty = la respuesta de { $code_vad } estaba vacía

journal.cli.transcribe.error.vad.response.many = la respuesta de { $code_vad } tenía más de una línea

journal.cli.transcribe.error.vad.response.utf8 = la respuesta de { $code_vad } no estaba en { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = a la respuesta de error de { $code_vad } le falta el esquema, el motivo o el detalle

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = la respuesta de error de { $code_vad } debe ser un objeto

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = la respuesta de error de { $code_vad } viola su esquema

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = la respuesta de error de { $code_vad } no era { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_stdin } no estaba disponible para el auxiliar { $code_vad }

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = el auxiliar { $code_vad } terminó sin código de salida

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = la respuesta de { $code_vad } tiene un esquema desconocido

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = la respuesta de { $code_vad } no tiene un valor booleano en { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = la respuesta de { $code_vad } no tiene un valor no vacío en { $field }

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = la respuesta de { $code_vad } no tiene un valor finito no negativo en { $field }

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = la respuesta de { $code_vad } no tiene un arreglo de segmentos de habla

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = la respuesta de { $code_vad } debe ser un objeto

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = la respuesta de { $code_vad } no era { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = en { $code_vad }, un segmento de habla termina antes de empezar

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = una entrada de habla de { $code_vad } no tiene un índice de muestra válido en { $field }

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = la entrada de habla de { $code_vad } debe ser un objeto

journal.cli.transcribe.error.vad.wait.failed = no se pudo esperar al auxiliar { $code_vad }: { $detail }

journal.cli.transcribe.error.vad.write = no se pudo escribir la entrada de { $code_vad }: { $detail }

journal.cli.transcribe.error.voice.wait = la transcripción de tu voz está en espera: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = venció el plazo para admitir el auxiliar con límites de recursos

journal.cli.transcribe.error.windows.blocked = { $detail }; la limpieza del auxiliar anterior impide iniciar otro: { $blockers }

journal.cli.transcribe.error.windows.cancelled = se canceló el auxiliar con límites de recursos

journal.cli.transcribe.error.windows.cleanup = { $detail }; la limpieza seguía pendiente al terminar: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; limpieza incompleta al terminar: { $cleanup }; la del auxiliar anterior impide iniciar otro: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = ocupado el acceso a la limpieza del auxiliar con límites

journal.cli.transcribe.error.windows.cleanup.pending = la limpieza del auxiliar anterior con límites impide iniciar otro

journal.cli.transcribe.error.windows.current.directory.not.directory = la ruta de trabajo del auxiliar con límites no es un directorio

journal.cli.transcribe.error.windows.current.directory.outside.package = el directorio de trabajo del auxiliar con límites está fuera de su paquete

journal.cli.transcribe.error.windows.current.directory.unavailable = no se pudo resolver la ruta canónica del directorio de trabajo del auxiliar con límites

journal.cli.transcribe.error.windows.deadline.exceeded = el auxiliar con límites de recursos no terminó a tiempo

journal.cli.transcribe.error.windows.executable.not.file = el ejecutable del auxiliar con límites no es un archivo regular

journal.cli.transcribe.error.windows.executable.outside.package = el ejecutable del auxiliar con límites está fuera de la raíz de su paquete

journal.cli.transcribe.error.windows.executable.unavailable = no se pudo resolver la ruta canónica del ejecutable del auxiliar con límites

journal.cli.transcribe.error.windows.input.limit.exceeded = la entrada del auxiliar con límites supera el máximo de bytes declarado

journal.cli.transcribe.error.windows.input.write.failed = no se pudo escribir la entrada del auxiliar con límites

journal.cli.transcribe.error.windows.io.worker.start.failed = no se pudo iniciar el hilo de { $code_i_o } de { $stream } del auxiliar con límites

journal.cli.transcribe.error.windows.job.not.quiescent = el auxiliar con límites terminó sin confirmar que el Job quedó sin procesos

journal.cli.transcribe.error.windows.launch.failed = el auxiliar con límites falló antes de identificar el proceso hijo bajo su control

journal.cli.transcribe.error.windows.launch.finalization.failed = falló la finalización del lanzamiento nativo: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = el auxiliar con límites requiere un valor de entorno { $code_systemroot } no vacío

journal.cli.transcribe.error.windows.output.limit.exceeded = la salida { $stream } del auxiliar con límites superó el máximo de bytes declarado

journal.cli.transcribe.error.windows.output.read.failed = no se pudo leer la salida { $stream } del auxiliar con límites

journal.cli.transcribe.error.windows.package.root.unavailable = no se pudo resolver la ruta canónica del paquete del auxiliar con límites

journal.cli.transcribe.error.windows.path.environment.refused = el entorno del auxiliar con límites no puede incluir { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = la ruta del auxiliar con límites no se puede usar en el comando administrado de Windows

journal.cli.transcribe.error.windows.process.observation.failed = no se pudo supervisar el proceso del auxiliar con límites

journal.cli.transcribe.error.windows.zero.limit = el límite de bytes de { $stream } del auxiliar con límites no puede ser cero

journal.cli.transcribe.error.windows.zero.timeout = el tiempo de espera del auxiliar con límites no puede ser cero

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } está fuera del intervalo de un día

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } no coincide con las dimensiones

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } es demasiado grande

journal.cli.transcribe.error.writer.cancelled = la publicación de la transcripción se canceló antes de la admisión

journal.cli.transcribe.error.writer.destination = el destino ya existe: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } debe ser { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration y noisy deben proporcionarse juntos

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = la cantidad de valores en { $code_durations_s } no coincide con las dimensiones

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } debe tener valores { $code_f32 } finitos

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder no debe estar vacío

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } debe ser un booleano

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } debe ser un número finito

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } debe ser una cadena

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } debe ser un arreglo

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } debe ser un entero

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } debe ser un entero sin signo

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = los números del encabezado deben ser finitos

journal.cli.transcribe.error.writer.id.range = el id debe estar en { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = fragmento de carga { $code_f32 } no válido

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } y { $code_npz_path } deben estar en el mismo directorio y tener igual nombre base

journal.cli.transcribe.error.writer.missing.required.field.key = falta el campo obligatorio { $key }

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } es obligatorio cuando { $code_noisy_rms } está presente

journal.cli.transcribe.error.writer.npz.cancelled = se canceló

journal.cli.transcribe.error.writer.npz.count = { $code_npz } contiene una cantidad inesperada de entradas

journal.cli.transcribe.error.writer.npz.members = las entradas de { $code_npz } no cumplen el contrato del sidecar de la transcripción

journal.cli.transcribe.error.writer.npz.missing = falta la entrada { $name } de { $code_npz }

journal.cli.transcribe.error.writer.npz.parent = el destino npz no tiene directorio padre

journal.cli.transcribe.error.writer.npz.readback = la entrada { $name } de { $code_npz } no coincide al releerla

journal.cli.transcribe.error.writer.output.path.has.no.parent = la ruta de salida no tiene directorio padre

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = las rutas de salida no deben estar vacías

journal.cli.transcribe.error.writer.payload.finite = los datos de la representación vectorial tienen un valor no finito en la fila { $row }, columna { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } debe ser { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = el tamaño de la carga no coincide con { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = falta la instantánea jsonl anterior

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = falta la instantánea npz anterior

journal.cli.transcribe.error.writer.prior.restore.refused = se rechazó restaurar el estado anterior

journal.cli.transcribe.error.writer.private.stage.is.missing = falta el directorio privado de preparación

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = la copia privada de la transcripción no coincidió con el archivo en preparación

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = falta el jsonl privado de la transcripción

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = el número redondeado del encabezado no es representable en { $code_json }

journal.cli.transcribe.error.writer.schema = esquema desconocido: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } debe ser un objeto

journal.cli.transcribe.error.writer.shape.byte.count.overflows = las dimensiones desbordan el cálculo de bytes

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = las dimensiones deben ser { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = la cantidad de filas supera el límite

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } es obligatorio con { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } es obligatorio con { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker debe ser una cadena, un entero o null, o debe omitirse

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } es obligatorio cuando { $code_loud_windows } es positivo

journal.cli.transcribe.error.writer.stage.path.already.exists = la ruta de preparación ya existe

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = la ruta de preparación es un enlace simbólico

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = la ruta de preparación no es un directorio privado

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = se rechazó quitar el npz desactualizado

journal.cli.transcribe.error.writer.statement = enunciado { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = el enunciado { $index } duplica el id { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = el ID no corresponde a un enunciado de la transcripción

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = el ID de enunciado está fuera del rango de { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = al enunciado { $index } le falta el id

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = la cantidad de { $code_statement_ids } no coincide con las dimensiones

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = los IDs de enunciado deben ser únicos

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = el texto del enunciado terminó antes de la longitud prevista tras el recorte

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = el texto del enunciado no es { $code_utf_8 } válido

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = text debe ser una cadena no vacía

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } debe ser no negativo

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } debe ser true si está presente

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = se esperaba la versión { $expected }, se obtuvo { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = falta { $field }

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } debe ser finito

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } no válido: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = el rango { $index } { $code_end_s } { $end_s } supera { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = el rango { $index } tiene claves inesperadas

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = el rango { $index } es un duplicado exacto

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = el rango { $index } está invertido: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = el rango { $index } debe ser un objeto

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = el rango { $index } { $code_start_s } debe ser no negativo

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges debe ser un arreglo

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = ordena los rangos: el rango { $index } está fuera de orden

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = la evidencia de turnos de hablante tiene claves inesperadas

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = la evidencia de turnos de hablante debe ser un objeto

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version debe ser una cadena

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = campo extra del directorio central en { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = encabezado del directorio central en { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = nombre en el directorio central en { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = el registro central se extiende más allá del archivo comprimido

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = firma del directorio central en { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } escalar

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = el nombre marcado no es { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = encabezado local en { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = firma local en { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = el directorio central y el índice del lector ZIP no coinciden

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = falta en el índice ZIP una entrada del directorio central

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = posición del directorio central repetida en el índice ZIP

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = el CRC del campo extra de ruta Unicode no coincide

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = el campo extra de ruta Unicode no está en { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = el campo extra de ruta Unicode es demasiado corto

journal.cli.transcribe.error.writer.zip.unproved = no se pudo verificar el nombre de la entrada zip { $index }: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = archivo comprimido zip ilegible: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = dos entradas zip tienen el mismo nombre: { $name }

journal.cli.transcribe.help = uso: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }Transcribe audio con { $stt } intercambiable y análisis nativo de hablantes{ $line_break }{ $line_break }argumentos posicionales:{ $line_break }  { $input }            Ruta del audio en un segmento del diario, p. ej.{ $line_break }                        { $sample }{ $line_break }{ $line_break }opciones:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }mostrar ayuda y salir{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }Transcribe por lotes todo el audio del diario{ $line_break }                        que falta procesar{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }Reprocesa el archivo y sobrescribe la salida{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        Backend { $stt } (anula la configuración y la elección{ $line_break }                        automática según los recursos){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Activar la salida detallada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Activar el registro de depuración

journal.cli.transcribe.installation.capability.mismatch = la capacidad de generación no coincide con la instalación actual

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: plataforma no compatible

journal.cli.transcribe.installation.grant.kind = tipo de concesión de generación inesperado

journal.cli.transcribe.installation.grant.required = falta la concesión autenticada de la generación o está duplicada

journal.cli.transcribe.installation.helper.parent = { $helper }: el ejecutable actual no tiene directorio padre

journal.cli.transcribe.installation.id.encoding = ID de generación no-{ $unicode }

journal.cli.transcribe.installation.lock.kind = el bloqueo de generación no es un archivo regular

journal.cli.transcribe.installation.metadata.malformed = metadatos de generación con formato incorrecto

journal.cli.transcribe.installation.metadata.partial = metadatos de generación incompletos

journal.cli.transcribe.installation.metadata.required = faltan los metadatos de generación

journal.cli.transcribe.installation.metadata.unverified = los metadatos de generación no tienen capacidad de lanzamiento autenticada

journal.cli.transcribe.installation.obsolete = marcador obsoleto del descriptor de generación de { $windows }

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = la procedencia de lanzamiento de la generación no coincide con esta raíz

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = token de generación no-{ $unicode }

journal.cli.transcribe.selection.conflict = { $all_flag } y { $input } son mutuamente excluyentes

journal.cli.transcribe.selection.missing = proporciona { $input } o { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = falló el etiquetado de sonido en todos los intervalos de análisis: { $detail }

journal.cli.transcribe.sound.engine.absent = el motor ced no está instalado

journal.cli.transcribe.sound.failed = falló el etiquetado de sonido: { $error }

journal.cli.transcribe.sound.helper.executable = el binario del auxiliar ced no es ejecutable: { $path }

journal.cli.transcribe.sound.helper.io = falló la E/S del auxiliar ced: { $detail }

journal.cli.transcribe.sound.helper.large = la respuesta de ced superó 64 MiB

journal.cli.transcribe.sound.helper.missing = falta el binario del auxiliar ced: { $path }

journal.cli.transcribe.sound.helper.parent = el ejecutable actual no tiene directorio padre

journal.cli.transcribe.sound.helper.response = la respuesta del auxiliar ced no era JSON válido: { $detail }

journal.cli.transcribe.sound.helper.spawn = no se pudo iniciar el auxiliar ced: { $detail }

journal.cli.transcribe.sound.helper.unresolved = no se pudo resolver el auxiliar ced: { $detail }

journal.cli.transcribe.sound.helper.windows = CED requiere una llamada desde el host de Windows

journal.cli.transcribe.sound.package.platform = plataforma CED no compatible { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = la verificación del paquete CED de Windows requiere un entorno de ejecución de Windows

journal.cli.transcribe.sound.prepare = no se pudo preparar el audio para el etiquetado de sonido: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = el auxiliar de sondeo ced devolvió una respuesta inesperada: { $response }

journal.cli.transcribe.sound.probe.unexpected = el sondeo ced devolvió una respuesta inesperada: { $response }

journal.cli.transcribe.sound.schema = el etiquetado de sonido devolvió un esquema de respuesta inesperado

journal.cli.transcribe.sound.unsupported = etiquetador de sonido desactivado: recursos ced no compatibles en { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = el etiquetado de sonido devolvió un número inesperado de intervalos de análisis

journal.cli.transcribe.sound.window.ok = el etiquetado de sonido devolvió un intervalo de análisis sin el campo { $field }

journal.cli.transcribe.sound.windows.launch = no se pudo iniciar el auxiliar CED: { $error }

journal.cli.transcribe.sound.windows.library = la biblioteca de la solicitud CED no coincide con el paquete firmado

journal.cli.transcribe.sound.windows.package.bin = el ejecutable en ejecución no está en el directorio bin del paquete

journal.cli.transcribe.sound.windows.package.member = la carga útil firmada de la aplicación CED rechaza { $member }: { $error }

journal.cli.transcribe.sound.windows.package.parent = el ejecutable en ejecución no tiene un directorio que lo contenga

journal.cli.transcribe.sound.windows.package.root = el directorio bin del paquete no tiene una raíz de paquete

journal.cli.transcribe.sound.windows.probe = el auxiliar CED devolvió una respuesta de sondeo no válida

journal.cli.transcribe.sound.windows.root = no se estableció { $variable }

journal.cli.transcribe.sound.windows.signed = Windows CED requiere el auxiliar del paquete firmado y su comando declarado

journal.cli.transcribe.stage.confidential.cap = el audio dura { $seconds } s. se enviarían { $bytes } bytes y el STT confidencial admite hasta { $limit } bytes.

journal.cli.transcribe.stage.confidential.verification.clear = no se eliminó el registro de verificación de la transcripción confidencial de { $path }: { $error }

journal.cli.transcribe.stage.confidential.verification.record = no se registró la verificación de la transcripción confidencial para { $path }: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = falta el spool provisional de la pasada de reconocimiento

journal.cli.transcribe.stage.embedded.range.missing = falta el rango de turno fusionado

journal.cli.transcribe.stage.embedded.scratch = no se pudo crear el espacio temporal del transcriptor integrado: { $error }

journal.cli.transcribe.stage.output.parent = la ruta de la transcripción no tiene directorio padre

journal.cli.transcribe.stage.owner.deleted.unrecorded = se eliminó el original tras filtrar otras voces, pero no se registró el evento de eliminación

journal.cli.transcribe.stage.owner.helper.outdated = el auxiliar de análisis de hablantes es anterior a los rangos de solapamiento o de turnos

journal.cli.transcribe.stage.owner.not.deleted = no se eliminó ahora el original de la grabación filtrada: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = guarda una voz en "hablantes" o desactiva { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = guarda una voz en "hablantes" para terminar esta grabación filtrada

journal.cli.transcribe.usage.error = uso: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: error: { $message }

journal.cli.importer.plaud.connect.open = abre este enlace para iniciar sesión con { $provider }:

journal.cli.importer.plaud.connect.waiting = en espera de que { $provider } termine el inicio de sesión. si tu navegador está en otro dispositivo, pega la dirección final de la barra del navegador y presiona enter:

journal.cli.importer.plaud.connect.retry.url = esa no era la dirección de inicio de sesión de { $provider }. pega la dirección completa de la barra del navegador, o termina en el navegador.

journal.cli.importer.plaud.connect.done = se estableció la conexión con { $provider } y tu acceso quedó guardado en este diario.

journal.cli.importer.plaud.connect.done.account = se estableció la conexión con { $provider } como { $account } y tu acceso quedó guardado en este diario.

journal.cli.importer.plaud.connect.next = ejecuta { $command } para importar grabaciones ahora o activa la sincronización cada hora en la configuración.

journal.cli.importer.plaud.connect.failed = no se pudo conectar con { $provider }: { $detail }

journal.cli.importer.plaud.sync.busy = tu diario ya está revisando { $provider }. vuelve a intentarlo cuando termine.

journal.cli.client.date.short = { $weekday } { $day } de { $month }

journal.cli.client.date.short.year = { $weekday } { $day } de { $month } del '{ $year }

journal.cli.client.erase.backups.conflict = Error: elige { $from_backups } o { $skip_backups }, no ambos.

journal.cli.client.erase.backups.missing = Error: la copia de seguridad no está configurada, así que no hay copias de seguridad de las que quitarlo.

journal.cli.client.erase.backups.next = Se quitará de tus copias de seguridad a continuación.

journal.cli.client.erase.backups.resume = Se quitará de tus copias de seguridad cuando reanudes la copia de seguridad.

journal.cli.client.erase.backups.unchecked = Error: tu diario no pudo revisar tus copias de seguridad justo ahora. Vuelve a intentarlo o usa { $skip_backups } para borrar sin quitarlo de tus copias de seguridad.

journal.cli.client.error.detail = Error: { $detail }

journal.cli.client.lock.acquire = no se pudo obtener el bloqueo del sidecar: { $error }

journal.cli.client.lock.open = no se puede abrir el archivo de bloqueo: { $error }

journal.cli.client.missing.argument = Error: falta el argumento { $argument }

journal.cli.client.network.cli.pair.join.hint = vincula este dispositivo con:

journal.cli.client.network.cli.pair.local.network.closed = no se puede iniciar la vinculación. tu diario está cerrado a los dispositivos de tu red. ejecuta `{ $call_open }` para vincular otro dispositivo por tu red, o activa tu red privada para vincular a través del servidor de retransmisión.

journal.cli.client.network.cli.pair.no.lan.address = no se puede iniciar la vinculación. todavía no se puede conectar con tu diario mediante una dirección de red. activa tu red privada para vincular desde cualquier lugar, o conecta este dispositivo a tu red doméstica.

journal.cli.client.network.clients.empty = No hay clientes autorizados.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  visto por última vez { $when }

journal.cli.client.network.device.fingerprint.absent = No hay ningún dispositivo vinculado con la huella { $fingerprint }

journal.cli.client.network.device.label.absent = No hay ningún dispositivo vinculado con la etiqueta { $label }

journal.cli.client.network.device.label.cleared = Se borró la etiqueta del dispositivo.

journal.cli.client.network.device.label.set = Etiqueta del dispositivo establecida en: { $label }

journal.cli.client.network.devices.empty = Todavía no hay dispositivos vinculados.

journal.cli.client.network.devices.seen = - { $label } · agregado { $added } · visto por última vez { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = Dispositivos vinculados: { $total }

journal.cli.client.network.journal.id = id del diario:     { $id }

journal.cli.client.network.label.options = Error: especifica { $label } o { $clear }

journal.cli.client.network.linked.systems.heading = Sistemas vinculados:

journal.cli.client.network.listen.state = estado de { $protocol }: (consulta { $convey } { $path } para obtener el estado en vivo)

journal.cli.client.network.local.network.open = tu diario está abierto a los dispositivos de tu red. los dispositivos de la misma red pueden vincularse con él directamente.

journal.cli.client.network.local.network.this.pc = tu diario está cerrado a los dispositivos de tu red. la app de { $brand } en esta computadora todavía puede vincularse. cuando actives tu red privada, también podrán vincularse los dispositivos a través del servidor de retransmisión.

journal.cli.client.network.local.network.windows.asks = windows puede preguntar si journal puede usar tu red. en una cuenta estándar, un administrador tiene que permitirlo. si windows no preguntó y un dispositivo todavía no puede conectar con tu diario, una decisión anterior en windows puede estar bloqueando journal. un administrador puede permitirlo en { $security }, bajo { $firewall }.

journal.cli.client.network.mark.none = la identidad de tu diario se crea cuando su marca queda fijada durante la configuración inicial.

journal.cli.client.network.mark.unavailable = la marca de tu diario: no disponible ahora

journal.cli.client.network.observer.pause = { $verb } todavía no está disponible.

journal.cli.client.network.operation = operación: { $phase }

journal.cli.client.network.option.float = Error: la opción requiere un valor de punto flotante.

journal.cli.client.network.pair.complete = Solicitud de vinculación completada; el dispositivo debería aparecer en `{ $command }`.

journal.cli.client.network.pair.device = Dispositivo: { $device }

journal.cli.client.network.pair.expired = Se agotó el tiempo. El código de vinculación venció.

journal.cli.client.network.pair.fingerprint = huella de { $ca }: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.paired = Vinculado: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }fingerprint: { $fingerprint }

journal.cli.client.network.pair.wait = En espera del sistema vinculado…

journal.cli.client.network.portal.approve = continúa para aprobar → { $url }

journal.cli.client.network.posture.direct = modo de conexión: directo

journal.cli.client.network.posture.private = modo de conexión: red privada

journal.cli.client.network.private.enrolled = inscrito: sí

journal.cli.client.network.private.link.needs.subscription = tu red privada todavía no está activada. tu consentimiento está guardado. termina de activarla en el portal de servicios y luego actívala aquí de nuevo:

journal.cli.client.network.private.link.setting.up = configurando tu red privada...

journal.cli.client.network.private.link.subscribing = tu red privada todavía no está activada. tu consentimiento está guardado. termina de activarla en el portal de servicios en el plazo de una hora y tu diario reconocerá el cambio automáticamente:

journal.cli.client.network.private.state.enabled = estado: activado

journal.cli.client.network.private.state.inconsistent = estado: necesita reparación

journal.cli.client.network.private.state.not.enabled = estado: no activado

journal.cli.client.network.private.state.other = estado: { $state }

journal.cli.client.network.private.state.unknown = estado: desconocido

journal.cli.client.network.private.unenrolled = inscrito: no

journal.cli.client.network.reach.direct = Modo de conexión: directo

journal.cli.client.network.reach.private = Modo de conexión: red privada

journal.cli.client.network.relay.url = url del servidor de retransmisión: { $url }

journal.cli.client.network.role.invalid = rol no válido; se esperaba uno de: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = Inscrito:      sí

journal.cli.client.network.status.network.enabled = Red privada: activada

journal.cli.client.network.status.network.inconsistent = Red privada: necesita reparación

journal.cli.client.network.status.network.not.enabled = Red privada: no activada

journal.cli.client.network.status.network.other = Red privada: { $state }

journal.cli.client.network.status.network.unknown = Red privada: desconocida

journal.cli.client.network.status.relay = URL del servidor de retransmisión:     { $url }

journal.cli.client.network.status.relay.absent = URL del servidor de retransmisión:     Ninguna

journal.cli.client.network.status.unenrolled = Inscrito:      no

journal.cli.client.network.time.day =
    { $quantity ->
        [one] hace { $quantity } día
        [many] hace { $quantity } días
       *[other] hace { $quantity } días
        }

journal.cli.client.network.time.hour =
    { $quantity ->
        [one] hace { $quantity } hora
        [many] hace { $quantity } horas
       *[other] hace { $quantity } horas
        }

journal.cli.client.network.time.minute =
    { $quantity ->
        [one] hace { $quantity } minuto
        [many] hace { $quantity } minutos
       *[other] hace { $quantity } minutos
        }

journal.cli.client.network.time.month =
    { $quantity ->
        [one] hace { $quantity } mes
        [many] hace { $quantity } meses
       *[other] hace { $quantity } meses
        }

journal.cli.client.network.time.second =
    { $quantity ->
        [one] hace { $quantity } segundo
        [many] hace { $quantity } segundos
       *[other] hace { $quantity } segundos
        }

journal.cli.client.network.time.week =
    { $quantity ->
        [one] hace { $quantity } semana
        [many] hace { $quantity } semanas
       *[other] hace { $quantity } semanas
        }

journal.cli.client.network.timeout.integer = Error: la opción { $flag } requiere un entero.

journal.cli.client.network.unpaired = Desvinculado.

journal.cli.client.option.required = Error: la opción { $option } es obligatoria.

journal.cli.client.option.unknown = Error: opción desconocida { $option }.

journal.cli.client.option.value = Error: la opción { $option } requiere un argumento.

journal.cli.client.stdin.read = no se pudo leer { $input } en el cliente nativo de { $brand }: { $error }

journal.cli.client.transport.timeout = { $method } { $path } excedió el tiempo de espera local de { $service } (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } excedió el tiempo de espera local de { $service } (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = Se movió '{ $name }' a la papelera.

journal.cli.client.trash.moved.day = Se movió '{ $name }' a la papelera. Se borrará el { $day } si no lo recuperas.

journal.cli.client.trash.moved.failed = Se movió '{ $name }' a la papelera. No se pudo borrar en este momento.

journal.cli.client.trash.moved.failed.day = Se movió '{ $name }' a la papelera. No se pudo borrar en este momento. Se borrará el { $day } si no lo recuperas.

journal.cli.setup.parser.cwd = no se pudo determinar el directorio actual: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } no debe estar vacío

journal.cli.setup.parser.path.encoding = { $journal_flag } no se pudo resolver: la ruta no es { $encoding }

journal.cli.setup.parser.path.resolve = { $journal_flag } no se pudo resolver: { $error }

journal.cli.setup.parser.port = { $port_flag } debe estar en { $range } (se obtuvo { $value })

journal.cli.setup.parser.sign.in.encoding = argumento { $sign_in_flag }: se esperaba { $on_value } o { $off_value }

journal.cli.setup.parser.sign.in.invalid = argumento { $sign_in_flag }: opción no válida: { $value } (elige entre { $choices })

journal.cli.setup.parser.sign.in.repeated = argumento { $sign_in_flag }: no debe repetirse

journal.cli.setup.parser.timeout = argumento { $timeout_flag }: valor entero no válido

journal.cli.setup.parser.unknown = argumentos no reconocidos

journal.cli.setup.parser.variant = argumento { $variant_flag }: opción no válida: { $value } (elige entre { $choices })

journal.cli.setup.host.journal.binding.changed = la asociación del diario cambió

journal.cli.setup.host.packaged.speech.unavailable = no hay prueba del reconocimiento de voz incluido

journal.cli.oauth.callback.success = iniciaste sesión. puedes cerrar esta pestaña y volver a tu diario

journal.cli.oauth.callback.failure = no se completó el inicio de sesión. regresa a tu diario y vuelve a intentarlo

journal.cli.oauth.oura.callback.rejected = Autorización de Oura rechazada.

journal.cli.oauth.oura.callback.declined = Oura no se conectó. puedes cerrar esta pestaña.

journal.cli.oauth.oura.callback.allowed = diste permiso en Oura. puedes cerrar esta pestaña; la terminal te avisará cuando haya conexión.

journal.cli.think.sense.reprocess.kept.voice.only =
    { $quantity ->
        [one] se conservó { $count } archivo de salida hecho con "dejar fuera otras voces" activado: no se reprocesa
        [many] se conservaron { $count } archivos de salida hechos con "dejar fuera otras voces" activado: no se reprocesan
       *[other] se conservaron { $count } archivos de salida hechos con "dejar fuera otras voces" activado: no se reprocesan
    }

journal.cli.think.sense.reprocess.kept.before.voice.only =
    { $quantity ->
        [one] se conservó { $count } transcripción hecha antes de que "dejar fuera otras voces" estuviera activado: desactívalo para reprocesar esa transcripción
        [many] se conservaron { $count } transcripciones hechas antes de que "dejar fuera otras voces" estuviera activado: desactívalo para reprocesarlas
       *[other] se conservaron { $count } transcripciones hechas antes de que "dejar fuera otras voces" estuviera activado: desactívalo para reprocesarlas
    }

journal.cli.think.sense.reprocess.dry.empty = no hay archivos para eliminar

journal.cli.think.sense.reprocess.dry.would.delete =
    { $quantity ->
        [one] se eliminaría { $count } archivo de salida:
        [many] se eliminarían { $count } archivos de salida:
       *[other] se eliminarían { $count } archivos de salida:
    }

journal.cli.think.sense.reprocess.deleted.count =
    { $quantity ->
        [one] se eliminó { $count } archivo de salida
        [many] se eliminaron { $count } archivos de salida
       *[other] se eliminaron { $count } archivos de salida
    }

journal.cli.think.sense.reprocess.deleted.file = se eliminó: { $path }

journal.cli.think.sense.dry.empty = No se encontraron archivos sin procesar

journal.cli.think.sense.dry.would.process =
    { $quantity ->
        [one] se procesaría { $count } archivo ({ $breakdown }):
        [many] se procesarían { $count } archivos ({ $breakdown }):
       *[other] se procesarían { $count } archivos ({ $breakdown }):
    }

journal.cli.setup.identity.io.create.home = crear el directorio personal de la configuración inicial: { $error }

journal.cli.setup.identity.guard.missing = faltan campos en los datos de verificación de identidad

journal.cli.setup.identity.guard.duplicate = campo de verificación de identidad duplicado: { $field }

journal.cli.setup.identity.guard.invalid = campo de verificación de identidad no válido: { $field }

journal.cli.setup.identity.foreign.artifacts = los artefactos existentes de wrapper o de servicio están ligados a una instalación distinta

journal.cli.setup.identity.uncertain.artifacts = la asociación del artefacto está malformada o es ambigua

journal.cli.setup.identity.home.unset = HOME no está definido

journal.cli.setup.identity.path.outside = PATH se resuelve fuera de la instalación V2

journal.cli.setup.identity.windows.path.odd = La ruta de Windows tiene un número impar de bytes

journal.cli.setup.identity.adopted.no.marker = el registro adoptado no tiene marcador de adopción

journal.cli.setup.identity.guard.mismatch = los datos de verificación del artefacto no coinciden con la identidad

journal.cli.setup.identity.guard.root.mismatch = los datos de verificación del artefacto no coinciden con el directorio raíz admitido

journal.cli.setup.identity.guard.incomplete = los datos de verificación del artefacto no contienen una identidad completa que coincida

journal.cli.setup.identity.executable.unavailable = el ejecutable actual no está disponible

journal.cli.setup.identity.wrapper.journal.unsafe = la ruta efectiva del diario no se puede representar de forma segura en los wrappers administrados

journal.cli.setup.identity.no.bootstrap.evidence = los artefactos existentes no tienen una evidencia válida de arranque

journal.cli.setup.identity.guarded.no.record = los componentes del wrapper o del servicio tienen datos de verificación, pero no hay un registro de instalación que coincida en el almacenamiento de identidad

journal.cli.setup.identity.finish.setup.first = termina la configuración inicial del diario antes de cambiar su carpeta

journal.cli.setup.identity.finish.recovery.first = termina la configuración inicial o la recuperación antes de cambiar la carpeta del diario

journal.cli.setup.identity.generation.decimal = la generación no es un decimal canónico

journal.cli.setup.identity.generation.range = la generación está fuera de rango

journal.cli.setup.identity.generation.nonzero = la generación debe ser distinta de cero

journal.cli.setup.identity.generation.overflow = desbordamiento de generación

journal.cli.setup.identity.not.found = la identidad de la instalación no existe

journal.cli.setup.identity.provider.app.dir = la base del proveedor de la instalación no tiene directorio de la aplicación

journal.cli.setup.identity.provider.parent = el directorio base del proveedor de instalación no tiene directorio superior

journal.cli.setup.identity.root.unavailable = la raíz de la instalación no está disponible

journal.cli.setup.identity.legacy.needs.manifest = los artefactos legados necesitan un manifiesto schema-v1 válido sin proveedor

journal.cli.setup.identity.legacy.manifest.invalid = la evidencia del manifiesto legado está malformada o es ilegible

journal.cli.setup.identity.record.stage.malformed = el archivo temporal del registro tiene un formato incorrecto

journal.cli.setup.identity.namespace.mismatch = el registro del espacio de nombres no coincide con su espacio de nombres raíz

journal.cli.setup.identity.owner.root.changed = el directorio raíz de admisión de la cuenta del sistema operativo cambió durante el bloqueo

journal.cli.setup.identity.windows.platform.mismatch = la plataforma de la cuenta del sistema operativo no coincide con esta compilación de Windows

journal.cli.setup.identity.prepared.uninstall = la identidad preparada no se puede desinstalar

journal.cli.setup.identity.record.stage.stale = el archivo temporal desactualizado del registro no coincide con su nombre

journal.cli.setup.identity.changed.retry = la instalación cambió mientras se cambiaba la carpeta de su diario; vuelve a intentarlo

journal.cli.setup.identity.tombstoned.no.marker = el registro marcado como eliminado no tiene marcador de adopción

journal.cli.setup.prompt.existing.journal = { $path } ya contiene datos del diario; ¿continuar? [y/N]:

journal.cli.setup.prompt.proceed = ¿continuar? [y/N]:

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in solo está disponible en Windows

journal.cli.setup.error.refused.before.mutation = solstone journal setup: se rechazó antes de la modificación: { $error }

journal.cli.setup.error.home.dir = la configuración inicial no pudo determinar tu directorio personal

journal.cli.setup.warning.package.receipt = solstone journal setup: aviso: no se escribió el registro de instalación del paquete: { $error }

journal.cli.setup.warning.manifest = aviso: no se pudo escribir el manifiesto de la configuración inicial: { $error }

journal.cli.setup.warning.launcher.ownership = aviso: no se pudo inspeccionar la propiedad del lanzador de solstone: { $error }

journal.cli.setup.service.restart.exited = el reinicio del servicio terminó con { $code }

journal.cli.setup.plan.heading.dry.run = simulación de la configuración inicial:

journal.cli.setup.plan.heading.explain = plan de la configuración inicial:

journal.cli.setup.plan.mode = { $indent }modo: { $mode }

journal.cli.setup.plan.journal = { $indent }diario: { $path } ({ $source })

journal.cli.setup.plan.port = { $indent }puerto: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }variante: { $value } ({ $source })

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.model.download.default = { $indent }descarga del modelo: sin límite de tiempo de la configuración inicial (por defecto)

journal.cli.setup.plan.source.checkout.true = { $indent }checkout del código fuente: True

journal.cli.setup.plan.source.checkout.false = { $indent }checkout del código fuente: False

journal.cli.setup.plan.step.header = [paso { $index }/{ $total }] { $name }

journal.cli.setup.plan.identity.admission = admisión de identidad: se ejecutaría antes de los pasos de la configuración inicial que hacen cambios

journal.cli.setup.plan.doctor = ejecutaría: { $binary } journal doctor --readiness

journal.cli.setup.plan.write.config = escribiría: { $path }

journal.cli.setup.plan.install.models = ejecutaría: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.skills.user = ejecutaría: { $binary } skills install --agent all

journal.cli.setup.plan.skills.journal = ejecutaría: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.wrapper.windows = omitiría la instalación del wrapper POSIX; el paquete de Windows incluye los comandos directamente

journal.cli.setup.plan.wrapper.unix = aprovisionaría los wrappers administrados de solstone y journal en el mismo proceso

journal.cli.setup.plan.service = instalaría e iniciaría el servicio del diario

journal.cli.setup.plan.brain = configuraría el proveedor local si esta computadora puede ejecutar el modelo local y lo inicializaría si no hay impedimentos

journal.cli.setup.narrate.sol.keeps.journal = solstone en esta Mac ya conserva este diario, así que la configuración inicial no instaló un lanzador en segundo plano.{ $line_break }Ejecuta solstone journal doctor si algo se ve mal.

journal.cli.setup.narrate.step.running.command = [paso { $index }/{ $total }] ejecutando { $name }: { $command }

journal.cli.setup.narrate.step.running = [paso { $index }/{ $total }] ejecutando { $name }...

journal.cli.setup.narrate.model.recovery.installer = la instalación del modelo no terminó. ejecuta { $journal } install-models --variant { $variant }.

journal.cli.setup.narrate.model.recovery.direct = la instalación del modelo no terminó. ejecuta { $journal } install-models --variant { $variant }, luego { $journal } setup.

journal.cli.setup.narrate.prior.clean.force = la última ejecución sin errores de solstone journal setup fue el { $completed_at }; se están ejecutando todos los pasos de nuevo (--force).

journal.cli.setup.narrate.prior.clean.verify = la última ejecución sin errores de solstone journal setup fue el { $completed_at }; se está verificando el estado actual.

journal.cli.setup.narrate.prior.force.hint = Usa --force para volver a ejecutar todos los pasos incondicionalmente.

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup dejó estos pasos incompletos en la última ejecución del { $started_at }:

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (falló)

journal.cli.setup.narrate.prior.incomplete.hint = Al ejecutar el comando de nuevo, se verificará el estado y se repetirán los pasos pendientes.

journal.cli.setup.narrate.step.skipped = [paso { $index }/{ $total }] omitido { $name }: { $reason }

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } falló: { $message }

journal.cli.setup.narrate.complete.set.up = solstone está configurado.

journal.cli.setup.narrate.complete.installed = solstone está instalado.

journal.cli.setup.narrate.complete.counts = { $skipped } de { $total } pasos ya hechos; ejecutados: { $ran }

journal.cli.setup.narrate.artifacts.header = artefactos:

journal.cli.setup.narrate.artifacts.none = { $indent }ninguno

journal.cli.setup.narrate.close.skip.service.unix = una vez que tu diario esté en ejecución, ábrelo con: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = una vez que tu diario esté en ejecución, ábrelo en { $url }

journal.cli.setup.narrate.close.open.unix = abre tu diario: solstone journal open

journal.cli.setup.narrate.close.open.url = abre tu diario: { $url }

journal.cli.setup.narrate.close.finish.unix = termina la configuración inicial: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = termina la configuración inicial: { $url }/init

journal.cli.setup.wrapper.retired.note = se quitaron las herramientas de línea de comandos de la versión anterior; sus copias de seguridad están en ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = se dejaron sin cambios los archivos de inicio de sesión del shell porque se seleccionó --skip-path

journal.cli.setup.path.manual = PATH: no se pudo agregar ~/.local/bin a PATH automáticamente. agrega esta línea al archivo rc de tu shell: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.already = PATH: ~/.local/bin ya está en PATH

journal.cli.setup.path.added.restart = PATH: se agregó ~/.local/bin al PATH del shell. reinicia el shell o ejecuta 'exec $SHELL -l' para aplicar el cambio

journal.cli.setup.path.added = PATH: se agregó ~/.local/bin al PATH del shell

journal.cli.setup.path.windows = Los paquetes de Windows ponen solstone a tu disposición directamente; no se instaló un wrapper de PATH POSIX.

journal.cli.setup.clean.config.io = no se pudo leer la configuración: { $error }

journal.cli.setup.clean.config.invalid.toml = la configuración no es TOML válido

journal.cli.setup.clean.config.missing.journal = la configuración no tiene la clave journal

journal.cli.setup.clean.config.not.string = el valor journal de la configuración no es una cadena

journal.cli.setup.clean.config.not.absolute = la ruta journal de la configuración no es absoluta

journal.cli.setup.clean.preflight.failed = falló la comprobación previa de la desinstalación limpia: { $error }

journal.cli.setup.clean.refused = se rechazó la desinstalación limpia: { $reason }

journal.cli.setup.clean.no.binding = se rechazó la desinstalación limpia: no hay una identidad de instalación adoptada

journal.cli.setup.clean.journal.line = diario: { $path }

journal.cli.setup.clean.no.owned.path = sin ruta propia

journal.cli.setup.clean.readmit.failed = no se pudo admitir la instalación de nuevo después de quitar su servicio: { $error }

journal.cli.setup.clean.changed.during.service = la instalación cambió mientras se quitaba su servicio

journal.cli.setup.clean.step.running = [paso { $step }/{ $total }] ejecutando la desinstalación de { $name }...

journal.cli.setup.clean.preflight.overlap = el almacenamiento de identidad se superpone a un diario protegido

journal.cli.setup.clean.preflight.census.error = no se pudo leer el inventario de identidad de la instalación: { $error }

journal.cli.setup.clean.preflight.census.unreadable = el censo de identidad de la instalación es ilegible

journal.cli.setup.clean.preflight.config.mismatch = el journal de la configuración no coincide con la identidad de la instalación

journal.cli.setup.clean.preflight.prepared = la identidad de la instalación está preparada

journal.cli.setup.clean.refusal.jsonl = JSONL no se admite como salida para --clean-uninstall en esta versión.

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall no se puede combinar con { $flags }

journal.cli.setup.clean.confirm.service.unavailable = { $indent }la ubicación del servicio no está disponible: { $error }

journal.cli.setup.clean.confirm.marker.absent = ausente

journal.cli.setup.clean.confirm.keep.header = no se quitará:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- tu diario: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, excepto lo que está marcado arriba para quitar

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- permisos de micrófono o de grabación de pantalla de macos

journal.cli.setup.clean.confirm.keep.python = { $indent }- una instalación residual de journal con pip, uv o pipx

journal.cli.setup.clean.child.exited = la desinstalación del servicio terminó con { $code }

journal.cli.setup.clean.child.exited.detail = la desinstalación del servicio terminó con { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = la desinstalación del servicio terminó con { $code } (se agotó el tiempo)

journal.cli.setup.clean.child.timed.out.detail = la desinstalación del servicio terminó con { $code } (se agotó el tiempo): { $detail }

journal.cli.setup.clean.reason.preserved.mark = se conserva: { $mark }

journal.cli.setup.clean.reason.service.guard.mismatch = los datos de verificación del servicio o del wrapper no coinciden con esta instalación; se conserva

journal.cli.setup.clean.reason.wrapper.guard.mismatch = los datos de verificación del wrapper no coinciden con esta instalación; se conserva

journal.cli.setup.clean.reason.wrapper.worktree = se rechaza actuar desde un worktree de git

journal.cli.setup.clean.reason.wrapper.cross.repo = el alias apunta a { $target }, no se quita

journal.cli.setup.clean.reason.wrapper.dangling = el alias apunta a { $target }, que no existe; se conserva

journal.cli.setup.clean.reason.wrapper.unknown = desconocido

journal.cli.setup.clean.reason.wrapper.foreign = el alias no es un enlace simbólico administrado, no se quita

journal.cli.setup.clean.reason.wrapper.unexpected = estado de alias inesperado: { $state }

journal.cli.setup.clean.reason.preserved.symlink = enlace simbólico conservado

journal.cli.setup.clean.reason.preserved.non.dir = destino conservado que no es un directorio

journal.cli.setup.clean.reason.manifest.preserved = el manifiesto del diario se conserva

journal.cli.setup.clean.reason.skill.preserved = se conserva tu propio contenido de skills

journal.cli.setup.clean.reason.skill.foreign = el destino del enlace simbólico es ajeno

journal.cli.setup.clean.reason.skipped.after.failure = el paso no se ejecutó después de un fallo anterior

journal.cli.setup.clean.reason.no.owned.path.known = no se conoce una ruta propia

journal.cli.setup.clean.reason.no.owned.path.platform = no hay una ruta propia en esta plataforma

journal.cli.setup.clean.outcome.already.complete = la desinstalación limpia ya está completa

journal.cli.setup.clean.outcome.stopped.failed = la desinstalación limpia se detuvo después de un paso fallido

journal.cli.setup.clean.outcome.service.unavailable = la ubicación del servicio no está disponible: { $error }

journal.cli.setup.clean.outcome.no.eligible = no hay archivos de configuración inicial que se puedan quitar

journal.cli.setup.clean.outcome.not.tty = no es una tty; vuelve a ejecutarlo con --yes para continuar de forma no interactiva (se canceló)

journal.cli.setup.clean.outcome.cancelled = se canceló

journal.cli.setup.clean.outcome.complete = desinstalación limpia completa: { $removed } quitados, { $already_absent } ya ausentes, { $preserved } conservados, { $skipped } omitidos, { $failed } fallidos

journal.cli.importer.count.recording =
    { $quantity ->
        [one] 1 grabación
        [many] { $count } grabaciones
       *[other] { $count } grabaciones
    }

journal.cli.importer.count.day =
    { $quantity ->
        [one] 1 día
        [many] { $count } días
       *[other] { $count } días
    }

journal.cli.importer.count.entity =
    { $quantity ->
        [one] 1 entidad
        [many] { $count } entidades
       *[other] { $count } entidades
    }

journal.cli.importer.count.facet =
    { $quantity ->
        [one] 1 faceta
        [many] { $count } facetas
       *[other] { $count } facetas
    }

journal.cli.importer.count.warning =
    { $quantity ->
        [one] 1 aviso
        [many] { $count } avisos
       *[other] { $count } avisos
    }

journal.cli.importer.count.message =
    { $quantity ->
        [one] 1 mensaje
        [many] { $count } mensajes
       *[other] { $count } mensajes
    }

journal.cli.importer.count.conversation =
    { $quantity ->
        [one] 1 conversación
        [many] { $count } conversaciones
       *[other] { $count } conversaciones
    }

journal.cli.importer.count.event =
    { $quantity ->
        [one] 1 evento
        [many] { $count } eventos
       *[other] { $count } eventos
    }

journal.cli.importer.count.attendee = { $quantity ->
    [one] 1 asistente distinto
    [many] { $count } asistentes distintos
   *[other] { $count } asistentes distintos
}

journal.cli.importer.count.calendar.event =
    { $quantity ->
        [one] 1 evento de calendario
        [many] { $count } eventos de calendario
       *[other] { $count } eventos de calendario
    }

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] 1 documento
    [many] { $count } documentos
   *[other] { $count } documentos
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] 1 página en total
    [many] { $count } páginas en total
   *[other] { $count } páginas en total
}

journal.cli.importer.count.segment =
    { $quantity ->
        [one] 1 segmento
        [many] { $count } segmentos
       *[other] { $count } segmentos
    }

journal.cli.importer.count.member = { $quantity ->
    [one] 1 elemento
    [many] { $count } elementos
   *[other] { $count } elementos
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] 1 byte de origen
    [many] { $count } bytes de origen
   *[other] { $count } bytes de origen
}

journal.cli.importer.count.tile =
    { $quantity ->
        [one] 1 bloque de audio
        [many] { $count } bloques de audio
       *[other] { $count } bloques de audio
    }

journal.cli.importer.count.part =
    { $quantity ->
        [one] 1 parte
        [many] { $count } partes
       *[other] { $count } partes
    }

journal.cli.importer.count.workout =
    { $quantity ->
        [one] 1 entrenamiento
        [many] { $count } entrenamientos
       *[other] { $count } entrenamientos
    }

journal.cli.importer.count.night =
    { $quantity ->
        [one] 1 noche
        [many] { $count } noches
       *[other] { $count } noches
    }

journal.cli.importer.count.mindful.session =
    { $quantity ->
        [one] 1 sesión de atención plena
        [many] { $count } sesiones de atención plena
       *[other] { $count } sesiones de atención plena
    }

journal.cli.importer.count.reading = { $quantity ->
    [one] 1 medición
    [many] { $count } mediciones
   *[other] { $count } mediciones
}

journal.cli.importer.count.daily.total =
    { $quantity ->
        [one] 1 total diario
        [many] { $count } totales diarios
       *[other] { $count } totales diarios
    }

journal.cli.importer.count.logged.entry =
    { $quantity ->
        [one] 1 entrada registrada
        [many] { $count } entradas registradas
       *[other] { $count } entradas registradas
    }

journal.cli.importer.desktop.exe.no.parent = el ejecutable actual no tiene directorio padre

journal.cli.importer.desktop.missing.sibling = falta el ejecutable del mismo directorio: { $path }

journal.cli.importer.size.recordings.across = { $recordings } a lo largo de { $days }

journal.cli.importer.size.skipped = omisiones: { $count }

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] 1 entrenamiento que ya aparece en la vista de actividades se movería a la faceta de esta importación desde { $from }
    [many] { $count } de entrenamientos que ya aparecen en la vista de actividades se moverían a la faceta de esta importación desde { $from }
   *[other] { $count } entrenamientos que ya aparecen en la vista de actividades se moverían a la faceta de esta importación desde { $from }
}

journal.cli.importer.force.day.notice = nota: la fecha de este archivo es { $fresh } y una importación anterior usó { $stored }. esta importación con --force usará { $planned }. los segmentos existentes no se mueven.

journal.cli.importer.embedded.body.refusal = Un diario en una computadora importa las exportaciones de Apple Health y los datos de Oura. aquí no se importó nada.

journal.cli.importer.notes.folder.retired = ya no se pueden importar carpetas de notas. para que una bóveda de Obsidian llegue a tu diario, actívala en la app de solstone de la computadora donde está la bóveda

journal.cli.importer.help.usage = uso: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.help.summary = Importar un archivo multimedia al diario

journal.cli.importer.help.positional.header = argumentos posicionales:

journal.cli.importer.help.positional.media = { $indent }media                 Ruta a un archivo de audio o de texto

journal.cli.importer.help.options.header = opciones:

journal.cli.importer.help.opt.help = { $indent }-h, --help            mostrar este mensaje de ayuda y salir

journal.cli.importer.help.opt.timestamp = { $indent }Para archivos .txt/.md genéricos, usa --timestamp YYYYMMDD_HHMMSS o indica una fecha y hora con su desfase, como 2025-11-02T01:30:00-07:00. Usa --auto para tomar la marca de tiempo detectada.

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         Clasificar este archivo de audio o de texto, o estos datos del cuerpo, en FACET,

journal.cli.importer.help.opt.facet.line2 = { $indent }una de tus facetas que no están silenciadas, en vez de dejar que tu diario elija

journal.cli.importer.help.opt.facet.line3 = { $indent }(para datos del cuerpo: la faceta que guardó tu diario, o ninguna)

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            Guardar esta importación de datos del cuerpo sin faceta,

journal.cli.importer.help.opt.no.facet.line2 = { $indent }sin importar qué faceta se guardó como predeterminada

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       Obligatorio para indicar el tipo de fuente (ics, exportación de chat, imagen, PDF)

journal.cli.importer.help.opt.force = { $indent }--force               Volver a importar. Los segmentos previos de una grabación se conservan y la grabación queda duplicada. Las fuentes de datos del cuerpo crean una importación aparte

journal.cli.importer.help.opt.auto = { $indent }--auto                usar la marca de tiempo detectada

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             Mostrar lo que se importaría sin escribir en el diario

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   Confirmar que esta ejecución puede guardar resultados sensibles de la importación de datos del cuerpo

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  Cuando no se puede leer una fecha del archivo, omitirlo (exit 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }en lugar de fallar

journal.cli.importer.help.opt.backends = { $indent }--backends            Listar los backends de importación que se pueden sincronizar

journal.cli.importer.help.opt.save = { $indent }--save                Con --sync: descargar e importar archivos nuevos (por defecto, se hace una simulación)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      Listar los importadores de archivos disponibles

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Importar una carpeta de grabaciones Ogg Opus o un manifiesto JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }Carpeta: los nombres de archivo Limitless y --source-zone son obligatorios.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }Manifiesto: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }O usa local_civil y source_zone para indicar la hora de un elemento.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }Las rutas son absolutas o relativas al manifiesto.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }Las horas indicadas explícitamente en el manifiesto tienen prioridad sobre las de los nombres de archivo.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }Admite Ogg Opus mono/estéreo de un solo flujo; los demás contenedores quedan fuera.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }Muestra el tamaño antes de guardar; --dry-run no guarda nada.

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    Zona horaria para colecciones de audio en carpetas o para horas locales (p. ej. America/New_York)

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    Completar las partes sin guardar del plan ya fijado para una colección de audio

journal.cli.importer.help.opt.archive.status = { $indent }Mostrar un resumen del estado de una importación de colección de audio

journal.cli.importer.help.opt.archive.members = { $indent }Listar los elementos de una importación de colección de audio (usar con --offset y --limit)

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       Posición inicial en la lista de miembros

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         Cantidad máxima de elementos que se listan (100 por defecto, máximo 1000)

journal.cli.importer.help.opt.json.line1 = { $indent }--json                Mostrar resultados en JSON. Al guardar la colección de audio, se emiten objetos de progreso

journal.cli.importer.help.opt.json.line2 = { $indent }y un resultado final, un objeto JSON por línea.

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         Activar la salida detallada

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            Activar el registro de depuración

journal.cli.importer.list.header = Importadores de archivos:

journal.cli.importer.list.desc.ics = Importar eventos de archivos de calendario ICS o de un ZIP de exportación de Google Calendar

journal.cli.importer.list.desc.claude = Importar conversaciones de una exportación de chat de Claude

journal.cli.importer.list.desc.chatgpt = Importar conversaciones de una exportación de ChatGPT

journal.cli.importer.list.desc.gemini = Importar conversaciones de una exportación de Gemini o Bard de Google Takeout

journal.cli.importer.list.desc.document = Importar documentos y extraer texto e imágenes ráster mediante un proceso auxiliar

journal.cli.importer.list.desc.image = Importar una sola imagen y describir su contenido con un modelo de visión

journal.cli.importer.list.desc.journal.archive = Integrar en el diario actual un archivo comprimido exportado de un diario

journal.cli.importer.list.desc.apple.health = Previsualizar datos de export.xml de Apple Health sin escribir en el diario

journal.cli.importer.list.desc.oura = Previsualizar documentos JSON de la API v2 de Oura (datos de prueba sintéticos; el guardado queda pendiente de habilitación en una fase posterior)

journal.cli.importer.list.desc.strava = Entrenamientos de una descarga de Strava (solo se lee su activities.csv)

journal.cli.importer.list.desc.evernote = Notas de una exportación de Evernote

journal.cli.importer.backends.header = Backends sincronizables:

journal.cli.importer.skipped.already = Importación omitida: este archivo ya se importó; usa --force para importarlo de nuevo

journal.cli.importer.skipped.no.date = Importación omitida: no se pudo leer la fecha del archivo; indica una con --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.skipped.confirm.date = Importación omitida: la fecha del archivo necesita confirmación; vuelve a ejecutarlo con --timestamp o --auto

journal.cli.importer.timestamp.confirm = marca de tiempo detectada { $timestamp }; vuelve a ejecutarlo con --timestamp { $timestamp } o --auto

journal.cli.importer.generic.text.complete = Importación genérica de texto completa: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = no se encontraron marcas de tiempo en las intervenciones de este archivo. quedó como un solo segmento a la hora de inicio de la importación, con cada línea tal como estaba escrita.

journal.cli.importer.generic.text.untimed.line2 = si tus transcripciones usan un formato de tiempo que el diario todavía no puede leer, pídenos que lo agreguemos: { $url }

journal.cli.importer.sync.complete = sincronización de { $backend } completa: saved={ $saved } errors={ $errors }

journal.cli.importer.plaud.preview.complete = Vista previa de sincronización de Plaud completa: files={ $files }

journal.cli.importer.source.preview = vista previa de { $source }: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.source.complete = importación de { $source } completa: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = falló la importación de { $source }: { $detail }

journal.cli.importer.source.archive.complete = importación de { $source } completa: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.body.zones.under.hour = menos de una hora de { $source } puede mostrarse a la hora equivocada: se guardó en una zona horaria distinta de la que este diario guarda para { $source }.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] 1 hora de { $source } puede mostrarse a la hora equivocada: se guardó en una zona horaria distinta de la que este diario guarda para { $source }.
    [many] { $count } horas de { $source } pueden mostrarse a la hora equivocada: se guardaron en una zona horaria distinta de la que este diario guarda para { $source }.
   *[other] { $count } horas de { $source } pueden mostrarse a la hora equivocada: se guardaron en una zona horaria distinta de la que este diario guarda para { $source }.
    }

journal.cli.importer.body.days.hidden =
    { $quantity ->
        [one] 1 día de datos del cuerpo estaba oculto en el archivo comprimido, así que también está oculto en este diario.
        [many] { $count } días de datos del cuerpo estaban ocultos en el archivo comprimido, así que también están ocultos en este diario.
       *[other] { $count } días de datos del cuerpo estaban ocultos en el archivo comprimido, así que también están ocultos en este diario.
    }

journal.cli.importer.source.archive.already.present = la importación de { $source } no fusionó nada: el contenido del archivo comprimido ya está presente

journal.cli.importer.source.archive.incomplete = importación de { $source } incompleta: { $detail }

journal.cli.importer.plaud.begin.invalid.redirect = URI de redirección de Plaud no válido

journal.cli.importer.plaud.begin.loopback.bind = no se pudo abrir el puerto local para recibir la respuesta del inicio de sesión

journal.cli.importer.plaud.begin.random.failed = no se pudo generar el identificador de inicio de sesión

journal.cli.importer.plaud.failure.token.refused = el acceso está vencido o fue revocado; vuelve a iniciar sesión en la configuración.

journal.cli.importer.plaud.failure.catalogue = no se pudo consultar el catálogo

journal.cli.importer.plaud.failure.manifest = no se pudo encontrar una coincidencia para la importación

journal.cli.importer.plaud.failure.temporary.url = no se pudo obtener la URL de descarga

journal.cli.importer.plaud.failure.audio.not.ready = el enlace de descarga del audio todavía no está listo; se volverá a intentar en la siguiente sincronización

journal.cli.importer.plaud.failure.download = falló la descarga

journal.cli.importer.plaud.failure.pipeline = no se pudo importar

journal.cli.importer.plaud.sync.missing.credential = La credencial de Plaud no está configurada

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = No se pudo guardar el estado de sincronización de Plaud: { $message }

journal.cli.importer.plaud.connect.detail.denied = no se aprobó el inicio de sesión

journal.cli.importer.plaud.connect.detail.callback.invalid = la dirección de inicio de sesión no era válida

journal.cli.importer.plaud.connect.detail.exchange.failed = no se pudo terminar de iniciar sesión

journal.cli.importer.plaud.connect.detail.cancelled = inicio de sesión cancelado

journal.cli.importer.plaud.connect.detail.expired = se agotó el tiempo del intento de inicio de sesión

journal.cli.importer.plaud.connect.detail.busy = ya hay otro inicio de sesión u otra sincronización en curso

journal.cli.importer.plaud.connect.detail.storage = no se pudo guardar el acceso en este diario

journal.cli.importer.oura.app.needed = este diario todavía no está conectado a una app que hayas registrado con Oura. registra una, luego ejecuta `solstone journal importer --connect oura` en una terminal y pega su identificador y su secreto de cliente. cómo: { $how }

journal.cli.importer.oura.app.prompt.intro = este diario todavía no está conectado a una app que hayas registrado con Oura. para conectar una:

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. inicia sesión en https://developer.ouraring.com y crea una app

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. agrega el URI de redirección http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. pega abajo el identificador y el secreto de cliente de la app

journal.cli.importer.oura.app.prompt.note = se guardan en la configuración de este diario y se usan solo para conectar con Oura. no se guarda nada hasta que Oura diga que sí. cómo: { $how }

journal.cli.importer.oura.app.prompt.client.id = identificador de cliente:

journal.cli.importer.oura.app.prompt.client.secret = secreto de cliente:

journal.cli.importer.oura.connect.failed.timeout = El inicio de sesión de Oura no terminó en cinco minutos, así que no se guardó nada. vuelve a ejecutarlo para reintentar.

journal.cli.importer.oura.connect.failed.declined = Oura no se conectó, así que no se guardó nada.

journal.cli.importer.oura.connect.failed.exchange = Oura no aceptó la conexión, así que no se guardó nada. revisa el secreto de cliente en la página de tu app en Oura y vuelve a ejecutarlo.

journal.cli.importer.oura.connect.failed.callback = El inicio de sesión de Oura usa el puerto 8765 de esta computadora, pero otro programa lo está usando. ciérralo y vuelve a ejecutar el comando.

journal.cli.importer.oura.connect.failed.browser = no se pudo abrir un navegador aquí. ejecuta esto en la computadora del diario, no por una sesión remota.

journal.cli.importer.body.facet.no.means.strava = si dices que no, los nuevos entrenamientos no aparecen en la vista de actividades, no se extraen personas ni cosas de ellos y los agentes limitados a algunas facetas no los verán. la búsqueda y la vista del cuerpo sí los muestran.

journal.cli.importer.body.facet.no.means.body = si dices que no, los nuevos entrenamientos y datos de sueño no aparecen en la vista de actividades, y los agentes limitados a algunas facetas no los verán. la búsqueda y la vista del cuerpo sí los muestran.

journal.cli.importer.body.facet.ask.existing = ¿quieres clasificar tus entrenamientos, tu sueño y otros datos del cuerpo en la faceta que llamaste { $facet }?

journal.cli.importer.body.facet.ask.make.body = ¿crear una faceta del cuerpo para tus entrenamientos, tu sueño y otros datos del cuerpo?

journal.cli.importer.body.facet.ask.unmute = tu faceta del cuerpo está silenciada. ¿la vuelves a activar para tus entrenamientos, tu sueño y otros datos del cuerpo?

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] si dices que sí, se moverá 1 entrenamiento que ya está en { $from }.
    [many] si dices que sí, se moverán { $count } entrenamientos que ya están en { $from }.
   *[other] si dices que sí, se moverán { $count } entrenamientos que ya están en { $from }.
}

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] si dices que sí, se puede mover hasta 1 registro que ya aparece en la vista de actividades, desde { $from }.
    [many] si dices que sí, se pueden mover hasta { $count } de registros que ya aparecen en la vista de actividades, desde { $from }.
   *[other] si dices que sí, se pueden mover hasta { $count } registros que ya aparecen en la vista de actividades, desde { $from }.
}

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = no se pudo guardar tu respuesta: { $error }

journal.cli.importer.body.apple.whole = una importación de Apple Health siempre lee toda la exportación, así que no acepta --date-from, --date-to ni --force. no se guardó nada; ejecútala de nuevo sin ellos.

journal.cli.importer.body.apple.already.ran = esta importación ya se ejecutó y no se importó nada. inicia una nueva desde la tarjeta de Apple Health.

journal.cli.importer.body.apple.card.only = --import-id solo sirve para guardar una exportación de Apple Health desde su tarjeta. no se importó nada.

journal.cli.importer.body.apple.unknown.import = --import-id no corresponde a ninguna importación. no se importó nada.

journal.cli.importer.body.apple.wrong.export = esa importación no contiene esta exportación, así que no se trajo nada.

journal.cli.importer.body.apple.reads.workouts = entrenamientos

journal.cli.importer.body.apple.reads.sleep = sueño

journal.cli.importer.body.apple.reads.mindful = tiempo de atención plena

journal.cli.importer.body.apple.reads.readings = frecuencia cardíaca y otras mediciones

journal.cli.importer.body.apple.reads.daily = totales diarios como pasos y distancia

journal.cli.importer.body.apple.reads.logged = entradas registradas como comida y síntomas

journal.cli.importer.body.apple.preview.intro = esto parece una exportación de Apple Health. al guardarla se lee lo siguiente: { $head } y { $tail }.

journal.cli.importer.body.apple.preview.span = abarca del { $first } al { $last }: { $workouts }, { $nights } (juntando las etapas del sueño), { $mindful }, { $readings }, { $daily } y { $logged }.

journal.cli.importer.body.apple.preview.moves =
    { $quantity ->
        [one] decir que sí puede mover hasta 1 registro ya listado bajo otra faceta.
        [many] decir que sí puede mover hasta { $count } registros ya listados bajo otra faceta.
       *[other] decir que sí puede mover hasta { $count } registros ya listados bajo otra faceta.
    }

journal.cli.importer.body.oura.bad.date = { $flag } requiere una fecha como 2026-01-31. { $text } no tiene ese formato. no se leyó nada.

journal.cli.importer.body.oura.window.zero = --window-days necesita al menos un día. no se leyó nada.

journal.cli.importer.body.oura.window.conflict = usa --window-days o fechas, no ambos. no se leyó nada.

journal.cli.importer.body.oura.date.to.needs.from = para usar --date-to, indica también --date-from. no se leyó nada.

journal.cli.importer.body.oura.range.future = el intervalo se extiende más allá de hoy. Oura todavía no tiene datos para esos días y no se leyó nada.

journal.cli.importer.error.preview.failed = no se pudo previsualizar la importación: { $error }

journal.cli.importer.error.stopped = se detuvo la importación

journal.cli.importer.connect.unknown.backend = Backend de conexión desconocido: { $backend }

journal.cli.importer.connect.available = Backends que puedes conectar: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura necesita tanto el ID de cliente como el secreto de cliente, así que no se guardó nada.

journal.cli.importer.connect.oura.done = Se estableció la conexión con Oura y quedó guardada en la configuración de este diario.

journal.cli.importer.connect.oura.scopes = permisos solicitados: { $scopes }

journal.cli.importer.sync.unknown.backend = Backend de sincronización desconocido: { $backend }

journal.cli.importer.sync.available = Backends disponibles: { $backends }

journal.cli.importer.error.zone.changed.preview = la zona horaria cambió después de la vista previa. vuelve a ver la vista previa antes de importar

journal.cli.importer.error.no.facet.conflict = argumento --no-facet: no se permite con el argumento --facet

journal.cli.importer.error.facets.unreadable = no se pudieron leer tus facetas, así que no se importó nada: { $error }

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" no está entre tus facetas sin silenciar. no se importó nada. tus facetas sin silenciar: { $enabled }

journal.cli.importer.error.facet.scope = --facet solo se puede usar con un archivo de audio, texto sin formato o datos del cuerpo. no se importó nada. vuelve a importar sin esa opción

journal.cli.importer.error.no.facet.scope = --no-facet solo se puede usar al importar datos del cuerpo. no se importó nada. vuelve a importar sin esa opción

journal.cli.importer.error.timestamp.format.offset = la marca de tiempo debe usar YYYYMMDD_HHMMSS o indicar una fecha y hora con su desfase, como 2025-11-02T01:30:00-07:00

journal.cli.importer.error.timestamp.format = la marca de tiempo debe tener formato YYYYMMDD_HHMMSS

journal.cli.importer.audio.failed = la importación de audio falló: { $error }

journal.cli.importer.audio.runtime.failed = falló el entorno de ejecución de la importación de audio: { $error }

journal.cli.importer.audio.manifest.failed = la importación de audio se guardó en tu diario, pero no se pudo marcar este archivo como importado, así que importarlo de nuevo lo agregaría una segunda vez: { $error }

journal.cli.importer.audio.processing.failed = el procesamiento de la importación de audio falló: { $segments }

journal.cli.importer.audio.processing.stalled = el audio todavía se estaba procesando cuando terminó la espera del importador: { $segments }

journal.cli.importer.audio.complete = Importación genérica de audio completa: { $outcome }

journal.cli.importer.audio.dropped.range = { $start } a { $end }

journal.cli.importer.audio.dropped.notice = no se pudo importar parte de esta grabación: { $ranges } desde el inicio. las demás partes están en tu diario. si vuelves a importar el archivo, se agregarán por segunda vez.

journal.cli.importer.text.failed = falló la importación de texto: { $error }

journal.cli.importer.text.unconfirmed = la importación de texto se guardó en tu diario, pero no se pudo confirmar que las entradas ya aparezcan en las búsquedas; vuelve a ejecutar el comando

journal.cli.importer.error.unknown.source = fuente de importación desconocida: { $source }

journal.cli.importer.error.apple.inspect = no se pudo revisar la exportación de Apple Health. vuelve a intentarlo con una exportación válida

journal.cli.importer.arg.usage = uso: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.arg.error = solstone journal importer: error: { $detail }

journal.cli.importer.arg.media.required = los siguientes argumentos son obligatorios: media

journal.cli.importer.arg.expected.one = argumento { $argument }: falta un valor

journal.cli.importer.arg.unrecognized = argumentos no reconocidos: { $arguments }

journal.cli.importer.arg.archive.identity.scope = --archive-identity solo es válido con --audio-archive

journal.cli.importer.arg.facet.scope = --facet solo es válido al importar un archivo de audio o de texto, o datos del cuerpo

journal.cli.importer.arg.offset.limit.scope = argumentos no reconocidos: --offset/--limit solo son válidos con --audio-archive-members

journal.cli.importer.arg.archive.conflict.commands = argumentos no reconocidos: comandos de colección de audio en conflicto

journal.cli.importer.arg.archive.conflict.flags = argumentos no reconocidos: opciones de colección de audio en conflicto

journal.cli.importer.arg.resume.scope = argumentos no reconocidos: --resume solo es válido con --audio-archive

journal.cli.importer.arg.source.zone.scope = argumentos no reconocidos: --source-zone solo es válido con --audio-archive

journal.cli.importer.arg.invalid.int = argumento { $flag }: valor int no válido: '{ $value }'

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity debe ser un identificador SHA-256

journal.cli.importer.audio.archive.failed = falló la colección de audio: { $error }

journal.cli.importer.audio.archive.zone.changed = la zona horaria cambió después de la vista previa. vuelve a ver la vista previa

journal.cli.importer.audio.archive.folder.needs.zone = una carpeta requiere --source-zone

journal.cli.importer.audio.archive.changed = la colección de audio cambió después de la vista previa. vuelve a previsualizarla

journal.cli.importer.audio.archive.dry.run.resume = usa --audio-archive-status para revisar una ejecución que ya fue admitida

journal.cli.importer.audio.archive.preview.line1 = vista previa de la colección de audio: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.admitted.line1 = colección de audio { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.span.line = intervalo: { $span }

journal.cli.importer.audio.archive.span.none = ninguno

journal.cli.importer.audio.archive.span.range = { $first } a { $last }

journal.cli.importer.audio.archive.left.out.inline = elementos omitidos: { $counts }

journal.cli.importer.audio.archive.progress.saved = guardado: { $saved } de { $total } ({ $tiles })

journal.cli.importer.audio.archive.complete.line2 = guardado: { $parts } en { $tiles }; pendientes de procesamiento: { $pending }, procesadas: { $processed }, no disponibles: { $unavailable }, rechazadas: { $rejected }

journal.cli.importer.audio.archive.status.failed = no se pudo consultar el estado de la colección de audio: { $error }

journal.cli.importer.audio.archive.status.summary = estado de la colección de audio: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.left.out.header = elementos omitidos:

journal.cli.importer.audio.archive.members.failed = no se pudieron listar los elementos de la colección de audio: { $error }

journal.cli.importer.audio.archive.members.summary = elementos de la colección de audio: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.registry.preview.failed = falló la vista previa de la importación: { $error }

journal.cli.importer.registry.originals.choice.unreadable = no se pudo leer la opción de conservar los originales. vuelve a abrir la importación para reintentar.

journal.cli.importer.registry.gemini.folder.unreadable = Falló la importación de Gemini. no se pudo leer la carpeta de exportación guardada.

journal.cli.importer.registry.found.nothing = falló la importación de { $source }: no se encontró nada para importar

journal.cli.importer.registry.originals.keep.failed = no se pudo conservar una copia del original. vuelve a intentarlo.

journal.cli.importer.registry.attempt.superseded = falló la importación de { $source }: el intento { $import_id }:{ $generation } fue sustituido

journal.cli.importer.registry.unconfirmed = la importación de { $source } se guardó en tu diario, pero no se pudo confirmar que las entradas ya aparezcan en las búsquedas; vuelve a ejecutar el comando

journal.cli.importer.registry.originals.cleanup.failed = se guardó en tu diario. no se pudo quitar la copia extra.

journal.cli.importer.registry.evernote.attachments.failed = Falló la importación de Evernote. { $error }

journal.cli.importer.registry.summary.pdf = importado: { $documents }

journal.cli.importer.registry.summary.image = se importó 1 imagen

journal.cli.importer.registry.archive.missing.provenance = falló la importación de { $source }: falta la procedencia del intento { $attempt }

journal.cli.importer.registry.archive.missing.facts = falló la importación de { $source }: faltan los datos del intento { $attempt }

journal.cli.importer.registry.archive.record.merge.failed = falló la importación de { $source }: no se pudieron registrar los resultados de la fusión: { $error }

journal.cli.importer.registry.archive.record.completed.failed = falló la importación de { $source }: no se pudo registrar el intento completado: { $error }

journal.cli.importer.registry.archive.record.attempt.failed = falló la importación de { $source }: no se pudo registrar el intento: { $error }

journal.cli.importer.registry.archive.error.and.record.failed = falló la importación de { $source }: { $error }; no se pudo registrar el intento: { $record_error }

journal.cli.importer.registry.strava.release.failed = no se pudieron liberar los entrenamientos colocados a la hora incorrecta

journal.cli.importer.registry.strava.discard.failed = no se pudo quitar el archivo de Strava preparado para importar: { $error }

journal.cli.importer.registry.strava.filing.failed = falló la importación de { $source }: no se pudieron archivar los entrenamientos: { $error }

journal.cli.importer.summary.conversations = importado: { $messages } de { $conversations } a lo largo de { $days }

journal.cli.importer.preview.chatgpt = { $messages } de una exportación de ChatGPT

journal.cli.importer.preview.claude = { $messages } de una exportación de chat de Claude

journal.cli.importer.preview.gemini = { $messages } de una exportación de Gemini

journal.cli.importer.preview.ics.none = No se encontraron datos ICS

journal.cli.importer.preview.ics.no.events = No se encontraron eventos en los datos ICS

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.summary.ics.base = importado: { $events } a lo largo de { $days }

journal.cli.importer.summary.ics.reason.no.change = { $count } sin fecha y hora de modificación

journal.cli.importer.summary.ics.reason.unknown.zone = { $count } en una zona horaria desconocida

journal.cli.importer.summary.ics.reason.invalid = ilegibles: { $count }

journal.cli.importer.summary.ics.skipped = ; { $skipped } sin listar por el día en que ocurren ({ $reasons })

journal.cli.importer.summary.ics.truncated.series =
    { $quantity ->
        [one] ; 1 serie periódica listada solo para sus últimas { $limit } fechas
        [many] ; { $count } series periódicas listadas solo para sus últimas { $limit } fechas
       *[other] ; { $count } series periódicas listadas solo para sus últimas { $limit } fechas
    }

journal.cli.importer.summary.ics.unexpandable.series =
    { $quantity ->
        [one] ; 1 serie periódica listada solo para su primera fecha
        [many] ; { $count } series periódicas listadas solo para su primera fecha
       *[other] ; { $count } series periódicas listadas solo para su primera fecha
    }

journal.cli.importer.summary.ics.over.limit = ; { $count } sin listar en su fecha correspondiente porque se superó el límite de { $limit } fechas por importación

journal.cli.importer.preview.document.none = No se encontraron documentos

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; ilegibles: { $unreadable } ({ $failures })

journal.cli.importer.summary.document = importado: { $documents } a lo largo de { $days } en { $segments }

journal.cli.importer.preview.image.one = 1 imagen ({ $format }, { $width }×{ $height })

journal.cli.importer.summary.image.none = No se encontró ninguna imagen legible

journal.cli.importer.summary.archive = exportación del diario: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.force.pdf.day.notice = nota: el nombre de este archivo indica { $fresh } y una importación anterior usó { $stored }. las fechas del PDF pueden determinar un día distinto. usa --timestamp para fijar la fecha. los segmentos existentes no se mueven.

journal.cli.backup.restore.hosted.choose.ambiguous = la instantánea '{ $snapshot }' coincidió con más de una copia de seguridad y no se puede elegir para restaurar.

journal.cli.backup.restore.hosted.choose.cancelled = se canceló la restauración antes de elegir una copia de seguridad.

journal.cli.backup.restore.hosted.choose.empty = no se encontraron copias de seguridad para esta restauración.

journal.cli.backup.restore.hosted.choose.heading = copias de seguridad disponibles:

journal.cli.backup.restore.hosted.choose.invalid = ingresa un número de la lista, un ID de instantánea o { $quit } para cancelar.

journal.cli.backup.restore.hosted.choose.missing = no se encontró ninguna copia de seguridad coincidente para la instantánea '{ $snapshot }'.

journal.cli.backup.restore.hosted.choose.noninteractive = hay varias copias de seguridad disponibles. vuelve a ejecutar con { $flag } para elegir una.

journal.cli.backup.restore.hosted.choose.prompt = ingresa el número de copia de seguridad o el ID de instantánea (o { $quit } para cancelar):

journal.cli.backup.restore.hosted.done = restauración completada.

journal.cli.backup.restore.hosted.done.snapshot = se restauró la copia de seguridad { $snapshot }.

journal.cli.backup.restore.hosted.error.capability = tu diario no pudo iniciar la sesión de restauración.

journal.cli.backup.restore.hosted.error.degraded = la restauración terminó con un problema y necesita atención.

journal.cli.backup.restore.hosted.error.failed = la restauración falló.

journal.cli.backup.restore.hosted.error.operation.missing = la restauración dejó de informar su estado antes de completarse.

journal.cli.backup.restore.hosted.error.portal.url = tu diario devolvió una URL de aprobación faltante o no segura.

journal.cli.backup.restore.hosted.error.recovery.mismatch = la instantánea o el subárbol solicitado no coincide con la recuperación pendiente ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = tu diario está en pausa recuperándose desde tu propio almacenamiento, no desde una copia de seguridad cifrada operada por { $company }. ejecuta { $cmd } en su lugar.

journal.cli.backup.restore.hosted.error.recovery.state = tu diario está en pausa por recuperación ({ $state }) y no puede empezar a restaurar una copia de seguridad cifrada operada por { $company } ahora. ejecuta { $cmd } para revisarlo.

journal.cli.backup.restore.hosted.error.refused = se rechazó la restauración.

journal.cli.backup.restore.hosted.error.subscription = la copia de seguridad cifrada todavía no está activada. termina de activarla en el portal de servicios y vuelve a intentar la restauración.

journal.cli.backup.restore.hosted.error.timeout = se agotó el tiempo de espera para aprobar la restauración.

journal.cli.backup.restore.hosted.help = uso: { $cmd }{ $line_break }{ $line_break }restaura una copia de seguridad cifrada operada por { $company } durante la configuración inicial o una recuperación en pausa de esa copia, por la conexión local del diario en ejecución.{ $line_break }{ $line_break }opciones:{ $line_break }  { $flag_file }  lee la clave de recuperación desde un archivo{ $line_break }  { $flag_stdin }        lee la clave de recuperación desde la entrada estándar{ $line_break }  { $flag_snap }           ID de instantánea a restaurar (o verificar en recuperación){ $line_break }  { $flag_sub }       verifica el subárbol esperado{ $line_break }  { $flag_wait }       segundos de espera para aprobar en el portal de servicios (predeterminado: 900){ $line_break }  { $flag_poll }      segundos entre revisiones de estado (predeterminado: 2){ $line_break }  { $flag_no_qr }                     omite imprimir un código QR en la terminal{ $line_break }  { $flag_ascii }                  dibuja el código QR de la terminal con ASCII simple{ $line_break }  { $flag_json }                      imprime un resultado JSON (el enlace de aprobación va a stderr)

journal.cli.backup.restore.hosted.portal = aprueba la restauración en el portal de servicios (cualquier navegador): { $url }

journal.cli.backup.restore.hosted.prompt.key = clave de recuperación:

journal.cli.backup.restore.hosted.usage.missing.value = falta un valor para { $flag }.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } debe ser un número entero positivo de segundos.

journal.cli.backup.restore.hosted.usage.unknown = opción o argumento desconocido para { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = esperando aprobación en el portal de servicios…

journal.cli.client.error.target.unavailable = no se pudo conectar con el diario seleccionado. revisa que esté en ejecución y que el socket o puerto le pertenezca. para elegir un puerto TCP, define { $variable }.

journal.cli.client.network.pair.mark = Marca: { $mark }

journal.cli.client.qr.too.large = el enlace es demasiado largo para mostrarlo como código { $qr } en la terminal; copia el enlace de arriba.

journal.cli.importer.blog.by = por { $value }

journal.cli.importer.blog.choose = elegir…

journal.cli.importer.blog.clock = cuando se atrasó el reloj, ¿cuál de las dos deben usar estas entradas?

journal.cli.importer.blog.comments = incluir comentarios con sus autores

journal.cli.importer.blog.conflict = ¿agregar también esta versión de { $value } a tu diario?

journal.cli.importer.blog.current.mood = estado de ánimo registrado: { $value }

journal.cli.importer.blog.current.music = música: { $value }

journal.cli.importer.blog.description = traer publicaciones y comentarios de un blog antiguo a tu diario

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = la primera

journal.cli.importer.blog.future = entradas con fecha futura

journal.cli.importer.blog.kept = tu diario guardó una copia de tu exportación del blog

journal.cli.importer.blog.later = la segunda

journal.cli.importer.blog.links = referencias multimedia guardadas como enlaces: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = entradas sin una fecha utilizable

journal.cli.importer.blog.missingid = entradas sin un ID

journal.cli.importer.blog.name = nombre de este blog (usa el mismo nombre para sus otras exportaciones)

journal.cli.importer.blog.no = no

journal.cli.importer.blog.on = respuesta a la publicación { $value }

journal.cli.importer.blog.originals = conservar copias del contenido multimedia adjunto

journal.cli.importer.blog.orphans = respuestas sin una publicación coincidente en esta exportación: { $value }

journal.cli.importer.blog.other = otro sitio de blogs

journal.cli.importer.blog.partial = ¿continuar sin los elementos listados arriba?

journal.cli.importer.blog.platform = ¿de dónde proviene este blog?

journal.cli.importer.blog.reply = respuesta

journal.cli.importer.blog.revised = otra versión de esta entrada

journal.cli.importer.blog.revision = agregar esta versión

journal.cli.importer.blog.skip = omitir esta versión

journal.cli.importer.blog.skipped = entradas omitidas: { $value }

journal.cli.importer.blog.undated = fecha de respuesta desconocida; se muestra en la fecha de la publicación

journal.cli.importer.blog.unplacedmedia = contenido multimedia sin una publicación coincidente

journal.cli.importer.blog.untitled = publicación sin título

journal.cli.importer.blog.yes = sí

journal.cli.importer.blog.zone = zona horaria que usaba el blog

journal.cli.importer.keep.added = notas y entradas agregadas: { $value }

journal.cli.importer.keep.additional = otros detalles encontrados en estas notas: { $value }

journal.cli.importer.keep.already = notas que ya están en tu diario: { $value }

journal.cli.importer.keep.archived = incluir notas archivadas

journal.cli.importer.keep.calendar = para traer calendarios, elige la importación de calendario.

journal.cli.importer.keep.description = traer notas de Google Keep desde un ZIP de Google Takeout

journal.cli.importer.keep.keep.attachments = conservar una copia de los archivos adjuntos

journal.cli.importer.keep.labels = etiquetas en esta exportación: { $value }

journal.cli.importer.keep.match = ¿cómo debe agregar el diario { $value }?

journal.cli.importer.keep.media.failed = no se pudo leer { $value }. el archivo que subiste sigue disponible.

journal.cli.importer.keep.missing = no se pudieron traer estos archivos: { $value }

journal.cli.importer.keep.no = no

journal.cli.importer.keep.other = otras carpetas que quedaron fuera de esta importación: { $value }

journal.cli.importer.keep.partial = continuar con las notas y archivos adjuntos disponibles

journal.cli.importer.keep.pending = una importación anterior todavía está terminando. vuelve a intentarlo cuando termine.

journal.cli.importer.keep.product = incluir Google Keep

journal.cli.importer.keep.retained = originales de archivos adjuntos conservados: { $value }

journal.cli.importer.keep.retention = esta opción aplica a los archivos adjuntos de las notas incluidas en esta importación. el diario deja fuera los demás archivos del ZIP.

journal.cli.importer.keep.revision.of = agregar como edición de { $value }

journal.cli.importer.keep.separate = agregar como una nota aparte

journal.cli.importer.keep.stale = tu importación cambió. revísala de nuevo antes de empezar.

journal.cli.importer.keep.trash = incluir notas de la papelera

journal.cli.importer.keep.untitled = nota sin título

journal.cli.importer.keep.yes = sí

journal.cli.importer.linkedin.added = elementos agregados: { $value }

journal.cli.importer.linkedin.already = ya se habían traído antes: { $value }

journal.cli.importer.linkedin.article = artículo de LinkedIn

journal.cli.importer.linkedin.articleundated = la exportación no indica cuándo se publicó esto

journal.cli.importer.linkedin.badrows = elementos que quedaron fuera porque no se pudieron leer: { $value }

journal.cli.importer.linkedin.basic = esta exportación no tiene publicaciones, comentarios ni reacciones. si solicitaste el archivo de datos más grande, LinkedIn los envía en un segundo correo, hasta dos días después. importa también ese ZIP, y solo se agrega lo nuevo.

journal.cli.importer.linkedin.career = tu perfil de LinkedIn

journal.cli.importer.linkedin.careernote = lo que tu perfil mostraba el { $value }, no algo que ocurrió ese día

journal.cli.importer.linkedin.chats = chats de LinkedIn que no se trajeron: { $value }

journal.cli.importer.linkedin.comment = comentario de LinkedIn

journal.cli.importer.linkedin.companyfollow = seguimiento de una empresa en LinkedIn

journal.cli.importer.linkedin.connectedwith = te conectaste en LinkedIn con { $value }

journal.cli.importer.linkedin.connections = nuevos contactos de LinkedIn: { $value }

journal.cli.importer.linkedin.course = curso terminado de LinkedIn Learning

journal.cli.importer.linkedin.description = traer tus publicaciones, comentarios, contactos, eventos y mensajes desde una exportación de LinkedIn

journal.cli.importer.linkedin.drafts = borradores de artículos que quedaron fuera: { $value }

journal.cli.importer.linkedin.edited = editados desde que los trajiste por primera vez, se dejaron como estaban: { $value }

journal.cli.importer.linkedin.endorsementgiven = validación de aptitud de LinkedIn que diste

journal.cli.importer.linkedin.endorsementreceived = validación de aptitud de LinkedIn que recibiste

journal.cli.importer.linkedin.event = evento de LinkedIn

journal.cli.importer.linkedin.eventnote = aparece en tus eventos de LinkedIn. la exportación no indica si fuiste.

journal.cli.importer.linkedin.facts = en las páginas de las personas, mostrar cuándo se conectaron y el empleo que indicaba LinkedIn, si la exportación lo tiene

journal.cli.importer.linkedin.jobapplication = solicitud de empleo en LinkedIn

journal.cli.importer.linkedin.jobs = incluir empleos que solicitaste o guardaste

journal.cli.importer.linkedin.jobsfound = empleos que solicitaste o guardaste y que quedaron fuera: { $value }

journal.cli.importer.linkedin.left = otros archivos de esta exportación que no se abrieron: { $value }

journal.cli.importer.linkedin.listedthen = LinkedIn indicaba { $value } al { $day }

journal.cli.importer.linkedin.matched = personas en tu diario con el mismo nombre completo que un contacto: { $value }. esto cambia a medida que cambian las personas en tu diario.

journal.cli.importer.linkedin.media = la foto o el video que acompañaba esto no se trajo

journal.cli.importer.linkedin.memberfollow = seguimiento en LinkedIn

journal.cli.importer.linkedin.messagedrafts = borradores de mensajes que quedaron fuera: { $value }

journal.cli.importer.linkedin.messagesadded = mensajes agregados: { $value }

journal.cli.importer.linkedin.namelessnotes = notas de invitación que quedaron fuera porque la exportación no indica a qué chat pertenecen: { $value }

journal.cli.importer.linkedin.newchats = chats de LinkedIn con mensajes para agregar: { $value }

journal.cli.importer.linkedin.nothing = esto no parece ser el archivo de datos más grande de LinkedIn. solicita ese e importa su ZIP.

journal.cli.importer.linkedin.partial = continuar sin los archivos que no se pudieron leer

journal.cli.importer.linkedin.post = publicación de LinkedIn

journal.cli.importer.linkedin.reach = desde cuándo traer los mensajes de LinkedIn

journal.cli.importer.linkedin.reaction = reacción de LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = reacción: celebrar

journal.cli.importer.linkedin.reactioncurious = reacción: curiosidad

journal.cli.importer.linkedin.reactionfunny = reacción: divertido

journal.cli.importer.linkedin.reactioninsightful = reacción: interesante

journal.cli.importer.linkedin.reactionlike = reacción: me gusta

journal.cli.importer.linkedin.reactionlove = reacción: me encanta

journal.cli.importer.linkedin.reactionsupport = reacción: apoyar

journal.cli.importer.linkedin.receivedfrom = escrito sobre ti por { $value }:

journal.cli.importer.linkedin.recommendationgiven = recomendación de LinkedIn que escribiste

journal.cli.importer.linkedin.recommendationreceived = recomendación de LinkedIn sobre ti

journal.cli.importer.linkedin.repost = publicación compartida en LinkedIn

journal.cli.importer.linkedin.savedjob = empleo guardado en LinkedIn

journal.cli.importer.linkedin.sectioncertification = certificaciones

journal.cli.importer.linkedin.sectioneducation = educación

journal.cli.importer.linkedin.sectionheadline = titular

journal.cli.importer.linkedin.sectionposition = puestos de trabajo

journal.cli.importer.linkedin.sectionproject = proyectos

journal.cli.importer.linkedin.sectionpublication = publicaciones

journal.cli.importer.linkedin.sectionskill = aptitudes

journal.cli.importer.linkedin.sectionsummary = resumen

journal.cli.importer.linkedin.several = este ZIP contiene más de una exportación de LinkedIn. importa cada exportación en su propio ZIP.

journal.cli.importer.linkedin.small = incluir reacciones, votos en encuestas, seguimientos, validaciones de aptitudes y cursos terminados

journal.cli.importer.linkedin.smallfound = reacciones, votos en encuestas, seguimientos, validaciones de aptitudes y cursos terminados que quedaron fuera: { $value }

journal.cli.importer.linkedin.span = fechas en esta exportación: { $value }

journal.cli.importer.linkedin.twoyou = chat que quedó fuera porque dos perfiles en él podrían ser tuyos: { $value }

journal.cli.importer.linkedin.undated = elementos que quedaron fuera porque no tienen una fecha utilizable: { $value }

journal.cli.importer.linkedin.unfollowed = después dejaste de seguir

journal.cli.importer.linkedin.unnamed = contactos que quedaron fuera porque la exportación no indica su nombre: { $value }

journal.cli.importer.linkedin.unplaced = publicaciones, comentarios, reacciones, votos y publicaciones compartidas que quedaron fuera porque sus horas no son confiables: { $value }

journal.cli.importer.linkedin.unplacedmessages = mensajes que quedaron fuera porque la exportación no indica a qué chat pertenecen: { $value }

journal.cli.importer.linkedin.unreadable = no se pudieron leer estos archivos: { $value }

journal.cli.importer.linkedin.upcoming = eventos que todavía no ocurren y quedaron fuera: { $value }. importa una exportación posterior para agregarlos.

journal.cli.importer.linkedin.vote = voto en una encuesta de LinkedIn

journal.cli.importer.mem.description = traer tus notas y fotos desde una exportación de Mem

journal.cli.importer.mem.nothing = esto no parece ser el ZIP que Mem crea al exportar a tu computadora. en Mem, inicia una nueva exportación, elige "My Computer" y trae ese ZIP tal como está.

journal.cli.importer.mem.added = notas agregadas: { $value }

journal.cli.importer.mem.span = fechas de estas notas: { $value }

journal.cli.importer.mem.incomplete = Mem no pudo incluir todo en esta exportación. si el ZIP tiene un export-report.md, ahí se indica qué falta.

journal.cli.importer.mem.already = notas que ya están en tu diario: { $value }

journal.cli.importer.mem.undated = notas que quedaron fuera porque no tienen una fecha utilizable: { $value }

journal.cli.importer.mem.unread = notas que quedaron fuera porque no se pudieron leer: { $value }

journal.cli.importer.mem.recordings = grabaciones de audio y video que quedaron fuera: { $value }

journal.cli.importer.mem.files = otros archivos que quedaron fuera: { $value }

journal.cli.importer.mem.absent = archivos enlazados en tus notas que no están en el ZIP: { $value }

journal.cli.importer.mem.untitled = nota sin título

journal.cli.importer.mem.linked = del archivo enlazado { $value }:

journal.cli.importer.mem.collections = colecciones: { $value }

journal.cli.importer.mem.texts = archivos de texto que ninguna nota enlaza y que quedaron fuera: { $value }

journal.cli.importer.list.desc.apple.journal = entradas de una exportación de la app Diario de Apple

journal.cli.importer.list.desc.day.one = entradas y archivos adjuntos de una exportación { $slot2 } de { $slot1 }

journal.cli.importer.list.desc.daylio = estados de ánimo, actividades y notas de una exportación { $slot2 } de { $slot1 }

journal.cli.think.log.work.discovery = work discovery: pass took { $elapsed } ms over { $inspected } of { $days } days; ranked { $handed } tasks for the queue

journal.cli.client.error.port.closed = el acceso local por este puerto está cerrado. usa la cuenta en la que se ejecuta tu diario, revisa que hayas seleccionado el diario correcto y vuelve a intentarlo sin { $variable }.

journal.cli.backup.restore.begun.backup.not.found = la restauración falló: una restauración anterior se detuvo a medias, y la copia de seguridad que estaba copiando no está en el almacenamiento que ingresaste. si ingresaste detalles de almacenamiento la primera vez, ingresa los mismos. si no lo hiciste, ejecuta `solstone journal recovery retry`. o inicia un diario nuevo y elige restaurar durante la configuración inicial.

journal.cli.backup.skipped.turning.off = tu copia de seguridad se está desactivando y eliminando, así que esto no se ejecutó.

journal.cli.backup.destination.refused.setup.cut.short = una configuración inicial anterior ahí se interrumpió y no puede terminarse. usa una carpeta vacía en tu bucket. no se guardó nada.

journal.cli.backup.enable.refused.auth.failed = el destino rechazó las credenciales. no se activó nada.

journal.cli.backup.enable.refused.bucket.not.found = estas credenciales no pueden abrir un bucket con ese nombre. revisa el nombre del bucket en el repositorio. no se activó nada.

journal.cli.backup.enable.refused.locked = la copia de seguridad de ahí está ocupada. vuelve a intentarlo en breve. no se activó nada.

journal.cli.backup.enable.refused.other = no se pudo abrir el destino. revisa el repositorio y las credenciales, luego vuelve a intentarlo. no se activó nada.

journal.cli.backup.enable.refused.repository.key.refused = ya hay una copia de seguridad ahí que tu clave de recuperación no puede abrir. elige otro destino. no se activó nada.

journal.cli.backup.enable.refused.setup.cut.short = una configuración inicial anterior ahí se interrumpió y no puede terminarse. usa una carpeta vacía en tu bucket. no se activó nada.

journal.cli.backup.enable.refused.timeout = el destino no respondió a tiempo. revisa el repositorio y las credenciales, luego vuelve a intentarlo. no se activó nada.

journal.cli.backup.existing.enable = la copia de seguridad sigue desactivada. para usar esa copia, ejecuta { $command_enable } { $use_existing_backup_flag }.

journal.cli.backup.existing.lead = tu diario ya tiene una copia de seguridad ahí. si la usas, las copias nuevas se agregan a las que ya contiene. si una copia de tu diario en otra computadora también guarda copias ahí, las dos computadoras comparten una sola copia de seguridad: desactivarla y eliminarla en cualquiera de las dos la elimina para ambas.

journal.cli.backup.existing.switch = no se guardó nada. para usar esa copia, ejecuta de nuevo con { $confirm_new_repository_flag } { $use_existing_backup_flag }.

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] no se pudo leer { $count } archivo de tu copia de seguridad
    [many] no se pudieron leer { $count } de archivos de tu copia de seguridad
    *[other] no se pudieron leer { $count } archivos de tu copia de seguridad
}

journal.cli.backup.offload.restore.step.unreadable = ejecuta la misma restauración de nuevo. si eso no trae todo de vuelta, busca ayuda. hasta que todo vuelva, deja tu copia de seguridad como está: no la desactives ni cambies su destino. puede guardar la única copia de lo que no volvió.

journal.cli.backup.paused = la copia de seguridad está en pausa, así que no se ejecutó nada. ejecuta `{ $resume }` para reanudarla.

journal.cli.backup.prune.busy = hay una revisión de la copia de seguridad u otra limpieza en ejecución, así que esto no se ejecutó. vuelve a intentarlo más tarde.

journal.cli.backup.prune.damaged = una revisión encontró daño en tu copia de seguridad, así que la limpieza está en espera. busca ayuda con esto y deja la copia de seguridad como está hasta entonces: no la desactives ni cambies su destino.

journal.cli.backup.run.failure.not.turned.on.in.portal = La copia de seguridad falló: la copia de seguridad cifrada no está activada en el portal de servicios.

journal.cli.backup.run.taken.over = La copia de seguridad falló: otra copia de tu diario se hizo cargo de la copia de seguridad cifrada, así que aquí está desactivada.

journal.cli.backup.step.check.storage = si tu almacenamiento o sus credenciales cambiaron, elige "cambiar destino" en tu diario. para cualquier otra cosa, busca ayuda.

journal.cli.backup.step.find.storage = revisa que tu bucket y carpeta sigan ahí. si se movieron, elige "cambiar destino" en tu diario. si ya no están, busca ayuda antes de configurar uno nuevo.

journal.cli.backup.step.if.this.stays = si sigue igual, busca ayuda.

journal.cli.backup.step.link.again = si es una copia vieja de tu diario, detenla y no la enlaces. si no, abre copia de seguridad en tu diario y elige "configurar la copia de seguridad" para reenlazarla. si sol pbc ya no guarda tu copia de seguridad anterior, esto inicia una nueva. si el enlace se rechaza de nuevo, busca ayuda.

journal.cli.backup.step.support = busca ayuda: { $support_link }

journal.cli.backup.step.try.by.hand = ejecuta `{ $command_run }` para volver a intentarlo. si vuelve a pasar, busca ayuda.

journal.cli.backup.step.turn.on.in.portal.then.try = actívala ahí y luego elige "hacer una copia de seguridad ahora" en tu diario. 30 días después de que se detuvo la copia de seguridad cifrada, sol pbc elimina la copia que guarda.

journal.cli.backup.teardown.question.command = para desactivar tu copia de seguridad y eliminar todo esto también, ejecuta: { $command }

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] nueva ejecución de colección de audio: { $run_id }
    [resume] ejecución de colección de audio reanudada: { $run_id }
   *[unchanged] ejecución de colección de audio, sin nada pendiente por guardar: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] no se pudo usar el archivo
    [unreadable] no se pudo leer el archivo
    [unsupported] dañado o no es un tipo de archivo que esta importación pueda usar
    [changed] el archivo cambió después de leerse por primera vez
    [bad_duration] la grabación está vacía
    [unsettled_time] no se conoce la hora de inicio
    [nonexistent_local_time] un cambio de horario omitió la hora de inicio
    [conflicting_evidence] las horas de inicio no coinciden
    [interval_conflict] se superpone con otra grabación
    [held_by_existing_run] ya está en otra ejecución
    [duplicate_member] la misma grabación ya está en esta ejecución
    [published_tile] ya hay algo guardado para ese horario
   *[other] otro motivo
}

journal.cli.importer.audio.archive.members.included = incluida

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } bytes, { $duration } ms): { $state }

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] la entrada de bloqueo persistente debe ser un archivo regular, pero es un directorio: { $path }
    [symlink] la entrada de bloqueo persistente debe ser un archivo regular, pero es un enlace simbólico: { $path }
    [fifo] la entrada de bloqueo persistente debe ser un archivo regular, pero es una tubería con nombre: { $path }
    [socket] la entrada de bloqueo persistente debe ser un archivo regular, pero es un socket: { $path }
    [reparse_point] la entrada de bloqueo persistente debe ser un archivo regular, pero es un punto de reanálisis: { $path }
   *[other] la entrada de bloqueo persistente no es un archivo regular: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] el elemento padre del bloqueo persistente debe ser un directorio, pero es un archivo regular: { $path }
    [symlink] el elemento padre del bloqueo persistente debe ser un directorio, pero es un enlace simbólico: { $path }
    [fifo] el elemento padre del bloqueo persistente debe ser un directorio, pero es una tubería con nombre: { $path }
    [socket] el elemento padre del bloqueo persistente debe ser un directorio, pero es un socket: { $path }
    [reparse_point] el elemento padre del bloqueo persistente debe ser un directorio, pero es un punto de reanálisis: { $path }
   *[other] el elemento padre del bloqueo persistente no es un directorio: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = el auxiliar ced terminó con el código { $code }: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = se detuvo el auxiliar ced antes de que terminara: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = el auxiliar ced no terminó en { $seconds } segundos

journal.cli.transcribe.sound.probe.helper.exit.code = el auxiliar de sondeo ced terminó con el código { $code }: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = se detuvo el auxiliar de sondeo ced antes de que terminara: { $stderr }

journal.cli.backup.destination.refused.access = tu almacenamiento denegó el acceso. revisa el nombre del bucket y que estas credenciales puedan leer, escribir y eliminar ahí. no se guardó nada.

journal.cli.backup.destination.refused.backup.key.refused = tu almacenamiento aceptó estas credenciales, pero la clave propia de tu diario no pudo abrir la copia de seguridad de ahí, así que no se guardó nada. pide ayuda con esto.

journal.cli.backup.enable.refused.access = tu almacenamiento denegó el acceso. revisa el nombre del bucket y que estas credenciales puedan leer, escribir y eliminar ahí. no se activó nada.

journal.cli.backup.offload.restore.reason.auth.failed = la clave que usa tu diario no pudo abrir tu copia de seguridad

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = la copia de seguridad cifrada no está activada en el portal de servicios, así que se detuvo la restauración

journal.cli.backup.prune.failure.not.turned.on.in.portal = Falló la limpieza: la copia de seguridad cifrada no está activada en el portal de servicios.

journal.cli.backup.restore.failure.access = la restauración falló: el destino denegó el acceso con estas credenciales; { $counters }.

journal.cli.backup.restore.failure.auth.failed = la restauración falló: la clave de recuperación ingresada no abre esta copia de seguridad; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = la restauración falló: estas credenciales no pueden abrir el bucket que indica el repositorio; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = la restauración falló: el destino rechazó las credenciales; { $counters }.

journal.cli.backup.restore.failure.locked = la restauración falló: la copia de seguridad en el destino está ocupada; { $counters }.

journal.cli.backup.restore.failure.repo.missing = la restauración falló: no hay ninguna copia de seguridad en el destino; { $counters }.

journal.cli.backup.restore.failure.timeout = la restauración falló: tardó demasiado y se detuvo; { $counters }.

journal.cli.backup.rotation.failure.backup.setup.changed = la configuración de tu copia de seguridad cambió antes de que terminara el cambio a una clave de recuperación nueva, así que volver a reemplazar la clave no puede terminarlo. ejecuta `{ $command_show }` y guarda la nueva, y conserva también la anterior. después pide ayuda.

journal.cli.backup.rotation.failure.credentials.refused = La rotación falló: el destino rechazó las credenciales.

journal.cli.backup.rotation.failure.journal.busy = sigue en curso otro cambio en tu diario. vuelve a intentarlo en un momento.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = La rotación falló: la copia de seguridad cifrada no está activada en el portal de servicios.

journal.cli.backup.rotation.failure.pds.recovery.bound = no se puede reemplazar tu clave de recuperación porque el servidor de datos personales de tu diario depende de ella.

journal.cli.backup.rotation.failure.recovery.key.refused = la clave de recuperación que tiene tu diario no abre esta copia de seguridad, así que no se puede reemplazar aquí. pide ayuda con esto.

journal.cli.backup.rotation.keys.changing = no terminó el cambio a una clave de recuperación nueva. ejecuta `{ $command_show }` y guarda la nueva, y conserva también la anterior. vuelve a reemplazar la clave para terminar con esa misma clave nueva. si no funciona, pide ayuda.

journal.cli.backup.rotation.keys.replaced = ejecuta `{ $command_show }` y guarda la clave que muestra. ahora es la que abre tu copia de seguridad.

journal.cli.backup.rotation.keys.unchanged = no se reemplazó tu clave de recuperación. conserva la que guardaste.

journal.cli.backup.teardown.already.off = la copia de seguridad ya está desactivada, así que no hay nada que desactivar.

journal.cli.client.erase.backups.unavailable.here = error: tu diario no puede quitar cosas de tus copias de seguridad. pasa { $skip_backups } para borrar solo de tu diario.

journal.cli.importer.instagram.archived = publicación archivada de Instagram
journal.cli.importer.instagram.chats = chats de Instagram que quedaron fuera: { $value }
journal.cli.importer.instagram.comment = comentario de Instagram
journal.cli.importer.instagram.left = otros archivos de esta exportación que no se abrieron: { $value }
journal.cli.importer.instagram.mediaonly = elige el ZIP con tu actividad de Instagram en formato JSON.
journal.cli.importer.instagram.newchats = chats de Instagram con mensajes para agregar: { $value }
journal.cli.importer.instagram.nothing = no hay publicaciones, historias, reels, comentarios ni chats de Instagram. elige un ZIP con tu actividad de Instagram en formato JSON.
journal.cli.importer.instagram.omitted = partes de mensajes que quedaron fuera, como reacciones o stickers: { $value }
journal.cli.importer.instagram.picturechoice = fotos de tus publicaciones e historias
journal.cli.importer.instagram.picturesinchats = traer copias pequeñas de las fotos de publicaciones, de historias y de los chats que traigas
journal.cli.importer.instagram.picturesonposts = traer copias pequeñas de las fotos de publicaciones e historias
journal.cli.importer.instagram.post = publicación de Instagram
journal.cli.importer.instagram.reach = desde cuándo traer los chats de Instagram
journal.cli.importer.instagram.reaction = "me gusta" de Instagram
journal.cli.importer.instagram.reel = reel de Instagram
journal.cli.importer.instagram.several = este ZIP contiene más de una exportación de Instagram. elige una exportación a la vez.
journal.cli.importer.instagram.small = incluir los me gusta
journal.cli.importer.instagram.smallfound = los me gusta que quedaron fuera: { $value }
journal.cli.importer.instagram.story = historia de Instagram
journal.cli.importer.instagram.videos = videos y audio que quedaron fuera de publicaciones, historias y reels: { $value }
journal.cli.importer.telegram.actions = avisos de Telegram que quedaron fuera, como cuando alguien se une a un grupo: { $value }
journal.cli.importer.telegram.edits = cuando el mismo mensaje tiene otra redacción, tu diario conserva ambas versiones.
journal.cli.importer.telegram.extra = otros detalles que tu diario no reconoció: { $value }
journal.cli.importer.telegram.format = en Telegram Desktop, exporta tus chats en JSON. elige result.json, o comprime en ZIP la carpeta de exportación y elige el ZIP para incluir las fotos.
journal.cli.importer.telegram.limits = Telegram deja fuera los chats secretos. es posible que algunos grupos y canales solo muestren tus mensajes.
journal.cli.importer.telegram.local = mensajes sin zona horaria, fechados con la zona horaria de tu diario: { $value }
journal.cli.importer.telegram.loose = para incluir fotos, comprime en ZIP la carpeta que contiene result.json y elige el ZIP.
journal.cli.importer.telegram.media = videos, mensajes de voz, stickers y otros archivos que quedaron fuera: { $value }
journal.cli.importer.telegram.missingowner = este archivo no tiene ningún remitente que puedas elegir para identificarte. prueba exportar tus chats con la información de tu cuenta.
journal.cli.importer.telegram.omitted = fotos que decidiste dejar fuera: { $value }
journal.cli.importer.telegram.oneside = grupos y canales donde el archivo muestra solo tus mensajes: { $value }
journal.cli.importer.telegram.other = otras secciones y archivos que quedaron fuera: { $value }
journal.cli.importer.telegram.outside = mensajes fuera de las fechas que vas a traer: { $value }
journal.cli.importer.telegram.pictures = traer copias pequeñas de las fotos de estos chats
journal.cli.importer.telegram.reach = desde cuándo traer los chats de Telegram
journal.cli.importer.telegram.reactions = mensajes cuyas reacciones no aparecerán en el texto: { $value }
journal.cli.importer.telegram.unread = chats o mensajes que tu diario no pudo leer: { $value }
journal.cli.importer.telegram.unwritten = chats que quedaron fuera porque no hay ningún mensaje tuyo en este archivo ni en una importación anterior: { $value }
journal.cli.importer.tiktok.activity = comentarios y enlaces para agregar: { $value }
journal.cli.importer.tiktok.chats = chats de TikTok que quedaron fuera: { $value }
journal.cli.importer.tiktok.comment = tu comentario
journal.cli.importer.tiktok.favorites = traer enlaces a tus favoritos: { $value }
journal.cli.importer.tiktok.fields = campos que tu diario dejó fuera: { $value }
journal.cli.importer.tiktok.files = otros archivos (y cualquier foto o video) que quedaron fuera: { $value }
journal.cli.importer.tiktok.json = elige el archivo JSON de TikTok o el ZIP que lo contiene. si tienes archivos de texto, vuelve a pedir tus datos a TikTok y elige JSON.
journal.cli.importer.tiktok.liked = video que te gustó
journal.cli.importer.tiktok.likes = traer enlaces a videos que te gustaron: { $value }
journal.cli.importer.tiktok.newchats = chats de TikTok con mensajes para agregar: { $value }
journal.cli.importer.tiktok.outside = entradas posteriores a hoy que quedaron fuera: { $value }
journal.cli.importer.tiktok.post = video que publicaste
journal.cli.importer.tiktok.reach = desde cuándo traer los chats de TikTok
journal.cli.importer.tiktok.saved = favorito
journal.cli.importer.tiktok.sections = secciones que tu diario dejó fuera: { $value }
journal.cli.importer.tiktok.several = este ZIP contiene más de una exportación de TikTok. elige un archivo JSON a la vez.
journal.cli.importer.tiktok.unreadable = entradas que tu diario no pudo leer: { $value }
journal.cli.importer.tiktok.watch = traer tu historial de visualización: { $value }
journal.cli.importer.tiktok.watched = video que viste
journal.cli.importer.tiktok.zone = algunas horas no tienen zona horaria. tu diario las trata como UTC, así que algunas entradas pueden caer en otro día.
journal.cli.importer.whatsapp.dates = ¿cómo se escriben las fechas en este chat?
journal.cli.importer.whatsapp.held = ¿ya trajiste este chat a tu diario antes? { $value }
journal.cli.importer.whatsapp.invalid = elige un chat exportado desde WhatsApp como archivo de texto o un ZIP con un solo chat.
journal.cli.importer.whatsapp.legacy = ¿es el mismo chat que trajiste como texto? si es así, los mensajes que coincidan se quedarán donde están, sin su hora original de envío.
journal.cli.importer.whatsapp.mixed = algunas fechas empiezan por el día y otras por el mes. elige un orden para todas. los mensajes con fechas que no coincidan con ese orden quedarán fuera.
journal.cli.importer.whatsapp.notices = avisos del chat que quedaron fuera: { $value }
journal.cli.importer.whatsapp.omitted = mensajes con contenido multimedia que falta en la exportación: { $value }
journal.cli.importer.whatsapp.partial = solo pueden entrar los mensajes de este archivo. es posible que falten mensajes anteriores.
journal.cli.importer.whatsapp.photos = fotos incluidas en este chat: { $value }
journal.cli.importer.whatsapp.skipped = mensajes fuera de las fechas que elegiste o posteriores a hoy: { $value }
journal.cli.importer.whatsapp.untimed = mensajes que ya están en tu diario sin su hora original de envío: { $value }
journal.cli.importer.whatsapp.who = ¿qué nombre es el tuyo en este chat?
journal.cli.importer.whatsapp.zone = este archivo no tiene zona horaria. tu diario usará { $value }.

journal.cli.setup.after.logout.keeps.running = tu diario sigue ejecutándose después de que cierras sesión y se inicia cuando arranca esta computadora. para eso, la configuración inicial activó la permanencia (lingering) de tu cuenta, así que tus otros servicios en segundo plano también siguen ejecutándose, incluida la app de solstone. para desactivar la permanencia (lingering): { $command }

journal.cli.setup.after.logout.stops = tu diario se detiene cuando cierras sesión en esta computadora y, después de un reinicio, queda desactivado hasta que inicies sesión. para mantenerlo ejecutándose: { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] se conservó { $count } archivo de salida que esta ejecución no volvería a generar
        [many] se conservaron { $count } de archivos de salida que esta ejecución no volvería a generar
        *[other] se conservaron { $count } archivos de salida que esta ejecución no volvería a generar
    }

journal.cli.backup.step.guide = cuando la copia de seguridad no funciona: { $guide_link }

journal.cli.setup.clean.confirm.detail.clear.if.present = se borra si existe

journal.cli.setup.clean.confirm.detail.service.check = revisa si hay un servicio en ejecución y lo detiene

journal.cli.setup.clean.confirm.detail.service.linux = detiene y desactiva el servicio

journal.cli.setup.clean.confirm.detail.service.macos = se retira el servicio si está cargado y se quita su archivo plist

journal.cli.setup.clean.confirm.detail.updates.off = desactiva las actualizaciones automáticas

journal.cli.setup.clean.confirm.detail.windows.task = detiene y elimina la tarea

journal.cli.setup.clean.confirm.header.none = { $command } no encontró elementos para quitar en esta instalación; todo lo de abajo ya está ausente o marcado [{ $keep_marker }].

journal.cli.setup.clean.confirm.header.remove = { $command } planea quitar los elementos marcados [{ $remove_marker }] abajo y conservar los marcados [{ $keep_marker }].

journal.cli.setup.clean.confirm.label.agent.skill = skill de agente

journal.cli.setup.clean.confirm.label.config = configuración

journal.cli.setup.clean.confirm.label.launcher = lanzador de comandos

journal.cli.setup.clean.confirm.label.launcher.older = lanzador de comandos anterior

journal.cli.setup.clean.confirm.label.package.receipt = recibo de instalación del paquete

journal.cli.setup.clean.confirm.label.rclone.cache = caché de { $tool }

journal.cli.setup.clean.confirm.label.service = servicio en segundo plano

journal.cli.setup.clean.confirm.label.setup.backups = copias de seguridad de lanzadores de configuración inicial

journal.cli.setup.clean.confirm.label.setup.state = estado de configuración inicial del diario

journal.cli.setup.clean.confirm.label.skills.lock = bloqueo de skills

journal.cli.setup.clean.confirm.label.skills.state = estado de skills

journal.cli.setup.clean.confirm.label.update.service = servicio de actualizaciones automáticas

journal.cli.setup.clean.confirm.label.update.timer = temporizador de actualizaciones automáticas

journal.cli.setup.clean.confirm.label.windows.app.icon = ícono de la app del diario

journal.cli.setup.clean.confirm.label.windows.app.settings = configuración de la app del diario

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = configuración temporal de la app del diario

journal.cli.setup.clean.confirm.label.windows.app.window = datos de la ventana de la app del diario

journal.cli.setup.clean.confirm.label.windows.resume.entry = entrada de reanudación al iniciar sesión

journal.cli.setup.clean.confirm.label.windows.resume.script = script de reanudación al iniciar sesión

journal.cli.setup.clean.confirm.label.windows.task = tarea programada

journal.cli.setup.clean.confirm.label.windows.task.xml = definición de tarea en segundo plano

journal.cli.setup.clean.confirm.label.windows.update.receipt = recibo de actualización

journal.cli.setup.clean.confirm.marker.keep = conservar

journal.cli.setup.clean.confirm.marker.remove = quitar

journal.cli.setup.clean.confirm.note.none = tu diario en sí queda intacto. si algún paso falla, la limpieza se detiene y se omiten los pasos siguientes; si todos los pasos salen bien, esta instalación se marca como desinstalada.

journal.cli.setup.clean.confirm.note.remove = tu diario en sí queda intacto. si algún paso falla, la limpieza se detiene y se omiten los pasos siguientes.

journal.cli.setup.clean.confirm.reason.journal = parte de tu diario

journal.cli.setup.clean.confirm.reason.launcher.other = no es el lanzador de esta instalación

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = se omite junto con el lanzador de comandos

journal.cli.setup.clean.confirm.reason.mismatch = la verificación de la instalación no coincidió

journal.cli.setup.clean.confirm.reason.not.file = se esperaba un archivo aquí

journal.cli.setup.clean.confirm.reason.not.folder = no es una carpeta normal

journal.cli.setup.clean.confirm.reason.other.install = otra instalación todavía lo usa

journal.cli.setup.clean.confirm.reason.other.install.unknown = no se pudieron revisar otras instalaciones

journal.cli.setup.clean.confirm.reason.service.step.skipped = se omite junto con el servicio en segundo plano

journal.cli.setup.clean.confirm.reason.skill.modified = difiere del skill de esta instalación

journal.cli.setup.clean.confirm.reason.skill.other = no es el skill de esta instalación

journal.cli.setup.clean.confirm.reason.unverified = no se pudo verificar este elemento; el paso puede fallar

journal.cli.setup.clean.confirm.reason.worktree = se omite en un worktree de git

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = tarea en segundo plano de windows

journal.cli.backup.offload.restore.storage.elsewhere = tu diario guardó en copia de seguridad algunas grabaciones de { $dates } en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.

journal.cli.backup.offload.restore.storage.skipped = algunas grabaciones que tu diario guardó en copia de seguridad en un almacenamiento anterior no volvieron.

journal.cli.backup.offload.restore.storage.unknown = tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $dates }. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.

journal.cli.backup.offload.restore.storage.elsewhere.days = {
    $days_quantity ->
        [one] tu diario guardó en copia de seguridad algunas grabaciones de { $days } día en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.
        [many] tu diario guardó en copia de seguridad algunas grabaciones de { $days } de días diferentes en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.
       *[other] tu diario guardó en copia de seguridad algunas grabaciones de { $days } días diferentes en un almacenamiento anterior. conserva ese almacenamiento. si puedes volver a él, puedes intentar restaurar esas grabaciones ahí.
}

journal.cli.backup.offload.restore.storage.unknown.days = {
    $days_quantity ->
        [one] tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $days } día. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.
        [many] tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $days } de días diferentes. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.
       *[other] tu diario no puede determinar en qué copia de seguridad están algunas grabaciones de { $days } días diferentes. conserva cualquier almacenamiento de copias de seguridad anterior hasta que lo sepas.
}

journal.cli.setup.narrate.step.warning = solstone journal setup: advertencia en { $name }: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = {
    $quantity ->
        [one] se conservó { $count } transcripción que todavía no puede volver a transcribirse. la configuración de transcripción muestra qué está esperando. vuelve a ejecutar esto cuando esté lista
        [many] se conservaron { $count } de transcripciones que todavía no pueden volver a transcribirse. la configuración de transcripción muestra qué están esperando. vuelve a ejecutar esto cuando estén listas
       *[other] se conservaron { $count } transcripciones que todavía no pueden volver a transcribirse. la configuración de transcripción muestra qué están esperando. vuelve a ejecutar esto cuando estén listas
}

journal.cli.backup.destination.concurrent = la copia de seguridad se activó durante la revisión, así que este destino no se guardó. { $error }

journal.cli.backup.destination.saved.unchecked = se guardó tu destino de copia de seguridad, pero tu diario no pudo revisarlo. { $error }

journal.cli.importer.body.apple.space.estimate = esta importación puede necesitar aproximadamente { $need } libres. el disco tiene { $free } libres. la importación se ejecutará de todos modos.

journal.cli.signin.store.locked = el llavero de la computadora donde se ejecuta tu diario está bloqueado. desbloquéalo y vuelve a intentarlo.

journal.cli.signin.store.unavailable = tu diario no puede abrir ahora el almacén de claves de la computadora donde se ejecuta tu diario. vuelve a intentarlo en un momento.

journal.cli.think.plan.muted = omitir { $name } por facetas silenciadas: { $facets }

journal.cli.think.plan.no.active = omitir { $name } porque no hay ninguna faceta activa

journal.cli.transcribe.parakeet.not.installed = los archivos de habla de Parakeet no están en esta computadora. descárgalos con { $command } y luego vuelve a ejecutar esto.

journal.cli.setup.clean.confirm.label.recognition.files = archivos de reconocimiento de voz y de texto

journal.cli.setup.clean.reason.journal.running = tu diario sigue en ejecución. sal de la app del diario, o detén tu diario si lo iniciaste en una terminal, y luego vuelve a ejecutar este comando
