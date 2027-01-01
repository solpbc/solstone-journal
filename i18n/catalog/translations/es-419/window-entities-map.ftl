journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.evidence.show.more =
    { $shown_quantity ->
        [one] mostrando { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. mostrar más
        [many] mostrando { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. mostrar más
       *[other] mostrando { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }. mostrar más
    }

journal.window.entities.connections.row.attendance =
    { $total_quantity ->
        [one] 1 evento en común · { $day }
        [many] { $total } eventos en común · { $day }
       *[other] { $total } eventos en común · { $day }
    }

journal.window.entities.connections.row.direct = { $total_quantity ->
        [one] 1 entrada · { $day }
        [many] { $total } de entradas · { $day }
        *[other] { $total } entradas · { $day }
    }

journal.window.entities.connections.summary =
    { $direct_quantity ->
        [one] { $direct } con evidencia directa · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } solo de eventos compartidos
        [many] { $direct } con evidencia directa · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } solo de eventos compartidos
       *[other] { $direct } con evidencia directa · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } solo de eventos compartidos
    }

journal.window.entities.connections.summary.with.calendar =
    { $direct_quantity ->
        [one] { $direct } con evidencia directa · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } solo de eventos compartidos · { $calendar_quantity ->
            [one] { $calendar }
            [many] { $calendar }
           *[other] { $calendar }
        } solo de tu calendario
        [many] { $direct } con evidencia directa · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } solo de eventos compartidos · { $calendar_quantity ->
            [one] { $calendar }
            [many] { $calendar }
           *[other] { $calendar }
        } solo de tu calendario
       *[other] { $direct } con evidencia directa · { $shared_quantity ->
            [one] { $shared }
            [many] { $shared }
           *[other] { $shared }
        } solo de eventos compartidos · { $calendar_quantity ->
            [one] { $calendar }
            [many] { $calendar }
           *[other] { $calendar }
        } solo de tu calendario
    }

journal.window.entities.connections.you.calendar.latest = solo en tu calendario · lo más reciente: { $day }

journal.window.entities.copy.voice.owner.notice = tu voz se administra en la página de hablantes, por separado de las muestras de voz de otras personas.

journal.window.entities.copy.voice.owner.open.speakers = abrir hablantes

journal.window.entities.copy.voice.remove.cancel = conservar muestra

journal.window.entities.copy.voice.remove.confirm = quitar muestra

journal.window.entities.copy.voice.remove.last.confirm = quitar la última muestra

journal.window.entities.copy.voice.remove.title = ¿quitar esta muestra de voz?

journal.window.entities.delete.all.items.gone =
    { $removed_quantity ->
        [one] ya no figura aquí.
        [many] ya no figuran aquí.
       *[other] ya no figuran aquí.
    }

journal.window.entities.delete.couldn.t.erase.that = no se pudo borrar esa entidad

journal.window.entities.delete.couldn.t.recover.that = no se pudo recuperar esa entidad

journal.window.entities.delete.detail.action.help = { $action_start }eliminar{ $action_end } { $description_start }mueve esta entidad a la papelera, donde puedes recuperarla hasta que se borre.{ $description_end }

journal.window.entities.delete.erased.from.your.journal =
    { $total_quantity ->
        [one] se borró { $total } entidad de tu diario
        [many] se borraron { $total } entidades de tu diario
       *[other] se borraron { $total } entidades de tu diario
    }

journal.window.entities.delete.erased.of =
    { $processed_quantity ->
        [one] se borró { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
        [many] se borraron { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
       *[other] se borraron { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        [one] lugar y notas en { $facets } faceta
        [many] lugar y notas en { $facets } de facetas
        *[other] lugar y notas en { $facets } facetas
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed =
    { $gone_quantity ->
        [one] { $gone } más ya no figura.
        [many] { $gone } más ya no figuran.
       *[other] { $gone } más ya no figuran.
    }

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
        [one] mira abajo o en la papelera.
        [many] búscalas abajo o en la papelera.
        *[other] búscalas abajo o en la papelera.
    }

journal.window.entities.delete.many.delete.entities =
    { $total_quantity ->
        [one] ¿eliminar { $total } entidad?
        [many] ¿eliminar { $total } entidades?
       *[other] ¿eliminar { $total } entidades?
    }

journal.window.entities.delete.many.erase.entities.now =
    { $total_quantity ->
        [one] ¿borrar { $total } entidad ahora?
        [many] ¿borrar { $total } entidades ahora?
       *[other] ¿borrar { $total } entidades ahora?
    }

journal.window.entities.delete.marked.many.couldn.t.be.moved.and =
    { $remaining_quantity ->
        [one] { $remaining } no se pudo mover y está marcada abajo.
        [many] { $remaining } no se pudieron mover y están marcadas abajo.
       *[other] { $remaining } no se pudieron mover y están marcadas abajo.
    }

journal.window.entities.delete.more.and.more =
    { $more_quantity ->
        [one] y { $more } más
        [many] y { $more } más
       *[other] y { $more } más
    }

journal.window.entities.delete.moved.of.to.the =
    { $processed_quantity ->
        [one] se movió { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } a la papelera
        [many] se movieron { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } a la papelera
       *[other] se movieron { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } a la papelera
    }

journal.window.entities.delete.moved.to.the.trash =
    { $total_quantity ->
        [one] se movió { $total } entidad a la papelera
        [many] se movieron { $total } entidades a la papelera
       *[other] se movieron { $total } entidades a la papelera
    }

journal.window.entities.delete.none.still.many.are.still.in.your.journal =
    { $remaining_quantity ->
        [one] { $remaining } sigue en tu diario, marcada abajo.
        [many] { $remaining } siguen en tu diario, marcadas abajo.
       *[other] { $remaining } siguen en tu diario, marcadas abajo.
    }

journal.window.entities.delete.noun.erased.from.your.journal = entidad borrada de tu diario

journal.window.entities.delete.other.items.gone =
    { $other_quantity ->
        [one] la otra ya no figura aquí.
        [many] las otras ya no figuran aquí.
       *[other] las otras ya no figuran aquí.
    }

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
        [one] la otra no se borró. mira abajo o en la papelera.
        [many] las otras no se borraron. búscalas abajo o en la papelera.
        *[other] las otras no se borraron. búscalas abajo o en la papelera.
    }

journal.window.entities.delete.partial.items.not.recovered =
    { $remaining_quantity ->
        [one] la otra sigue en la papelera. puedes volver a intentarlo desde ahí.
        [many] las otras siguen en la papelera. puedes volver a intentarlo desde ahí.
       *[other] las otras siguen en la papelera. puedes volver a intentarlo desde ahí.
    }

journal.window.entities.delete.pick.label.select.name = seleccionar { $entity_name }

journal.window.entities.delete.recovered.count =
    { $total_quantity ->
        [one] { $total } entidad recuperada
        [many] { $total } entidades recuperadas
       *[other] { $total } entidades recuperadas
    }

journal.window.entities.delete.recovered.of =
    { $processed_quantity ->
        [one] se recuperó { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
        [many] se recuperaron { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
       *[other] se recuperaron { $processed } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.delete.recovered.one = entidad recuperada

journal.window.entities.delete.selected.selected =
    { $selected_quantity ->
        [one] { $selected } seleccionada
        [many] { $selected } seleccionadas
       *[other] { $selected } seleccionadas
    }

journal.window.entities.delete.still.many.couldn.t.be.moved.and =
    { $remaining_quantity ->
        [one] { $remaining } no se pudo mover y sigue en tu diario, marcada abajo.
        [many] { $remaining } no se pudieron mover y siguen en tu diario, marcadas abajo.
       *[other] { $remaining } no se pudieron mover y siguen en tu diario, marcadas abajo.
    }

journal.window.entities.detail.aliases.other.names = también se conoce como: { $aliases }

journal.window.entities.detail.facets.count =
    { $facets_quantity ->
        [one] 1 faceta
        [many] { $facets } facetas
       *[other] { $facets } facetas
    }

journal.window.entities.detail.hero.clue.title = este nombre ayuda a clasificar momentos en { $facet }.

journal.window.entities.detail.id.description = este nombre parece un ID.

journal.window.entities.detail.last.mentioned.date = última mención: { $day }

journal.window.entities.detail.last.mentioned.full.day = última mención: { $day }

journal.window.entities.detected.hidden.heading = ocultos en { $facet_name }

journal.window.entities.detected.hidden.in.facet =
    { $hidden_quantity ->
        [one] 1 nombre oculto en { $facet_name }
        [many] { $hidden } nombres ocultos en { $facet_name }
       *[other] { $hidden } nombres ocultos en { $facet_name }
    }

journal.window.entities.detected.hidden.last.detected = última detección { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } todavía coincide con { $matched_name }, una entidad oculta.

journal.window.entities.detected.hidden.reappeared.open = abrir { $matched_name }

journal.window.entities.detected.hide.action = ocultar { $entity_name } en { $facet_name }

journal.window.entities.detected.hide.done = se ocultó { $entity_name } en { $facet_name }.

journal.window.entities.detected.hide.failed = no se pudo ocultar { $entity_name }. no cambió nada.

journal.window.entities.detected.page.range =
    { $total_quantity ->
        [one] mostrando { $first }–{ $last } de { $total } entidad detectada
        [many] mostrando { $first }–{ $last } de { $total } entidades detectadas
       *[other] mostrando { $first }–{ $last } de { $total } entidades detectadas
    }

journal.window.entities.detected.unhide.failed = no se pudo dejar de ocultar { $entity_name }. no cambió nada.

journal.window.entities.edit.type.leave.person.warning = si cambias el tipo "persona" por otro, se desactivan para esta entrada la identificación automática de hablantes y la coincidencia de rostros para fotos de perfil. las muestras guardadas se quedan en tu diario por si vuelves al tipo anterior.

journal.window.entities.faces.chosen.alt = foto de perfil de { $entity_name }

journal.window.entities.faces.confirmed.lede = elegiste esta foto de perfil para { $entity_name }.

journal.window.entities.faces.dismissed.lede = elegiste no usar foto de perfil para { $entity_name }. si aparecen otros rostros que podrían ser { $entity_name }, pueden mostrarse aquí.

journal.window.entities.faces.done.chosen = foto de perfil guardada para { $entity_name }.

journal.window.entities.faces.done.dismissed = sin foto de perfil para { $entity_name }.

journal.window.entities.faces.done.rejected = ok, no es { $entity_name }.

journal.window.entities.faces.face.alt = un rostro de una reunión el { $day } que podría ser { $entity_name }

journal.window.entities.faces.facet.hint = elige una foto de perfil para { $entity_name }

journal.window.entities.faces.from.day = de una reunión el { $day }

journal.window.entities.faces.not.them = no es { $entity_name }

journal.window.entities.faces.possible.lede = estos rostros de tus reuniones podrían ser { $entity_name }. no se usa ninguno hasta que elijas uno.

journal.window.entities.faces.possible.title = elige una foto de perfil para { $entity_name }

journal.window.entities.faces.suggested.title = ¿es { $entity_name }?

journal.window.entities.faces.unconfirmed.alt = un rostro de una reunión que podría ser { $entity_name }, sin confirmar

journal.window.entities.facet.detach.confirm = ¿dejar { $entity_name } fuera de { $facet_name }? nada sale de tu diario y puedes volver a agregar { $entity_name } cuando quieras.

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        [one] ¿dejar { $total } entidad fuera de { $facet_name }? nada sale de tu diario y puedes volver a agregar el nombre cuando quieras.
        [many] ¿dejar { $total } de entidades fuera de { $facet_name }? nada sale de tu diario y puedes volver a agregarlas cuando quieras.
        *[other] ¿dejar { $total } entidades fuera de { $facet_name }? nada sale de tu diario y puedes volver a agregarlas cuando quieras.
    }

journal.window.entities.facet.detach.done = se dejó fuera de { $facet_name }. { $entity_name } sigue en tu diario.

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        [one] se dejó { $total } entidad fuera de { $facet_name }. nada salió de tu diario.
        [many] se dejaron { $total } de entidades fuera de { $facet_name }. nada salió de tu diario.
        *[other] se dejaron { $total } entidades fuera de { $facet_name }. nada salió de tu diario.
    }

journal.window.entities.facet.detach.set.none = no se pudo dejar ninguna fuera de { $facet_name }.

journal.window.entities.facet.detach.set.part =
    { $total_quantity ->
            [one] entidad que quedó fuera de { $facet_name }: { $done } de { $total }.
            [many] entidades que quedaron fuera de { $facet_name }: { $done } de { $total }.
            *[other] entidades que quedaron fuera de { $facet_name }: { $done } de { $total }.
        }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        [one] { $remaining } no cambió y sigue seleccionada para que puedas volver a intentarlo.
        [many] { $remaining } no cambiaron y siguen seleccionadas para que puedas volver a intentarlo.
        *[other] { $remaining } no cambiaron y siguen seleccionadas para que puedas volver a intentarlo.
    }

journal.window.entities.facet.empty.heading = todavía no hay nada en { $facet_name }.

journal.window.entities.facet.membership.list = en { $leading_facets } y { $final_facet }

journal.window.entities.facet.membership.single = en { $facet_name }

journal.window.entities.hide.already.absent.count =
    { $existing_quantity ->
        [one] 1 ya estaba oculta o ausente.
        [many] { $existing } ya estaban ocultas o ausentes.
       *[other] { $existing } ya estaban ocultas o ausentes.
    }

journal.window.entities.hide.detail.action.help = { $action_start }ocultar{ $action_end } { $description_start }mueve esta entidad a la lista de entidades ocultas, donde puedes volver a mostrarla. las notas guardadas y las detecciones del nombre en facetas salen de la búsqueda y los agentes conectados no pueden acceder a ellas.{ $description_end }

journal.window.entities.hide.done.count =
    { $hidden_quantity ->
        [one] se ocultó 1 entidad.
        [many] se ocultaron { $hidden } entidades.
       *[other] se ocultaron { $hidden } entidades.
    }

journal.window.entities.hide.partial =
    { $remaining_quantity ->
        [one] ocultadas: { $hidden_quantity ->
        [one] { $hidden }
        [many] { $hidden }
       *[other] { $hidden }
    } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. el resto no se ocultó.
        [many] ocultadas: { $hidden_quantity ->
        [one] { $hidden }
        [many] { $hidden }
       *[other] { $hidden }
    } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. las demás no se ocultaron.
       *[other] ocultadas: { $hidden_quantity ->
        [one] { $hidden }
        [many] { $hidden }
       *[other] { $hidden }
    } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. las demás no se ocultaron.
    }

journal.window.entities.hide.paused.records =
    { $records_quantity ->
        [one] acción de ocultar en pausa: no se puede leer un registro de tu diario ({ $paths }).
        [many] acción de ocultar en pausa: no se pueden leer { $records } registros de tu diario ({ $paths }).
       *[other] acción de ocultar en pausa: no se pueden leer { $records } registros de tu diario ({ $paths }).
    }

journal.window.entities.hide.progress =
    { $done_quantity ->
        [one] ocultando… { $done } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
        [many] ocultando… { $done } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
       *[other] ocultando… { $done } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.hide.record.error = no se pudieron ocultar: no se puede leer un registro de tu diario ({ $record_detail }).

journal.window.entities.hide.selection.count =
    { $selected_quantity ->
        [one] ocultar { $selected }
        [many] ocultar { $selected }
       *[other] ocultar { $selected }
    }

journal.window.entities.hide.selection.progress =
    { $done_quantity ->
        [one] ocultando… { $done } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
        [many] ocultando… { $done } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
       *[other] ocultando… { $done } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.hide.undo.done =
    { $restored_quantity ->
        [one] se devolvió 1 entidad.
        [many] se devolvieron { $restored } entidades.
       *[other] se devolvieron { $restored } entidades.
    }

journal.window.entities.hide.undo.partial = { $failed_quantity ->
        [one] restauradas: { $restored_quantity ->
        [one] { $restored }
        [many] { $restored }
        *[other] { $restored }
    } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
        *[other] { $total }
    }. no se pudo devolver 1 y sigue en ocultas.
        [many] restauradas: { $restored_quantity ->
        [one] { $restored }
        [many] { $restored }
        *[other] { $restored }
    } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
        *[other] { $total }
    }. no se pudieron devolver { $failed }; siguen en ocultas.
        *[other] restauradas: { $restored_quantity ->
        [one] { $restored }
        [many] { $restored }
        *[other] { $restored }
    } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
        *[other] { $total }
    }. no se pudieron devolver { $failed }; siguen en ocultas.
    }

journal.window.entities.hide.undo.progress =
    { $restored_quantity ->
        [one] devolviendo… { $restored } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
        [many] devolviendo… { $restored } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
       *[other] devolviendo… { $restored } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    }

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        [one] puede que algunas facetas no hayan vuelto: no se puede leer un registro de tu diario ({ $paths }).
        [many] puede que algunas facetas no hayan vuelto: no se pueden leer { $records } de registros de tu diario ({ $paths }).
        *[other] puede que algunas facetas no hayan vuelto: no se pueden leer { $records } registros de tu diario ({ $paths }).
    }

journal.window.entities.hide.undo.records.missing.several.entities =
    { $records_quantity ->
        [one] algunas pueden haber vuelto sin todas sus facetas: no se puede leer un registro de tu diario ({ $paths }).
        [many] algunas pueden haber vuelto sin todas sus facetas: no se pueden leer { $records } registros de tu diario ({ $paths }).
       *[other] algunas pueden haber vuelto sin todas sus facetas: no se pueden leer { $records } registros de tu diario ({ $paths }).
    }

journal.window.entities.hide.undo.stopped =
    { $restored_quantity ->
        [one] se interrumpió la restauración después de recuperar { $restored } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. las demás siguen en la lista de entidades ocultas.
        [many] se interrumpió la restauración después de recuperar { $restored } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. las demás siguen en la lista de entidades ocultas.
       *[other] se interrumpió la restauración después de recuperar { $restored } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }. las demás siguen en la lista de entidades ocultas.
    }

journal.window.entities.list.heading.facet = entidades en { $facet_name }

journal.window.entities.list.last.mentioned.short.day = última mención { $day }

journal.window.entities.list.page.range = { $first }–{ $last } de { $total }

journal.window.entities.list.results.count =
    { $matched_quantity ->
        [one] { $matched } de { $total_quantity ->
        [one] { $total } entidad
        [many] { $total } entidades
       *[other] { $total } entidades
    }
        [many] { $matched } de { $total_quantity ->
        [one] { $total } entidad
        [many] { $total } entidades
       *[other] { $total } entidades
    }
       *[other] { $matched } de { $total_quantity ->
        [one] { $total } entidad
        [many] { $total } entidades
       *[other] { $total } entidades
    }
    }

journal.window.entities.list.select.all.count =
    { $total_quantity ->
        [one] seleccionar todas ({ $total })
        [many] seleccionar todas ({ $total })
       *[other] seleccionar todas ({ $total })
    }

journal.window.entities.list.selected.count = { $selected_quantity ->
    [one] { $selected } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } en la selección
    [many] { $selected } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } en la selección
   *[other] { $selected } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } en la selección
}

journal.window.entities.list.sort.name = por nombre

journal.window.entities.list.sort.recent = más recientes

journal.window.entities.list.sort.type = por tipo

journal.window.entities.merge.confirm.none = fusionar

journal.window.entities.merge.confirm.selection =
    { $selected_quantity ->
        [one] fusionar { $selected }
        [many] fusionar { $selected }
       *[other] fusionar { $selected }
    }

journal.window.entities.merge.keep.done =
    { $total_quantity ->
        [one] se mantuvo 1 par por separado.
        [many] se mantuvieron { $total } pares por separado.
       *[other] se mantuvieron { $total } pares por separado.
    }

journal.window.entities.merge.keep.none = mantener por separado

journal.window.entities.merge.keep.partial =
    { $failed_quantity ->
        [one] mantenidos por separado: { $processed_quantity ->
        [one] { $processed }
        [many] { $processed }
       *[other] { $processed }
    } de { $total_quantity ->
        [one] { $total } par
        [many] { $total } pares
       *[other] { $total } pares
    }. 1 sigue en la lista.
        [many] mantenidos por separado: { $processed_quantity ->
        [one] { $processed }
        [many] { $processed }
       *[other] { $processed }
    } de { $total_quantity ->
        [one] { $total } par
        [many] { $total } pares
       *[other] { $total } pares
    }. { $failed } siguen en la lista.
       *[other] mantenidos por separado: { $processed_quantity ->
        [one] { $processed }
        [many] { $processed }
       *[other] { $processed }
    } de { $total_quantity ->
        [one] { $total } par
        [many] { $total } pares
       *[other] { $total } pares
    }. { $failed } siguen en la lista.
    }

journal.window.entities.merge.keep.selection =
    { $selected_quantity ->
        [one] mantener { $selected } por separado
        [many] mantener { $selected } por separado
       *[other] mantener { $selected } por separado
    }

journal.window.entities.merge.merge.done =
    { $total_quantity ->
        [one] se fusionó 1 par.
        [many] se fusionaron { $total } pares.
       *[other] se fusionaron { $total } pares.
    }

journal.window.entities.merge.merge.partial =
    { $failed_quantity ->
        [one] fusionados: { $processed_quantity ->
        [one] { $processed }
        [many] { $processed }
       *[other] { $processed }
    } de { $total_quantity ->
        [one] { $total } par
        [many] { $total } pares
       *[other] { $total } pares
    }. no se pudo fusionar 1.
        [many] fusionados: { $processed_quantity ->
        [one] { $processed }
        [many] { $processed }
       *[other] { $processed }
    } de { $total_quantity ->
        [one] { $total } par
        [many] { $total } pares
       *[other] { $total } pares
    }. no se pudieron fusionar { $failed }.
       *[other] fusionados: { $processed_quantity ->
        [one] { $processed }
        [many] { $processed }
       *[other] { $processed }
    } de { $total_quantity ->
        [one] { $total } par
        [many] { $total } pares
       *[other] { $total } pares
    }. no se pudieron fusionar { $failed }.
    }

journal.window.entities.merge.pair.confirm.aria =
    { $pairs_quantity ->
        [one] ¿fusionar 1 par?
        [many] ¿fusionar { $pairs } pares?
       *[other] ¿fusionar { $pairs } pares?
    }

journal.window.entities.merge.pair.confirm.heading =
    { $pairs_quantity ->
        [one] ¿fusionar 1 par?
        [many] ¿fusionar { $pairs } pares?
       *[other] ¿fusionar { $pairs } pares?
    }

journal.window.entities.merge.preview.direction = { $source_name } se fusiona en { $target_name }

journal.window.entities.merge.preview.failed = no se pudo cargar la vista previa de la fusión. no se modificó nada.

journal.window.entities.merge.progress =
    { $done_quantity ->
        [one] fusionando… { $done } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] fusionando… { $done } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] fusionando… { $done } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.entities.merge.progress.initial =
    { $total_quantity ->
        [one] fusionando… 0 de { $total }
        [many] fusionando… 0 de { $total }
       *[other] fusionando… 0 de { $total }
    }

journal.window.entities.merge.unmerged.pair.count =
    { $pairs_quantity ->
        [one] 1 par más sale de la lista sin fusionarse: incluye una entidad absorbida en una fusión anterior de la lista.
        [many] { $pairs } pares más salen de la lista sin fusionarse: cada uno incluye una entidad absorbida en una fusión anterior de la lista.
       *[other] { $pairs } pares más salen de la lista sin fusionarse: cada uno incluye una entidad absorbida en una fusión anterior de la lista.
    }

journal.window.entities.notes.count =
    { $notes_quantity ->
        [one] 1 nota
        [many] { $notes } notas
       *[other] { $notes } notas
    }

journal.window.entities.observation.coverage = { $observations_quantity ->
        [one] { $observations } nota a lo largo de { $days_quantity ->
            [one] { $days } día
            [many] { $days } de días
           *[other] { $days } días
        }
        [many] { $observations } de notas a lo largo de { $days_quantity ->
            [one] { $days } día
            [many] { $days } de días
           *[other] { $days } días
        }
       *[other] { $observations } notas a lo largo de { $days_quantity ->
            [one] { $days } día
            [many] { $days } de días
           *[other] { $days } días
        }
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
        [one] mostrando la { $visible } más reciente de { $total_quantity ->
            [one] { $total } nota
            [many] { $total } de notas
           *[other] { $total } notas
        }
        [many] mostrando las { $visible } más recientes de { $total_quantity ->
            [one] { $total } nota
            [many] { $total } de notas
           *[other] { $total } notas
        }
       *[other] mostrando las { $visible } más recientes de { $total_quantity ->
            [one] { $total } nota
            [many] { $total } de notas
           *[other] { $total } notas
        }
    }

journal.window.entities.observation.grid.count = { $quantity ->
        [one] 1 nota
        [many] { $count } de notas
       *[other] { $count } notas
    }

journal.window.entities.observation.latest.day = día más reciente: { $day }

journal.window.entities.observation.none.with.entity = todavía no hay notas sobre { $entity_name } aquí.

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
        [one] mostrar { $observations } nota
        [many] mostrar todas las { $observations } de notas
       *[other] mostrar todas las { $observations } notas
    }

journal.window.entities.response.type.choices = elige { $choices } o { $last }.

journal.window.entities.response.alias.conflict = El alias '{ $alias }' entra en conflicto con la entidad '{ $conflicting_name }'.

journal.window.entities.response.alias.conflict.rename = El alias '{ $alias }' entra en conflicto con la entidad '{ $conflicting_name }'

journal.window.entities.response.ambiguity.dismiss.status = no se puede descartar la ambigüedad con estado { $ambiguity_status }

journal.window.entities.response.ambiguity.file.corrupt = el archivo de ambigüedad { $file_path } contiene una fila corrupta

journal.window.entities.response.entity.exists = La entidad '{ $entity_name }' ya existe

journal.window.entities.response.entity.merged.permanent = '{ $merged_id }' se fusionó con '{ $survivor_id }'. La fusión no se puede deshacer, así que ese nombre ya no se puede agregar como entidad nueva. Usa '{ $survivor_id }'.

journal.window.entities.response.entity.missing = No se encontró la entidad '{ $entity_id }'

journal.window.entities.response.entity.type.invalid = Tipo de entidad no válido { $entity_type }

journal.window.entities.response.entity.type.invalid.query = Tipo de entidad no válido: { $entity_type }

journal.window.entities.response.entity.type.invalid.write = Tipo de entidad no válido '{ $entity_type }'

journal.window.entities.response.facet.entity.missing = '{ $entity_name }' no está en esta faceta. primero agrega el nombre aquí y luego agrega notas.

journal.window.entities.response.ids.count.invalid = cantidad de ID no válida: { $id_count }

journal.window.entities.response.operation.already.undone = la operación { $operation_id } ya se deshizo

journal.window.entities.response.operation.id.invalid = id de operación no válido: { $operation_id }

journal.window.entities.response.operation.limit.invalid = límite no válido: { $limit }

journal.window.entities.response.principal.protected = esta operación no se permite en la entidad que te representa: { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } debe estar entre 0 y { $maximum }

journal.window.entities.response.query.integer.required = { $parameter_name } debe ser un número entero

journal.window.entities.response.summary.limit.bounded = el límite debe estar entre 0 y { $maximum }

journal.window.entities.scope.showing.facet = mostrando { $facet_name }

journal.window.entities.search.finding.names = buscando entidades que coincidan con "{ $query }"…

journal.window.entities.search.finding.type = buscando entidades de tipo { $entity_type }…

journal.window.entities.search.finding.type.and.names = buscando entidades de tipo { $entity_type } que coincidan con "{ $query }"…

journal.window.entities.search.none.match = ninguna entidad coincide con "{ $query }".

journal.window.entities.search.placeholder.entity.count =
    { $total_quantity ->
        [one] buscar en { $total } entidad
        [many] buscar entre { $total } entidades
       *[other] buscar entre { $total } entidades
    }

journal.window.entities.tidy.duplicate.count =
    { $pairs_quantity ->
        [one] { $pairs } posible duplicado
        [many] { $pairs } posibles duplicados
       *[other] { $pairs } posibles duplicados
    }

journal.window.entities.tidy.group.load.error = no se pudo cargar este grupo.

journal.window.entities.tidy.id.count =
    { $entities_quantity ->
        [one] { $entities } parece un ID
        [many] { $entities } parecen un ID
       *[other] { $entities } parecen un ID
    }

journal.window.entities.tooltip.entity.type = tipo: { $entity_type }

journal.window.entities.tooltip.facet.name = faceta: { $facet_name }

journal.window.entities.tooltip.last.mentioned.full.day = última mención: { $day }

journal.window.entities.tooltip.last.mentioned.short.day = última mención { $day }

journal.window.entities.tooltip.mention.days = 
    { $mentions_quantity ->
        [one] se detectó en { $mentions } de los últimos 30 días
        [many] se detectó en { $mentions } de los últimos 30 días
       *[other] se detectó en { $mentions } de los últimos 30 días
    }

journal.window.entities.tooltip.view.in.facet = Haz clic para ver en { $facet_name }

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = sugerido por { $agent_name }

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · alias: { $aliases }

journal.window.entities.trust.merge.action.named = fusionar en "{ $target_name }"

journal.window.entities.trust.merge.cancel = dejar por separado

journal.window.entities.trust.merge.confirm = ¿fusionar { $source_name } con { $target_name }? la fusión no se puede deshacer.

journal.window.entities.trust.merge.confirm.v2 = ¿fusionar "{ $source_name }" en "{ $target_name }"? no se puede deshacer y se conserva el nombre "{ $target_name }". las notas, las asociaciones con facetas, las muestras de voz y las fotos se reúnen bajo "{ $target_name }". "{ $source_name }" se conserva como otro nombre.

journal.window.entities.trust.merge.preview.also.joins = las notas, las asociaciones con facetas, las muestras de voz y las fotos se reúnen bajo "{ $target_name }". "{ $source_name }" se conserva como otro nombre.

journal.window.entities.trust.merge.preview.counts =
    { $voice_samples_quantity ->
        [one] muestras de voz agregadas: { $voice_samples } · muestras después de fusionar: { $voice_total_quantity ->
            [one] { $voice_total }
            [many] { $voice_total }
           *[other] { $voice_total }
        } · notas del nombre que se incorpora: { $notes_quantity ->
            [one] { $notes }
            [many] { $notes }
           *[other] { $notes }
        } · etiquetas de hablante modificadas: { $speaker_labels_quantity ->
            [one] { $speaker_labels }
            [many] { $speaker_labels }
           *[other] { $speaker_labels }
        } · registros de actividad modificados: { $activities_quantity ->
            [one] { $activities }
            [many] { $activities }
           *[other] { $activities }
        }
        [many] muestras de voz agregadas: { $voice_samples } · muestras después de fusionar: { $voice_total_quantity ->
            [one] { $voice_total }
            [many] { $voice_total }
           *[other] { $voice_total }
        } · notas del nombre que se incorpora: { $notes_quantity ->
            [one] { $notes }
            [many] { $notes }
           *[other] { $notes }
        } · etiquetas de hablante modificadas: { $speaker_labels_quantity ->
            [one] { $speaker_labels }
            [many] { $speaker_labels }
           *[other] { $speaker_labels }
        } · registros de actividad modificados: { $activities_quantity ->
            [one] { $activities }
            [many] { $activities }
           *[other] { $activities }
        }
       *[other] muestras de voz agregadas: { $voice_samples } · muestras después de fusionar: { $voice_total_quantity ->
            [one] { $voice_total }
            [many] { $voice_total }
           *[other] { $voice_total }
        } · notas del nombre que se incorpora: { $notes_quantity ->
            [one] { $notes }
            [many] { $notes }
           *[other] { $notes }
        } · etiquetas de hablante modificadas: { $speaker_labels_quantity ->
            [one] { $speaker_labels }
            [many] { $speaker_labels }
           *[other] { $speaker_labels }
        } · registros de actividad modificados: { $activities_quantity ->
            [one] { $activities }
            [many] { $activities }
           *[other] { $activities }
        }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
        [one] { $activities } actividad actualizada
        [many] { $activities } de actividades actualizadas
       *[other] { $activities } actividades actualizadas
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
        [one] { $aliases } alias agregado
        [many] { $aliases } de alias agregados
       *[other] { $aliases } alias agregados
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
        [one] { $emails } correo electrónico agregado
        [many] { $emails } de correos electrónicos agregados
       *[other] { $emails } correos electrónicos agregados
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
        [one] { $notes } nota movida
        [many] { $notes } de notas movidas
       *[other] { $notes } notas movidas
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
        [one] { $speaker_labels } etiqueta de hablante actualizada
        [many] { $speaker_labels } de etiquetas de hablante actualizadas
       *[other] { $speaker_labels } etiquetas de hablante actualizadas
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
        [one] { $voice_samples } muestra de voz agregada ({ $voice_total } después de fusionar)
        [many] { $voice_samples } de muestras de voz agregadas ({ $voice_total } después de fusionar)
       *[other] { $voice_samples } muestras de voz agregadas ({ $voice_total } después de fusionar)
    }

journal.window.entities.trust.merge.preview.no.counts = no hay notas, muestras de voz, etiquetas de hablante ni actividades para actualizar.

journal.window.entities.trust.merge.preview.photo.conflict = ambas tienen una foto de perfil elegida, así que se conserva la de "{ $target_name }".

journal.window.entities.trust.merge.preview.summary =
    { $aliases_quantity ->
        [one] alias agregados: { $aliases } · direcciones de correo electrónico agregadas: { $emails_quantity ->
            [one] { $emails }
            [many] { $emails }
           *[other] { $emails }
        }
        [many] alias agregados: { $aliases } · direcciones de correo electrónico agregadas: { $emails_quantity ->
            [one] { $emails }
            [many] { $emails }
           *[other] { $emails }
        }
       *[other] alias agregados: { $aliases } · direcciones de correo electrónico agregadas: { $emails_quantity ->
            [one] { $emails }
            [many] { $emails }
           *[other] { $emails }
        }
    }

journal.window.entities.trust.merge.swap.direction = conservar "{ $source_name }" como nombre en su lugar

journal.window.entities.unhide.done = se volvió a mostrar: { $entity_name }.

journal.window.entities.visible.text.detected.entities = entidades detectadas

journal.window.entities.voice.heading.count =
    { $samples_quantity ->
        [one] muestras de voz ({ $samples })
        [many] muestras de voz ({ $samples })
       *[other] muestras de voz ({ $samples })
    }

journal.window.entities.voice.remove.body = quita de forma definitiva esta muestra de la voz guardada de { $name }. las etiquetas de hablante ya asignadas se quedan como están. las grabaciones futuras no la usarán para identificar a { $name }.

journal.window.entities.voice.remove.body.unnamed = quita de forma definitiva esta muestra de la voz guardada de esta persona. las etiquetas de hablante ya asignadas se quedan como están. las grabaciones futuras no la usarán para identificarla.

journal.window.entities.voice.remove.last.body = quita de forma definitiva la última muestra de voz de { $name }. se deja de reconocer automáticamente la voz de { $name } hasta que la vuelvas a identificar. las etiquetas de hablante ya asignadas se quedan como están.

journal.window.entities.voice.remove.last.body.unnamed = quita de forma definitiva la última muestra de voz de esta persona. se deja de reconocer automáticamente su voz hasta que la vuelvas a identificar. las etiquetas de hablante ya asignadas se quedan como están.

journal.window.entities.voice.remove.last.title = ¿quitar la última muestra de voz de { $name }?

journal.window.entities.voice.remove.last.title.unnamed = ¿quitar la última muestra de voz de esta persona?

journal.window.entities.window.explanation.look.like.an.id = parecen un ID

journal.window.facets.activities.calendar.scheduled.title = en tu calendario en ese momento: { $meeting_title }

journal.window.facets.activities.edit.scope.helper = lo que escribas aquí se queda como lo escribiste. al guardar, se actualiza el resumen diario de este día. "tu relato de lo ocurrido" también pasa a las actividades que coinciden en otras facetas, y los textos de esas actividades se actualizan para coincidir.

journal.window.facets.activities.edit.scope.helper.body = lo que escribas aquí se queda como lo escribiste.

journal.window.facets.activities.empty.facet.day = no hay nada en { $facet_name } ese día

journal.window.facets.activities.evidence.duration.minutes =
    { $quantity ->
        [one] { $count } min
        [many] { $count } min
       *[other] { $count } min
    }

journal.window.facets.activities.evidence.segments.mixed =
    { $quantity ->
        [one] 1 segmento de más de una fuente, { $time_range }
        [many] { $count } segmentos de más de una fuente, { $time_range }
       *[other] { $count } segmentos de más de una fuente, { $time_range }
    }

journal.window.facets.activities.evidence.segments.named =
    { $quantity ->
        [one] 1 segmento de { $stream_name }, { $time_range }
        [many] { $count } segmentos de { $stream_name }, { $time_range }
       *[other] { $count } segmentos de { $stream_name }, { $time_range }
    }

journal.window.facets.activities.evidence.segments.unknown =
    { $quantity ->
        [one] 1 segmento de una fuente desconocida, { $time_range }
        [many] { $count } segmentos de una fuente desconocida, { $time_range }
       *[other] { $count } segmentos de una fuente desconocida, { $time_range }
    }

journal.window.facets.activities.evidence.show.all.count =
    { $quantity ->
        [one] mostrar { $count } segmento
        [many] mostrar todos los { $count } segmentos
       *[other] mostrar todos los { $count } segmentos
    }

journal.window.facets.activities.hidden.footer.count =
    { $quantity ->
        [one] { $count } actividad oculta ese día
        [many] { $count } actividades ocultas ese día
       *[other] { $count } actividades ocultas ese día
    }

journal.window.facets.activities.hidden.showing.count =
    { $quantity ->
        [one] mostrando { $count } oculta
        [many] mostrando { $count } ocultas
       *[other] mostrando { $count } ocultas
    }

journal.window.facets.activities.hide.group.confirm.action = ocultar los { $count }

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
    [one] este registro está vinculado a otro a lo largo de { $days } días. si lo ocultas, los { $total } se ocultan de las vistas, la búsqueda y las nuevas solicitudes de agentes. los datos de tus entrenamientos quedan intactos y puedes activar "mostrar ocultas" cuando quieras.
    [many] este registro está vinculado a otros { $others } a lo largo de { $days } días. si lo ocultas, los { $total } se ocultan de las vistas, la búsqueda y las nuevas solicitudes de agentes. los datos de tus entrenamientos quedan intactos y puedes activar "mostrar ocultas" cuando quieras.
   *[other] este registro está vinculado a otros { $others } a lo largo de { $days } días. si lo ocultas, los { $total } se ocultan de las vistas, la búsqueda y las nuevas solicitudes de agentes. los datos de tus entrenamientos quedan intactos y puedes activar "mostrar ocultas" cuando quieras.
}

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
    [one] este registro está vinculado a otro. si lo ocultas, los { $total } se ocultan de las vistas, la búsqueda y las nuevas solicitudes de agentes. los datos de tus entrenamientos quedan intactos y puedes activar "mostrar ocultas" cuando quieras.
    [many] este registro está vinculado a otros { $others }. si lo ocultas, los { $total } se ocultan de las vistas, la búsqueda y las nuevas solicitudes de agentes. los datos de tus entrenamientos quedan intactos y puedes activar "mostrar ocultas" cuando quieras.
   *[other] este registro está vinculado a otros { $others }. si lo ocultas, los { $total } se ocultan de las vistas, la búsqueda y las nuevas solicitudes de agentes. los datos de tus entrenamientos quedan intactos y puedes activar "mostrar ocultas" cuando quieras.
}

journal.window.facets.activities.hide.group.confirm.cancel = mantener visible

journal.window.facets.activities.hide.group.confirm.title = ¿ocultar los { $count } registros de entrenamiento?

journal.window.facets.activities.history.changed.fields =
    { $field_group ->
       *[title] cambiaste el título
        [description] cambiaste la descripción
        [details] cambiaste tu relato
        [title-description] cambiaste el título y la descripción
        [title-details] cambiaste el título y tu relato
        [description-details] cambiaste la descripción y tu relato
        [title-description-details] cambiaste el título, la descripción y tu relato
    }

journal.window.facets.activities.history.changed.unclassified = cambiaste{ $slot1 }

journal.window.facets.activities.history.corrected.lines =
    { $quantity ->
        [one] corregiste quién dijo 1 línea
        [many] corregiste quién dijo { $count } líneas
       *[other] corregiste quién dijo { $count } líneas
    }

journal.window.facets.activities.history.found.stream = se encontró en segmentos de { $stream_name }

journal.window.facets.activities.history.remove.description = quitar: { $recorded_change }

journal.window.facets.activities.history.suggested.agent = sugerida por { $agent }

journal.window.facets.activities.history.undo.receipt = se deshizo la edición. se está actualizando el resumen diario de este día.

journal.window.facets.activities.history.undo.receipt.body = se deshizo la edición.

journal.window.facets.activities.history.undo.subline = también revierte las actividades que coinciden.

journal.window.facets.activities.line.correction.help = tu respuesta corrige quién dijo las líneas que marques, sin cambiar sus voces. para enseñarle una voz a tu diario o revisar las voces que ya conoce, ve a { $speakers_start }hablantes{ $speakers_end }.

journal.window.facets.activities.line.drawer.count =
    { $quantity ->
        [one] 1 línea
        [many] { $count } líneas
       *[other] { $count } líneas
    }

journal.window.facets.activities.line.play.time = reproducir la línea a las { $time }

journal.window.facets.activities.line.question.selected =
    { $quantity ->
        [one] ¿quién dijo la línea que marcaste?
        [many] ¿quién dijo las { $count } líneas que marcaste?
       *[other] ¿quién dijo las { $count } líneas que marcaste?
    }

journal.window.facets.activities.people.recorded.more =
    { $quantity ->
        [one] con { $first_person }, { $second_person } y 1 persona más
        [many] con { $first_person }, { $second_person } y { $others } personas más
       *[other] con { $first_person }, { $second_person } y { $others } personas más
    }

journal.window.facets.activities.people.recorded.one = con { $person }

journal.window.facets.activities.people.recorded.two = con { $first_person } y { $second_person }

journal.window.facets.activities.response.detail.disallowed.fields = patch contiene campos no permitidos: { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = no se pudo leer la respuesta anterior a esta edición: { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } no es un segmento de esta actividad

journal.window.facets.activities.scope.selected.facet = mostrando { $facet_name }

journal.window.facets.activities.timeline.item.hidden = { $time_range }, { $facet_name }, oculta: { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }, { $facet_name }, { $stream_name }, oculta: { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }, { $facet_name }: { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }, { $facet_name }, { $stream_name }: { $activity_title }

journal.window.facets.awareness.response.detail.multiple.import.answers = indica solo una de estas opciones: { $slot1 }. se recibió { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = no existe la sección '{ $section_name }' en awareness

journal.window.facets.awareness.response.detail.unreadable.settings = no se pudo leer tu archivo de configuración en { $settings_path }. no se cambió tu configuración. repara el archivo o restaura { $slot3 } desde una copia de seguridad y luego vuelve a intentarlo.

journal.window.facets.curation.ambiguity.question = ¿cuál coincide con "{ $ambiguous_name }"?

journal.window.facets.curation.evidence.showing.partial =
    { $shown_quantity ->
        [one] mostrando { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
        [many] mostrando { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
       *[other] mostrando { $shown } de { $total_quantity ->
            [one] { $total }
            [many] { $total }
           *[other] { $total }
        }
    }

journal.window.facets.curation.evidence.total.pieces = { $quantity ->
        [one] 1 momento
        [many] { $count } de momentos
       *[other] { $count } momentos
    }

journal.window.facets.curation.facet.additional.names = también aparece como { $alias_list }.

journal.window.facets.curation.facet.create.question = ¿crear la faceta "{ $facet_name }"?

journal.window.facets.curation.facet.create.scope = parte de tu diario no encaja bien en tus facetas. una faceta nueva empieza vacía y se llena con los días futuros. las actividades pasadas se quedan donde están, y todavía puedes crear una faceta más adelante en configuración.

journal.window.facets.curation.facet.dismissed.receipt = se descartó "{ $facet_name }". no se volverá a sugerir.

journal.window.facets.curation.list.items = { $preceding_items } y { $last_item }

journal.window.facets.curation.pair.combined.receipt = se combinaron en una sola voz.

journal.window.facets.curation.pair.confirm.action = combinar voces

journal.window.facets.curation.pair.confirm.body = esto combina las muestras de voz en una sola voz de forma definitiva. por ahora nada cambia en tus transcripciones ni en tus personas.

journal.window.facets.curation.pair.confirm.cancel = dejar por separado

journal.window.facets.curation.pair.confirm.title = ¿combinar estas dos voces?

journal.window.facets.curation.pair.listen = escuchar

journal.window.facets.curation.preview.activities.count =
    { $quantity ->
        [one] registros de actividad modificados: { $count }
        [many] registros de actividad modificados: { $count }
       *[other] registros de actividad modificados: { $count }
    }

journal.window.facets.curation.preview.aliases = alias agregados: { $aliases }

journal.window.facets.curation.preview.emails.count =
    { $quantity ->
        [one] direcciones de correo electrónico agregadas: { $count }
        [many] direcciones de correo electrónico agregadas: { $count }
       *[other] direcciones de correo electrónico agregadas: { $count }
    }

journal.window.facets.curation.preview.facet.links =
    { $moved_quantity ->
        [one] enlaces de faceta: { $moved } movido, { $merged_quantity ->
            [one] { $merged } fusionado
            [many] { $merged } fusionados
           *[other] { $merged } fusionados
        }
        [many] enlaces de faceta: { $moved } movidos, { $merged_quantity ->
            [one] { $merged } fusionado
            [many] { $merged } fusionados
           *[other] { $merged } fusionados
        }
       *[other] enlaces de faceta: { $moved } movidos, { $merged_quantity ->
            [one] { $merged } fusionado
            [many] { $merged } fusionados
           *[other] { $merged } fusionados
        }
    }

journal.window.facets.curation.preview.notes.count =
    { $quantity ->
        [one] notas del nombre que se incorpora: { $count }
        [many] notas del nombre que se incorpora: { $count }
       *[other] notas del nombre que se incorpora: { $count }
    }

journal.window.facets.curation.preview.observations.count =
    { $quantity ->
        [one] notas movidas: { $count }
        [many] notas movidas: { $count }
       *[other] notas movidas: { $count }
    }

journal.window.facets.curation.preview.speaker.labels.count =
    { $quantity ->
        [one] etiquetas de hablante modificadas: { $count }
        [many] etiquetas de hablante modificadas: { $count }
       *[other] etiquetas de hablante modificadas: { $count }
    }

journal.window.facets.curation.preview.speaker.segments =
    { $labels_quantity ->
        [one] etiquetas de hablante actualizadas: { $labels } etiqueta, { $corrections_quantity ->
            [one] { $corrections } corrección
            [many] { $corrections } correcciones
           *[other] { $corrections } correcciones
        }
        [many] etiquetas de hablante actualizadas: { $labels } etiquetas, { $corrections_quantity ->
            [one] { $corrections } corrección
            [many] { $corrections } correcciones
           *[other] { $corrections } correcciones
        }
       *[other] etiquetas de hablante actualizadas: { $labels } etiquetas, { $corrections_quantity ->
            [one] { $corrections } corrección
            [many] { $corrections } correcciones
           *[other] { $corrections } correcciones
        }
    }

journal.window.facets.curation.preview.voice.samples =
    { $added_quantity ->
        [one] muestras de voz movidas: { $added } agregada, { $total_quantity ->
            [one] { $total } en total
            [many] { $total } en total
           *[other] { $total } en total
        }
        [many] muestras de voz movidas: { $added } agregadas, { $total_quantity ->
            [one] { $total } en total
            [many] { $total } en total
           *[other] { $total } en total
        }
       *[other] muestras de voz movidas: { $added } agregadas, { $total_quantity ->
            [one] { $total } en total
            [many] { $total } en total
           *[other] { $total } en total
        }
    }

journal.window.facets.curation.response.detail.missing.field = Falta { $field_name }

journal.window.facets.curation.response.detail.unknown.group = grupo de curation desconocido: { $group }

journal.window.facets.curation.response.detail.unreadable.settings = no se pudo leer tu archivo de configuración en { $settings_path }. no se cambió tu configuración. repara el archivo o restaura { $slot3 } desde una copia de seguridad y luego vuelve a intentarlo.

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" y "{ $target_name }" podrían ser el mismo hablante. ¿fusionarlos?

journal.window.facets.curation.suggestions.account.attributed.agent = tu relato, como lo escribió { $agent_name }

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } dice que notó esto en tu diario

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } dice que lo sabe de primera mano

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } dice que encontró esto fuera de tu diario

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } dice que se lo dijiste

journal.window.facets.curation.suggestions.filter.empty.agent = no hay nada de { $agent_name } en espera.

journal.window.facets.curation.suggestions.filter.only.agent = solo de { $agent_name }.

journal.window.facets.curation.suggestions.lines.assigned.named =
    { $quantity ->
    [one] { $speaker } dijo esta línea
    [many] { $speaker } dijo estas { $count } líneas
   *[other] { $speaker } dijo estas { $count } líneas
}

journal.window.facets.curation.suggestions.lines.assigned.owner =
    { $quantity ->
    [one] { $speaker_start }tú{ $speaker_end } dijiste esta línea
    [many] { $speaker_start }tú{ $speaker_end } dijiste estas { $count } líneas
   *[other] { $speaker_start }tú{ $speaker_end } dijiste estas { $count } líneas
}

journal.window.facets.curation.suggestions.lines.assigned.unknown =
    { $quantity ->
    [one] { $speaker_start }alguien que no conoces{ $speaker_end } dijo esta línea
    [many] { $speaker_start }alguien que no conoces{ $speaker_end } dijo estas { $count } líneas
   *[other] { $speaker_start }alguien que no conoces{ $speaker_end } dijo estas { $count } líneas
}

journal.window.facets.curation.suggestions.name.alias = a { $former_name } también se le conoce como { $new_name }

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.open.person.name = abrir { $person_name }

journal.window.facets.curation.suggestions.person.facet.membership = en { $facet_list }

journal.window.facets.curation.suggestions.person.notes.count =
    { $quantity ->
        [one] 1 nota
        [many] { $count } notas
       *[other] { $count } notas
    }

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
    [one] { $count } muestra de voz
    [many] { $count } muestras de voz
   *[other] { $count } muestras de voz
}

journal.window.facets.curation.suggestions.receipt.accepted.alias = se aceptó la sugerencia de { $agent_name }. { $former_name } ahora también se llama { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.ask = se aceptó la sugerencia de { $agent_name }. tu diario va a volver a pensar en esto.

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = se aceptó la sugerencia de { $agent_name } y se guardó, pero tu diario no pudo confirmar que va a volver a pensar en esto.

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = se aceptó la sugerencia de { $agent_name }. { $merged_name } y { $kept_name } ahora son una sola persona, llamada { $kept_name }.

journal.window.facets.curation.suggestions.receipt.accepted.partial = se aceptó la sugerencia de { $agent_name } para esta actividad. no se pudieron actualizar algunas otras actividades.

journal.window.facets.curation.suggestions.receipt.accepted.rename = se aceptó la sugerencia de { $agent_name }. { $former_name } ahora es { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.simple = se aceptó la sugerencia de { $agent_name }.

journal.window.facets.curation.suggestions.receipt.dismissed.agent = se descartó. si { $agent_name } vuelve a sugerir esto, a { $agent_name } se le dice que ya dijiste que no.

journal.window.facets.curation.suggestions.receipt.undone.alias = deshecho. { $new_name } ya no es otro nombre de { $former_name }.

journal.window.facets.curation.suggestions.receipt.undone.rename = deshecho. { $new_name } es { $former_name } otra vez.

journal.window.facets.curation.suggestions.same.person.merge.action = fusionar en "{ $kept_name }"

journal.window.facets.curation.suggestions.stale.changed.after.agent = esto cambió después de que { $agent_name } lo sugirió, así que no hay nada que aceptar. así está ahora:

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $first_name } o { $second_name } cambió después de que { $agent_name } sugirió esto, así que no hay nada que aceptar.

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = tu diario ya pregunta si { $first_name } y { $second_name } son la misma persona. puedes responder en posibles duplicados.

journal.window.facets.curation.suggestions.stale.pair.journal.question = tu diario tiene su propia pregunta sobre { $first_name } y { $second_name }, así que aquí no hay nada que aceptar.

journal.window.facets.curation.suggestions.stale.pair.owner.answered = ya dejaste a { $first_name } y a { $second_name } por separado, así que no hay nada que aceptar.

journal.window.facets.curation.suggestions.then.account.days = tu diario vuelve a pensar en esta actividad con tu relato y también en { $affected_days }.

journal.window.facets.curation.suggestions.then.activities.days =
    { $quantity ->
        [one] tu diario vuelve a pensar en esta actividad, y en { $affected_days }.
        [many] tu diario vuelve a pensar en estas { $count } actividades, y en { $affected_days }.
       *[other] tu diario vuelve a pensar en estas { $count } actividades, y en { $affected_days }.
    }

journal.window.facets.curation.suggestions.then.alias.name = tu diario también llama a esta persona { $new_name }. la versión anterior se queda en el historial de versiones, donde puedes restaurarla.

journal.window.facets.curation.suggestions.then.merge.people = tu diario guarda una sola persona llamada { $kept_name }, también llamada { $merged_name }, y mueve todo lo asociado a { $merged_name } a esa persona. una fusión no se puede deshacer.

journal.window.facets.curation.suggestions.then.retain.previous.name = tu diario llama a esta persona { $new_name } de ahora en adelante. { $former_name } se queda en el historial de versiones, donde puedes restaurarlo.

journal.window.facets.experiences.hold.release.confirm.action.moment = reescribir momento guardado

journal.window.facets.experiences.hold.release.confirm.action.summary = reescribir resumen guardado

journal.window.facets.experiences.hold.release.confirm.action.title = reescribir título guardado

journal.window.facets.experiences.hold.release.confirm.body.moment = esto reemplaza el texto que guardaste para el momento por una versión nueva de tu diario. no puedes deshacer la reescritura.

journal.window.facets.experiences.hold.release.confirm.body.summary = esto reemplaza el texto que guardaste para el resumen por un resumen nuevo de tu diario. no puedes deshacer la reescritura.

journal.window.facets.experiences.hold.release.confirm.body.title = esto reemplaza el título que guardaste por un título nuevo de tu diario. no puedes deshacer la reescritura.

journal.window.facets.experiences.hold.release.confirm.cancel = conservar mi texto

journal.window.facets.experiences.hold.release.confirm.title.moment = ¿dejar que tu diario reescriba este momento?

journal.window.facets.experiences.hold.release.confirm.title.summary = ¿dejar que tu diario reescriba este resumen?

journal.window.facets.experiences.hold.release.confirm.title.title = ¿dejar que tu diario reescriba este título?

journal.window.facets.experiences.hold.release.receipt.moment = la reescritura del momento está en cola. se actualiza en segundo plano.

journal.window.facets.experiences.hold.release.receipt.summary = la reescritura del resumen está en cola. se actualiza en segundo plano.

journal.window.facets.experiences.hold.release.receipt.title = la reescritura del título está en cola. se actualiza en segundo plano.

journal.window.facets.experiences.people.empty.detail = una vez que te vincules con alguien o inicies un grupo, lo que compartas con esa persona o ese grupo aparecerá aquí.

journal.window.location.day.checkin = un check-in { $location }, publicado: { $time }.

journal.window.map.accuracy.download.button = descargar { $size }

journal.window.map.accuracy.offered.names = con precisión de ubicación, los nombres de una visita reportada por tu teléfono se basan en los lugares dentro del margen de error de tu teléfono: "cerca de { $slot1 }".

journal.window.map.accuracy.offered.outlines = con precisión de ubicación, los nombres de una visita reportada por tu teléfono se basan en el edificio, parque o campus donde ocurrió, y en los lugares dentro del margen de error de tu teléfono: "en { $slot1 }", "cerca de { $slot2 }".

journal.window.map.accuracy.remove.effect = libera { $storage }. se vuelve a usar el nombre de la localidad cercana.

journal.window.map.accuracy.storage.insufficient = no hay suficiente espacio: para la precisión de ubicación se necesitan { $required_storage } disponibles y un poco más.

journal.window.map.accuracy.update.available = la precisión de ubicación está activada. hay una descarga más reciente en updates.solstone.app: { $size }.

journal.window.map.attribution.base = localidades de { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · fronteras de Natural Earth

journal.window.map.attribution.outlines = localidades de { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · fronteras de Natural Earth · lugares y contornos de { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = localidades de { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · fronteras de Natural Earth · lugares de { $overture_start }Overture Maps{ $overture_end }

journal.window.map.calendar.day.name =
    { $state ->
        [stops] { $date }, paradas
        [elsewhere] { $date }, paradas en otra parte: { $places }
        [no-stops] { $date }, sin paradas
        [no-location] { $date }, sin ubicación guardada
        [unreadable] { $date }, no se pudo leer la ubicación
        [kept] { $date }, ubicación guardada
       *[unknown] { $date }, { $state_label }
    }

journal.window.map.calendar.day.name.selected =
    { $state ->
        [stops] { $date }, paradas, tiene una parada en el área elegida
        [elsewhere] { $date }, paradas en otra parte: { $places }, tiene una parada en el área elegida
        [no-stops] { $date }, sin paradas, tiene una parada en el área elegida
        [no-location] { $date }, sin ubicación guardada, tiene una parada en el área elegida
        [unreadable] { $date }, no se pudo leer la ubicación, tiene una parada en el área elegida
        [kept] { $date }, ubicación guardada, tiene una parada en el área elegida
       *[unknown] { $date }, { $state_label }, tiene una parada en el área elegida
    }

journal.window.map.count.area =
    { $quantity ->
        [one] { $count } área
        [many] { $count } áreas
       *[other] { $count } áreas
    }

journal.window.map.count.day =
    { $quantity ->
        [one] { $count } día
        [many] { $count } días
       *[other] { $count } días
    }

journal.window.map.count.night =
    { $quantity ->
        [one] { $count } noche
        [many] { $count } noches
       *[other] { $count } noches
    }

journal.window.map.count.reading =
    { $quantity ->
        [one] { $count } lectura
        [many] { $count } lecturas
       *[other] { $count } lecturas
    }

journal.window.map.count.spot = { $quantity ->
    [one] { $count } punto
    [many] { $count } de puntos
   *[other] { $count } puntos
}

journal.window.map.count.visit =
    { $quantity ->
        [one] { $count } visita
        [many] { $count } visitas
       *[other] { $count } visitas
    }

journal.window.map.date.short.year = { $day } de{ $slot1 }{ $month } de{ $slot2 }{ $year }
journal.window.map.day.location.none = tu diario no tiene datos de ubicación del { $date }. la ubicación pudo estar en pausa o desactivada, o puede que el teléfono no se haya conectado con tu diario. tu diario no sabe cuál fue la causa.

journal.window.map.device.detail.tier.balanced = nivel de detalle en la app de solstone: { $level_start }lugares + idas y venidas{ $level_end }.

journal.window.map.device.detail.tier.full = nivel de detalle en la app de solstone: { $level_start }la imagen completa{ $level_end }.

journal.window.map.device.detail.tier.light = nivel de detalle en la app de solstone: { $level_start }solo lugares{ $level_end }.

journal.window.map.device.from.android.phone = de tu teléfono android

journal.window.map.device.from.android.phone.named = de tu teléfono android ({ $device_name })

journal.window.map.device.from.android.tablet = de tu tableta android

journal.window.map.device.from.android.tablet.named = de tu tableta android ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
        [one] de tu check-in
        [many] de tus check-ins
       *[other] de tus check-ins
    }

journal.window.map.device.from.ipad = de tu ipad

journal.window.map.device.from.ipad.named = de tu ipad ({ $device_name })

journal.window.map.device.from.iphone = de tu iphone

journal.window.map.device.from.iphone.named = de tu iphone ({ $device_name })

journal.window.map.device.from.phone = de tu teléfono

journal.window.map.device.from.phone.named = de tu teléfono ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
        [one] de tu foto
        [many] de tus fotos
       *[other] de tus fotos
    }

journal.window.map.device.from.tablet = de tu tableta

journal.window.map.device.from.tablet.named = de tu tableta ({ $device_name })

journal.window.map.device.from.watch = de tu reloj

journal.window.map.device.from.watch.named = de tu reloj ({ $device_name })

journal.window.map.device.interrupted.android.phone =
    { $quantity ->
        [one] tu teléfono android reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu teléfono android reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu teléfono android reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.android.phone.twice = tu teléfono android reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.android.tablet =
    { $quantity ->
        [one] tu tableta android reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu tableta android reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu tableta android reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.android.tablet.twice = tu tableta android reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.ipad =
    { $quantity ->
        [one] tu ipad reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu ipad reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu ipad reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.ipad.twice = tu ipad reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.iphone =
    { $quantity ->
        [one] tu iphone reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu iphone reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu iphone reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.iphone.twice = tu iphone reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.phone =
    { $quantity ->
        [one] tu teléfono reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu teléfono reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu teléfono reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.phone.twice = tu teléfono reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.tablet =
    { $quantity ->
        [one] tu tableta reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu tableta reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu tableta reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.tablet.twice = tu tableta reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.unknown =
    { $quantity ->
        [one] tu { $device } reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu { $device } reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu { $device } reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.unknown.twice = tu { $device } reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.interrupted.watch =
    { $quantity ->
        [one] tu reloj reportó que se interrumpió el registro de ubicación una vez ese día.
        [many] tu reloj reportó que se interrumpió el registro de ubicación { $count } veces ese día.
       *[other] tu reloj reportó que se interrumpió el registro de ubicación { $count } veces ese día.
    }

journal.window.map.device.interrupted.watch.twice = tu reloj reportó que se interrumpió el registro de ubicación dos veces ese día.

journal.window.map.device.precision.off = la ubicación precisa está desactivada para solstone en tu { $device }, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.android.phone = la ubicación precisa está desactivada para solstone en tu teléfono android, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.android.tablet = la ubicación precisa está desactivada para solstone en tu tableta android, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.ipad = la ubicación precisa está desactivada para solstone en tu ipad, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.iphone = la ubicación precisa está desactivada para solstone en tu iphone, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.phone = la ubicación precisa está desactivada para solstone en tu teléfono, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.tablet = la ubicación precisa está desactivada para solstone en tu tableta, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.precision.off.watch = la ubicación precisa está desactivada para solstone en tu reloj, así que sus lecturas nombran la localidad, no el edificio.

journal.window.map.device.stay.android.phone = una estancia que tu diario calculó a partir de lecturas de tu teléfono android

journal.window.map.device.stay.android.phone.named = una estancia que tu diario calculó a partir de lecturas de tu teléfono android ({ $device_name })

journal.window.map.device.stay.android.tablet = una estancia que tu diario calculó a partir de lecturas de tu tableta android

journal.window.map.device.stay.android.tablet.named = una estancia que tu diario calculó a partir de lecturas de tu tableta android ({ $device_name })

journal.window.map.device.stay.ipad = una estancia que tu diario calculó a partir de lecturas de tu ipad

journal.window.map.device.stay.ipad.named = una estancia que tu diario calculó a partir de lecturas de tu ipad ({ $device_name })

journal.window.map.device.stay.iphone = una estancia que tu diario calculó a partir de lecturas de tu iphone

journal.window.map.device.stay.iphone.named = una estancia que tu diario calculó a partir de lecturas de tu iphone ({ $device_name })

journal.window.map.device.stay.phone = una estancia que tu diario calculó a partir de lecturas de tu teléfono

journal.window.map.device.stay.phone.named = una estancia que tu diario calculó a partir de lecturas de tu teléfono ({ $device_name })

journal.window.map.device.stay.tablet = una estancia que tu diario calculó a partir de lecturas de tu tableta

journal.window.map.device.stay.tablet.named = una estancia que tu diario calculó a partir de lecturas de tu tableta ({ $device_name })

journal.window.map.device.stay.watch = una estancia que tu diario calculó a partir de lecturas de tu reloj

journal.window.map.device.stay.watch.named = una estancia que tu diario calculó a partir de lecturas de tu reloj ({ $device_name })

journal.window.map.device.visit.android.phone = una visita que reportó tu teléfono android

journal.window.map.device.visit.android.phone.named = una visita que reportó tu teléfono android ({ $device_name })

journal.window.map.device.visit.android.tablet = una visita que reportó tu tableta android

journal.window.map.device.visit.android.tablet.named = una visita que reportó tu tableta android ({ $device_name })

journal.window.map.device.visit.ipad = una visita que reportó tu ipad

journal.window.map.device.visit.ipad.named = una visita que reportó tu ipad ({ $device_name })

journal.window.map.device.visit.iphone = una visita que reportó tu iphone

journal.window.map.device.visit.iphone.named = una visita que reportó tu iphone ({ $device_name })

journal.window.map.device.visit.phone = una visita que reportó tu teléfono

journal.window.map.device.visit.phone.named = una visita que reportó tu teléfono ({ $device_name })

journal.window.map.device.visit.tablet = una visita que reportó tu tableta

journal.window.map.device.visit.tablet.named = una visita que reportó tu tableta ({ $device_name })

journal.window.map.device.visit.watch = una visita que reportó tu reloj

journal.window.map.device.visit.watch.named = una visita que reportó tu reloj ({ $device_name })

journal.window.map.entry.area.town.away.reason = { $town } es la localidad que mejor representa esta área, a { $distance } de distancia.

journal.window.map.entry.checkin.within.inside.place = la ubicación del check-in tiene un margen de { $margin }, y todo ese margen está dentro de { $place }.

journal.window.map.entry.checkin.within.near.place = { $place } está a { $distance } de distancia; la ubicación del check-in tiene un margen de { $margin }.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) está a { $distance } de distancia; la ubicación del check-in tiene un margen de { $margin }.

journal.window.map.entry.checkin.margin.too.wide = el lugar de este check-in puede ser toda una ciudad o zona, demasiado amplio para nombrar un edificio o los lugares cercanos.

journal.window.map.entry.checkin.within = la ubicación del check-in, con su margen de error, está dentro de { $area }.

journal.window.map.entry.lines.unreadable =
    { $quantity ->
        [one] { $count } línea que tu diario no pudo leer
        [many] { $count } líneas que tu diario no pudo leer
       *[other] { $count } líneas que tu diario no pudo leer
    }

journal.window.map.entry.margin.within = toda esa área está dentro de { $area }.

journal.window.map.entry.open.arrival = hasta { $departure }, no se conoce la llegada

journal.window.map.entry.open.departure = desde { $arrival }, sin salida reportada

journal.window.map.entry.photo.within.inside.place = la ubicación de la foto tiene un margen de { $margin }, y todo ese margen está dentro de { $place }.

journal.window.map.entry.photo.within.near.place = { $place } está a { $distance } de distancia; la ubicación de la foto tiene un margen de { $margin }.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) está a { $distance } de distancia; la ubicación de la foto tiene un margen de { $margin }.

journal.window.map.entry.photo.within.too.wide = la ubicación de la foto tiene un margen de { $margin }, demasiado amplio para nombrar un edificio o los lugares cercanos.

journal.window.map.entry.photo.within = la ubicación de la foto, con su margen de error, está dentro de { $area }.

journal.window.map.entry.readings.rough = { $quantity ->
    [one] { $count } es imprecisa, con un margen de error de { $distance } o más
    [many] { $count } son imprecisas, cada una con un margen de error de { $distance } o más
   *[other] { $count } son imprecisas, cada una con un margen de error de { $distance } o más
}

journal.window.map.entry.readings.within = cada lectura aquí, con su margen de error, está dentro de { $area }.

journal.window.map.entry.stay.within.inside.place = estas lecturas, con sus márgenes de error, quedan todas dentro de { $margin } de su centro, y todo eso está dentro de { $place }.

journal.window.map.entry.stay.within.near.place = { $place } está a { $distance }; estas lecturas, con sus márgenes de error, quedan todas dentro de { $margin } de su centro.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) está a { $distance }; estas lecturas, con sus márgenes de error, quedan todas dentro de { $margin } de su centro.

journal.window.map.entry.stay.precise.within.reason =
    { $quantity ->
        [one] { $count } lectura precisa está listada para esta estancia.
        [many] tu diario calculó esta estancia a partir de { $count } lecturas precisas que se mantuvieron a no más de { $distance } de la primera durante al menos cinco minutos. las horas de inicio y fin son las de la primera y la última lectura.
       *[other] tu diario calculó esta estancia a partir de { $count } lecturas precisas que se mantuvieron a no más de { $distance } de la primera durante al menos cinco minutos. las horas de inicio y fin son las de la primera y la última lectura.
    }

journal.window.map.entry.stay.recorded.device = una estancia que tu diario calculó a partir de lecturas de { $device }

journal.window.map.entry.stay.within = estas lecturas, con sus márgenes de error, quedan todas dentro de { $area }.

journal.window.map.entry.transcripts.segments = { $quantity ->
    [one] abrir en recuerdos: { $count } segmento
    [many] abrir en recuerdos: { $count } de segmentos
   *[other] abrir en recuerdos: { $count } segmentos
}

journal.window.map.entry.visit.within.inside.place = tu dispositivo estimó tu ubicación con un margen de { $margin }, y todo eso está dentro de { $place }.

journal.window.map.entry.visit.within.near.place = { $place } está a { $distance }; tu dispositivo estimó tu ubicación con un margen de { $margin }.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) está a { $distance }; tu dispositivo estimó tu ubicación con un margen de { $margin }.

journal.window.map.entry.visit.within.too.wide = tu dispositivo estimó tu ubicación con un margen de { $margin }. el margen es demasiado amplio para identificar un edificio o los lugares cercanos.

journal.window.map.entry.visit.within = la posición de tu dispositivo, con su margen de error, está dentro de { $area }.

journal.window.map.month.area.clipped = solo la parte dentro de { $month } cuenta.

journal.window.map.month.area.days.in.month =
    { $quantity ->
        [one] { $count } día este mes
        [many] { $count } días este mes
       *[other] { $count } días este mes
    }

journal.window.map.month.area.days.ratio = { $days_with_stops } de { $days_in_month }

journal.window.map.month.area.days.show.all =
    { $quantity ->
        [one] mostrar { $count } día
        [many] mostrar todos los { $count } días
       *[other] mostrar todos los { $count } días
    }

journal.window.map.month.area.distance.first =
    { $direction ->
       *[east] { $distance } al este de la primera área de la lista
        [north-east] { $distance } al noreste de la primera área de la lista
        [north] { $distance } al norte de la primera área de la lista
        [north-west] { $distance } al noroeste de la primera área de la lista
        [west] { $distance } al oeste de la primera área de la lista
        [south-west] { $distance } al suroeste de la primera área de la lista
        [south] { $distance } al sur de la primera área de la lista
        [south-east] { $distance } al sureste de la primera área de la lista
    }

journal.window.map.month.area.distance.month =
    { $direction ->
       *[east] { $distance } al este del área con más días
        [north-east] { $distance } al noreste del área con más días
        [north] { $distance } al norte del área con más días
        [north-west] { $distance } al noroeste del área con más días
        [west] { $distance } al oeste del área con más días
        [south-west] { $distance } al suroeste del área con más días
        [south] { $distance } al sur del área con más días
        [south-east] { $distance } al sureste del área con más días
    }

journal.window.map.month.area.distance.trip =
    { $direction ->
       *[east] { $distance } al este del área con más días de este viaje
        [north-east] { $distance } al noreste del área con más días de este viaje
        [north] { $distance } al norte del área con más días de este viaje
        [north-west] { $distance } al noroeste del área con más días de este viaje
        [west] { $distance } al oeste del área con más días de este viaje
        [south-west] { $distance } al suroeste del área con más días de este viaje
        [south] { $distance } al sur del área con más días de este viaje
        [south-east] { $distance } al sureste del área con más días de este viaje
    }

journal.window.map.month.area.live.days =
    { $quantity ->
        [one] { $name }, { $count } día este mes
        [many] { $name }, { $count } días este mes
       *[other] { $name }, { $count } días este mes
    }

journal.window.map.month.area.open.stops =
    { $quantity ->
    [one] falta la hora de llegada o de salida de 1 visita. su duración no suma horas ni noches, pero el día sí cuenta.
    [many] falta la hora de llegada o de salida de { $count } visitas. su duración no suma horas ni noches, pero sus días sí cuentan.
   *[other] falta la hora de llegada o de salida de { $count } visitas. su duración no suma horas ni noches, pero sus días sí cuentan.
}

journal.window.map.month.area.size = un área de { $size } de ancho

journal.window.map.month.areas.list.region =
    { $quantity ->
        [one] { $count } área { $area }, primero las de más días.
        [many] { $count } áreas { $area }, primero las de más días.
       *[other] { $count } áreas { $area }, primero las de más días.
    }

journal.window.map.month.areas.list.region.home =
    { $quantity ->
        [one] { $count } área alrededor de { $area }, primero las de más días.
        [many] { $count } áreas alrededor de { $area }, primero las de más días.
       *[other] { $count } áreas alrededor de { $area }, primero las de más días.
    }

journal.window.map.month.areas.list.region.shared =
    { $quantity ->
        [one] { $count } área { $area }, toda en { $region }, primero las de más días.
        [many] { $count } áreas { $area }, todas en { $region }, primero las de más días.
       *[other] { $count } áreas { $area }, todas en { $region }, primero las de más días.
    }

journal.window.map.month.areas.list.region.shared.home =
    { $quantity ->
        [one] { $count } área alrededor de { $area }, toda en { $region }, primero las de más días.
        [many] { $count } áreas alrededor de { $area }, todas en { $region }, primero las de más días.
       *[other] { $count } áreas alrededor de { $area }, todas en { $region }, primero las de más días.
    }

journal.window.map.month.areas.list.trip =
    { $quantity ->
        [one] { $count } área en el viaje del { $date }, primero las de más días.
        [many] { $count } áreas en el viaje del { $date }, primero las de más días.
       *[other] { $count } áreas en el viaje del { $date }, primero las de más días.
    }

journal.window.map.month.areas.list.trip.shared =
    { $quantity ->
        [one] { $count } área en el viaje del { $date }, toda en { $region }, primero las de más días.
        [many] { $count } áreas en el viaje del { $date }, todas en { $region }, primero las de más días.
       *[other] { $count } áreas en el viaje del { $date }, todas en { $region }, primero las de más días.
    }

journal.window.map.month.areas.live.zoom =
    { $quantity ->
        [one] con más zoom en { $count } área
        [many] con más zoom en { $count } áreas
       *[other] con más zoom en { $count } áreas
    }

journal.window.map.month.areas.outlined =
    { $quantity ->
        [one] { $count } área con contorno
        [many] { $count } áreas con contorno
       *[other] { $count } áreas con contorno
    }

journal.window.map.month.areas.outside.show.all =
    { $quantity ->
        [one] { $count } área fuera del mapa · mostrar todo
        [many] { $count } áreas fuera del mapa · mostrar todo
       *[other] { $count } áreas fuera del mapa · mostrar todo
    }

journal.window.map.month.areas.show.all =
    { $quantity ->
        [one] mostrar { $count } área
        [many] mostrar todas las { $count } áreas
       *[other] mostrar todas las { $count } áreas
    }

journal.window.map.month.day.stay.readings =
    { $quantity ->
        [one] { $count } lectura de tu teléfono está listada para esta estancia
        [many] una estancia que tu diario calculó a partir de { $count } de las lecturas de tu teléfono
       *[other] una estancia que tu diario calculó a partir de { $count } de las lecturas de tu teléfono
    }

journal.window.map.month.live.showing.home = mostrando alrededor de { $area }

journal.window.map.month.location.gaps =
    { $quantity ->
        [one] no se guardó la ubicación en { $count } día.
        [many] no se guardó la ubicación en { $count } días.
       *[other] no se guardó la ubicación en { $count } días.
    }

journal.window.map.month.map.area.summary =
    { $shaded_quantity ->
        [one] mapa de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho. la misma área está listada en áreas de este mes.
        [many] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho. las mismas áreas están listadas en áreas de este mes.
       *[other] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho. las mismas áreas están listadas en áreas de este mes.
    }

journal.window.map.month.map.area.summary.home =
    { $shaded_quantity ->
        [one] mapa del área alrededor de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho. la misma área está listada en áreas de este mes.
        [many] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho. las mismas áreas están listadas en áreas de este mes.
       *[other] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho. las mismas áreas están listadas en áreas de este mes.
    }

journal.window.map.month.map.group.summary =
    { $shaded_quantity ->
        [one] { $area_quantity ->
        [one] mapa de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho, que contiene { $areas } área listada en áreas de este mes.
        [many] mapa de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho, que contiene las { $areas } áreas listadas en áreas de este mes.
       *[other] mapa de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho, que contiene las { $areas } áreas listadas en áreas de este mes.
    }
        [many] { $area_quantity ->
        [one] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen { $areas } área listada en áreas de este mes.
        [many] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
       *[other] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
    }
       *[other] { $area_quantity ->
        [one] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen { $areas } área listada en áreas de este mes.
        [many] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
       *[other] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
    }
    }

journal.window.map.month.map.group.summary.home =
    { $shaded_quantity ->
        [one] { $area_quantity ->
        [one] mapa del área alrededor de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho, que contiene { $areas } área listada en áreas de este mes.
        [many] mapa del área alrededor de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho, que contiene las { $areas } áreas listadas en áreas de este mes.
       *[other] mapa del área alrededor de { $area }: { $shaded_areas } área sombreada, de { $size } de ancho, que contiene las { $areas } áreas listadas en áreas de este mes.
    }
        [many] { $area_quantity ->
        [one] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen { $areas } área listada en áreas de este mes.
        [many] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
       *[other] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
    }
       *[other] { $area_quantity ->
        [one] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen { $areas } área listada en áreas de este mes.
        [many] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
       *[other] mapa del área alrededor de { $area }: { $shaded_areas } áreas sombreadas, cada una de { $size } de ancho, que contienen las { $areas } áreas listadas en áreas de este mes.
    }
    }

journal.window.map.month.readings.undrawn =
    { $quantity ->
        [one] sin dibujar: { $count } lectura.
        [many] sin dibujar: { $count } lecturas.
       *[other] sin dibujar: { $count } lecturas.
    }

journal.window.map.month.stops.calendar =
    { $stops_quantity ->
        [one] { $days_with_stops } de { $days_in_month } días tiene paradas
        [many] { $days_with_stops } de { $days_in_month } días tienen paradas
       *[other] { $days_with_stops } de { $days_in_month } días tienen paradas
    }

journal.window.map.month.stops.glance =
    { $stops_quantity ->
        [one] { $days_with_stops } de { $days_in_month } días tiene paradas.
        [many] { $days_with_stops } de { $days_in_month } días tienen paradas.
       *[other] { $days_with_stops } de { $days_in_month } días tienen paradas.
    }

journal.window.map.month.stops.glance.home.days =
    { $stops_quantity ->
        [one] { $days_with_stops } de { $days_in_month } días tiene paradas: { $home_days } alrededor de { $home_area }.
        [many] { $days_with_stops } de { $days_in_month } días tienen paradas: { $home_days } alrededor de { $home_area }.
       *[other] { $days_with_stops } de { $days_in_month } días tienen paradas: { $home_days } alrededor de { $home_area }.
    }

journal.window.map.month.stops.glance.trips.far.days =
    { $trip_quantity ->
        [one] { $days_with_stops } de { $days_in_month } días { $stops_quantity ->
            [one] tiene
            [many] tienen
           *[other] tienen
        } paradas: { $home_days } alrededor de { $home_area }, y { $trips } viaje a más de { $distance }.
        [many] { $days_with_stops } de { $days_in_month } días { $stops_quantity ->
            [one] tiene
            [many] tienen
           *[other] tienen
        } paradas: { $home_days } alrededor de { $home_area }, y { $trips } viajes a más de { $distance }.
       *[other] { $days_with_stops } de { $days_in_month } días { $stops_quantity ->
            [one] tiene
            [many] tienen
           *[other] tienen
        } paradas: { $home_days } alrededor de { $home_area }, y { $trips } viajes a más de { $distance }.
    }

journal.window.map.month.stops.undrawn.hidden =
    { $quantity ->
        [one] un lugar que ocultaste
        [many] { $count } lugares que ocultaste
       *[other] { $count } lugares que ocultaste
    }

journal.window.map.month.stops.undrawn.over.margin =
    { $quantity ->
        [one] { $count } parada con un margen de error de más de { $margin } o sin reportar
        [many] { $count } paradas con un margen de error de más de { $margin } o sin reportar
       *[other] { $count } paradas con un margen de error de más de { $margin } o sin reportar
    }

journal.window.map.month.strip.faded.bar = a una barra que se desvanece le falta la llegada o la salida.

journal.window.map.month.zoom.notice = con más zoom.

journal.window.map.navigation.go.day = ir al { $date }

journal.window.map.navigation.go.month = ir a { $month } de { $year }

journal.window.map.place.stays.show.more = mostrar más ({ $remaining } más)

journal.window.map.place.visibility.hidden = · oculto

journal.window.map.time.since = desde { $start }

journal.window.map.time.until = hasta { $end }

journal.window.map.week.readings.without.stops =
    { $quantity ->
        [one] { $count } lectura, sin visitas ni estancias
        [many] { $count } lecturas, sin visitas ni estancias
       *[other] { $count } lecturas, sin visitas ni estancias
    }

journal.window.entities.accessible.label.dismiss = descartar

journal.window.entities.accessible.name.close = cerrar

journal.window.entities.accessible.name.entity.folders = carpetas de entidades

journal.window.entities.accessible.name.search.detected.entities = buscar entidades detectadas

journal.window.entities.accessible.name.search.entities = buscar entidades

journal.window.entities.accessible.name.search.entity.cards = buscar tarjetas de entidades

journal.window.entities.accessible.name.sort.entities = ordenar entidades

journal.window.entities.button.detail.reattach = volver a agregar

journal.window.entities.button.label.attach.to.facet = asociar a la faceta

journal.window.entities.button.label.cancel = cancelar

journal.window.entities.button.label.detach = dejar fuera

journal.window.entities.button.label.hide = ocultar

journal.window.entities.button.label.next = siguiente

journal.window.entities.button.label.previous = anterior

journal.window.entities.button.label.save.changes = guardar cambios

journal.window.entities.column.heading.description = descripción

journal.window.entities.column.heading.name = nombre

journal.window.entities.copy.cards.empty = todavía no hay entidades en esta faceta. marca abajo con una estrella lo que quieras conservar o agrega una.

journal.window.entities.copy.conn.ambiguous = esto puede coincidir con más de una entidad.

journal.window.entities.copy.conn.calendar.only = solo calendario

journal.window.entities.copy.conn.empty = todavía no hay conexiones registradas. se muestran cuando esta entidad aparece junto a alguien o algo más.

journal.window.entities.copy.conn.events.only = solo eventos

journal.window.entities.copy.conn.evidence.caption = las entradas que sustentan esta conexión: evidencia, no una conclusión

journal.window.entities.copy.conn.evidence.failed = no se pudieron cargar estas entradas. vuelve a intentarlo.

journal.window.entities.copy.conn.evidence.more = mostrando { $slot1 } de { $slot2 }. mostrar más

journal.window.entities.copy.conn.evidence.view.entity = ver entidad →

journal.window.entities.copy.conn.horizon = las conexiones por coincidir en un lugar llegan solo hasta { $slot1 }. los { $slot2 } días anteriores siguen en tu diario y esas conexiones todavía no se han creado.

journal.window.entities.copy.conn.horizon.one = las conexiones por coincidir en un lugar llegan solo hasta { $slot1 }. hay un día anterior en tu diario y esas conexiones todavía no se han creado.

journal.window.entities.copy.conn.index.action = revisar el estado del sistema →

journal.window.entities.copy.conn.index.unavailable = las conexiones no están disponibles ahora mismo.

journal.window.entities.copy.conn.kind.chip.words.mentioned = menciones

journal.window.entities.copy.conn.kind.words.attended.with = eventos

journal.window.entities.copy.conn.kind.words.co.present = en el mismo lugar

journal.window.entities.copy.conn.kind.words.created = creado

journal.window.entities.copy.conn.kind.words.family.of = familia

journal.window.entities.copy.conn.kind.words.knows = conoce

journal.window.entities.copy.conn.kind.words.mentioned = mencionado

journal.window.entities.copy.conn.kind.words.messaged.with = intercambio de mensajes

journal.window.entities.copy.conn.kind.words.other = relacionado

journal.window.entities.copy.conn.kind.words.party.of = figura como parte

journal.window.entities.copy.conn.kind.words.reports.to = reporta a

journal.window.entities.copy.conn.kind.words.scheduled.with = agendado

journal.window.entities.copy.conn.kind.words.spoke.with = habló

journal.window.entities.copy.conn.kind.words.uses = usa

journal.window.entities.copy.conn.kind.words.works.at = trabaja en

journal.window.entities.copy.conn.kind.words.works.with = trabaja con

journal.window.entities.copy.conn.label.fallbacks.co.present = tiempo en el mismo lugar

journal.window.entities.copy.conn.label.fallbacks.mentioned = surgió en la conversación

journal.window.entities.copy.conn.label.fallbacks.spoke.with = una conversación

journal.window.entities.copy.conn.load.failed = no se pudieron cargar las conexiones. vuelve a intentarlo.

journal.window.entities.copy.conn.row.meta = { $slot1 } momentos · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = { $slot1 } eventos en común · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 momento · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = 1 evento en común · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.words.calendar = eventos del calendario

journal.window.entities.copy.conn.source.words.co.presence = momentos compartidos

journal.window.entities.copy.conn.source.words.document = documentos

journal.window.entities.copy.conn.source.words.event.legacy = eventos más antiguos del calendario

journal.window.entities.copy.conn.source.words.mention = conversación

journal.window.entities.copy.conn.source.words.messaging = mensajes

journal.window.entities.copy.conn.source.words.participation = registros de actividad

journal.window.entities.copy.conn.source.words.speaker = conversación

journal.window.entities.copy.conn.summary = { $slot1 } con evidencia directa · { $slot2 } solo de eventos compartidos

journal.window.entities.copy.conn.summary.calendar = { $slot1 } solo de tu calendario

journal.window.entities.copy.conn.with.you.eyebrow = contigo

journal.window.entities.copy.conn.with.you.failed = no se pudo revisar tu propio historial con esta entidad justo ahora.

journal.window.entities.copy.conn.with.you.toggle = ver las entradas ›

journal.window.entities.copy.detach.confirm = ¿mantener { $slot1 } fuera de { $slot2 }? sigue en tu diario y puedes volver a agregarla cuando quieras.

journal.window.entities.copy.detach.done = se mantuvo fuera de { $slot1 }. { $slot2 } sigue en tu diario.

journal.window.entities.copy.detach.find.action = buscar en tu diario →

journal.window.entities.copy.detach.reattach.action = volver a agregar →

journal.window.entities.copy.detected.all.hidden = todo lo detectado aquí últimamente está oculto.

journal.window.entities.copy.detected.empty = todavía no hay nada aquí. verás personas, lugares y cosas a medida que agregues contenido a tu diario.

journal.window.entities.copy.detected.hidden.badge = oculto

journal.window.entities.copy.detected.hidden.count = { $slot1 } nombres ocultos en { $slot2 }

journal.window.entities.copy.detected.hidden.count.one = 1 nombre oculto en { $slot1 }

journal.window.entities.copy.detected.hidden.heading = oculto en { $slot1 }

journal.window.entities.copy.detected.hidden.last = se detectó por última vez { $slot1 }

journal.window.entities.copy.detected.hidden.lede = un nombre oculto sigue en tu diario y sigue oculto por más que vuelva a aparecer. las detecciones del nombre aquí quedan fuera de la búsqueda, los agentes conectados no pueden acceder a ellas y tu diario no agregará el nombre a esta faceta.

journal.window.entities.copy.detected.hidden.show = mostrar lo oculto

journal.window.entities.copy.detected.hidden.stop.show = dejar de mostrar lo oculto

journal.window.entities.copy.detected.hide.action = ocultar { $slot1 } en { $slot2 }

journal.window.entities.copy.detected.hide.done = el nombre { $slot1 } está oculto en { $slot2 }.

journal.window.entities.copy.detected.hide.done.detail = el nombre sigue oculto, por más que vuelva a aparecer.

journal.window.entities.copy.detected.hide.failed = no se pudo ocultar { $slot1 }. no cambió nada.

journal.window.entities.copy.detected.hide.no.search = la búsqueda y los agentes conectados todavía pueden encontrar detecciones de este nombre en esta faceta.

journal.window.entities.copy.detected.hide.try.again = reintentar

journal.window.entities.copy.detected.still.hidden = { $slot1 } todavía coincide con { $slot2 }, una entidad oculta.

journal.window.entities.copy.detected.still.hidden.open = abrir { $slot1 }

journal.window.entities.copy.detected.unhide = volver a mostrar

journal.window.entities.copy.detected.unhide.failed = no se pudo dejar de ocultar { $slot1 }. no cambió nada.

journal.window.entities.copy.detected.unreadable = no se pueden mostrar las detecciones aquí. tu diario no pudo leer qué nombres ocultaste en esta faceta.

journal.window.entities.copy.faces.busy = tu diario está ocupado con datos de rostros ahora mismo, así que no cambió nada.

journal.window.entities.copy.faces.change = cambiar foto de perfil

journal.window.entities.copy.faces.changed = esto cambió desde que se cargó la página, así que no se deshizo.

journal.window.entities.copy.faces.chosen.alt = foto de perfil de { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = elegiste esta foto de perfil para { $slot1 }.

journal.window.entities.copy.faces.disabled = las sugerencias de foto de perfil están desactivadas, así que no cambió nada.

journal.window.entities.copy.faces.dismissed.lede = elegiste no usar foto de perfil para { $slot1 }. si aparecen otros rostros que podrían ser { $slot2 }, pueden mostrarse aquí.

journal.window.entities.copy.faces.done.chosen = se guardó la foto de perfil para { $slot1 }.

journal.window.entities.copy.faces.done.dismissed = sin foto de perfil para { $slot1 }.

journal.window.entities.copy.faces.done.rejected = ok, ese no es { $slot1 }.

journal.window.entities.copy.faces.face.alt = un rostro de una reunión el { $slot1 } que podría ser { $slot2 }

journal.window.entities.copy.faces.facet.hint = elige una foto de perfil para { $slot1 }

journal.window.entities.copy.faces.failed = eso no se guardó.

journal.window.entities.copy.faces.from.day = de una reunión el { $slot1 }

journal.window.entities.copy.faces.gone = ese rostro ya no está disponible.

journal.window.entities.copy.faces.heading = foto de perfil

journal.window.entities.copy.faces.load.failed = no se pudieron cargar estos rostros.

journal.window.entities.copy.faces.merge.reason = los rostros de tus reuniones sugieren que pueden ser la misma persona.

journal.window.entities.copy.faces.none = ninguno de estos

journal.window.entities.copy.faces.not.them = no es { $slot1 }

journal.window.entities.copy.faces.possible.lede = estos rostros de tus reuniones podrían ser { $slot1 }. no se usa ninguno hasta que elijas uno.

journal.window.entities.copy.faces.possible.title = elige una foto de perfil para { $slot1 }

journal.window.entities.copy.faces.refresh = actualizar

journal.window.entities.copy.faces.remove = no usar foto de perfil

journal.window.entities.copy.faces.retry = reintentar

journal.window.entities.copy.faces.see.others = elegir otro

journal.window.entities.copy.faces.settings.link = actívalas en configuración

journal.window.entities.copy.faces.show.again = deshacer

journal.window.entities.copy.faces.source.anchored = junto a su nombre

journal.window.entities.copy.faces.source.box = en su recuadro de video

journal.window.entities.copy.faces.stale = esto cambió desde que se cargó la página, así que no se guardó nada.

journal.window.entities.copy.faces.suggested.badge = sugerida

journal.window.entities.copy.faces.suggested.lede = tu diario eligió este rostro de las grabaciones de tus reuniones. es solo una sugerencia hasta que digas que sí.

journal.window.entities.copy.faces.suggested.title = ¿es { $slot1 }?

journal.window.entities.copy.faces.unconfirmed.alt = un rostro de una reunión que podría ser { $slot1 }, sin confirmar

journal.window.entities.copy.faces.unconfirmed.badge = sin confirmar

journal.window.entities.copy.faces.undo = deshacer

journal.window.entities.copy.faces.undone = deshecho.

journal.window.entities.copy.faces.use = usar esta foto de perfil

journal.window.entities.copy.faces.yes = sí, usar esta foto de perfil

journal.window.entities.copy.grid.clear.range = quitar el rango

journal.window.entities.copy.grid.day.one = día

journal.window.entities.copy.grid.day.other = días

journal.window.entities.copy.grid.default.day = día más reciente: { $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } { $slot2 } en { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = mostrar todos los { $slot1 } { $slot2 }

journal.window.entities.copy.grid.title = notas a lo largo del tiempo

journal.window.entities.copy.grid.unit.none = todavía no hay nada

journal.window.entities.copy.grid.unit.one = nota

journal.window.entities.copy.grid.unit.other = notas

journal.window.entities.copy.hide.pane.help = pasa esta entidad a ocultas, donde puedes volver a mostrarla. las notas guardadas y las detecciones del nombre en facetas salen de la búsqueda y los agentes conectados no pueden acceder a ellas.

journal.window.entities.copy.obs.disclosure = de { $slot2 } notas, se muestran las { $slot1 } más recientes

journal.window.entities.copy.obs.empty = todavía nada con { $slot1 }.

journal.window.entities.copy.obs.heading = notas

journal.window.entities.copy.obs.load.failed = no se pudieron cargar estas notas. vuelve a intentarlo →

journal.window.entities.copy.obs.source.link.title = ver este día

journal.window.entities.copy.scope.empty.action = mostrar todo tu diario

journal.window.entities.copy.scope.empty.body = las entidades aparecen aquí a medida que tu diario guarda personas, lugares y proyectos en esta faceta.

journal.window.entities.copy.scope.empty.title = todavía nada en { $slot1 }.

journal.window.entities.copy.scope.facet.missing = esa faceta ya no está en tu diario. ahora ves el diario completo.

journal.window.entities.copy.scope.showing = mostrando

journal.window.entities.copy.trust.action.failed = ese cambio de entidad no terminó.

journal.window.entities.copy.trust.heading = fusión y alias

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = todavía no hay historial de identidad disponible.

journal.window.entities.copy.trust.history.heading = historial de versiones

journal.window.entities.copy.trust.history.suggested.by = sugerido por { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = sin identidad previa

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · alias: { $slot3 }

journal.window.entities.copy.trust.load.failed = no se pudieron cargar los detalles de fusión. vuelve a intentarlo.

journal.window.entities.copy.trust.merge.action = previsualizar fusión

journal.window.entities.copy.trust.merge.confirm = ¿fusionar { $slot1 } en { $slot2 }? una fusión no se puede deshacer.

journal.window.entities.copy.trust.merge.confirm.action = confirmar fusión

journal.window.entities.copy.trust.merge.done = se fusionó.

journal.window.entities.copy.trust.merge.label = fusionar en

journal.window.entities.copy.trust.preview.counts = muestras de voz agregadas: { $slot1 } · muestras tras la fusión: { $slot2 } · notas bajo el nombre que se fusiona: { $slot3 } · etiquetas de hablante cambiadas: { $slot4 } · registros de actividad cambiados: { $slot5 }

journal.window.entities.copy.trust.preview.summary = alias agregados: { $slot1 } · correos agregados: { $slot2 }

journal.window.entities.copy.trust.restore.action = restaurar esta versión

journal.window.entities.copy.trust.restore.confirm = ¿restaurar la identidad de esta versión? la identidad actual permanecerá en el historial.

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = ninguna sugerencia de fusión abierta involucra a esta entidad.

journal.window.entities.copy.trust.suggestions.heading = sugerencias de fusión abiertas

journal.window.entities.copy.voice.changed = esa muestra cambió. recarga la lista antes de quitarla.

journal.window.entities.copy.voice.empty = no hay muestras de voz guardadas para esta persona.

journal.window.entities.copy.voice.error = no se pudieron leer ni cambiar esas muestras de voz. vuelve a intentarlo.

journal.window.entities.copy.voice.heading = muestras de voz

journal.window.entities.copy.voice.loading = cargando muestras de voz…

journal.window.entities.copy.voice.more = mostrar más

journal.window.entities.copy.voice.open = abrir grabación

journal.window.entities.copy.voice.remove = quitar

journal.window.entities.copy.voice.retry = reintentar

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = si tu diario vuelve a encontrar este nombre más adelante, se agrega como una entidad nueva.

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = si tu diario vuelve a encontrar alguna, se agrega como una entidad nueva.

journal.window.entities.entity.delete.copy.back.back = atrás

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = algo más está cambiando esto en este momento. vuelve a intentarlo en un minuto.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = algo más está cambiando esto en este momento, así que no se movió. vuelve a intentarlo en un minuto.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = algo más está cambiando esto en este momento, así que no se borró. vuelve a intentarlo en un minuto.

journal.window.entities.entity.delete.copy.button.delete = eliminar

journal.window.entities.entity.delete.copy.cancel.cancel = cancelar

journal.window.entities.entity.delete.copy.delete.delete = eliminar

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = detalles e historial de versiones

journal.window.entities.entity.delete.copy.done.done = listo

journal.window.entities.entity.delete.copy.erase.now.erase.now = borrar ahora

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = lugar y notas en 1 faceta

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = lugar y notas en cada faceta

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = esto ya no está en tu diario.

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = tu diario necesita al menos una faceta que no esté silenciada.

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = se borran los datos propios de la entidad:

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = se mueven los datos propios de la entidad:

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = mover a la papelera

journal.window.entities.entity.delete.copy.open.trash.open.trash = abrir la papelera

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = esto no se borró. vuelve a intentarlo.

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = esto no se movió. vuelve a intentarlo.

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = esto borra, de cada una, sus detalles, su historial de versiones, su lugar y sus notas en cada faceta, y lo que tu diario guarda sobre sus voces, si hay algo.

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = esto mueve, de cada una, sus detalles, su historial de versiones, su lugar y sus notas en cada faceta, y lo que tu diario guarda sobre sus voces, si hay algo.

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = esta entidad eres tú y tu propia entidad no se puede eliminar.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = esta entidad sale de tu diario ahora y no se puede recuperar.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = esta entidad sale de tu diario ahora y se queda en la papelera hasta que se borre. puedes recuperar esta entidad hasta entonces.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = salen de tu diario ahora y no se pueden recuperar.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = salen de tu diario ahora y se quedan en la papelera. después se borran. puedes recuperar cada una hasta entonces.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = no se pudo actualizar el registro de entidades de tu diario. no se movió nada.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = no se pudo actualizar el registro de entidades de tu diario. no se borró nada.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = no se pudo actualizar el registro de entidades de tu diario, así que esto no se movió.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = no se pudo actualizar el registro de entidades de tu diario, así que esto no se borró.

journal.window.entities.entity.delete.copy.recover.recover = recuperar

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = seleccionar todo en esta página

journal.window.entities.entity.delete.copy.select.all.select.all = seleccionar todo

journal.window.entities.entity.delete.copy.select.select = seleccionar

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = las transcripciones, los resúmenes y las actividades en otras partes de tu diario no se borran y pueden seguir mencionándolas.

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = las transcripciones, los resúmenes y las actividades en otras partes de tu diario siguen donde están y pueden seguir mencionándolas.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = las transcripciones, los resúmenes y las actividades en otras partes de tu diario no se borran y pueden seguir mencionando este nombre.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = las transcripciones, los resúmenes y las actividades en otras partes de tu diario siguen donde están y pueden seguir mencionando este nombre.

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = voz guardada, si la hay

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = voz guardada

journal.window.entities.field.label.alternative.names.akas = nombres alternativos (alias)

journal.window.entities.field.label.description = descripción

journal.window.entities.field.label.name = nombre

journal.window.entities.field.label.type = tipo

journal.window.entities.field.placeholder.alias1.alias2.alias3 = alias1, alias2, alias3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = p. ej., líder de ingeniería del proyecto, contacto principal de ventas…

journal.window.entities.field.placeholder.enter.description = escribe una descripción…

journal.window.entities.field.placeholder.search.entities = buscar entidades…

journal.window.entities.field.placeholder.type.a.name.to.find.it = escribe un nombre para encontrarlo

journal.window.entities.folder.all = todas

journal.window.entities.folder.companies = organizaciones

journal.window.entities.folder.duplicates = posibles duplicados

journal.window.entities.folder.hidden = ocultas

journal.window.entities.folder.other = otras

journal.window.entities.folder.people = personas

journal.window.entities.folder.projects = proyectos

journal.window.entities.folder.places = lugares

journal.window.entities.places.folder.note = lugares que aparecen en tu diario, hayas estado ahí o no.

journal.window.entities.connections.came.up.word = en las mismas entradas

journal.window.entities.connections.came.up.you = en las mismas entradas que tú

journal.window.entities.connections.came.up.disclosure = { $names_quantity ->
    [one] { $names } que aparece en las mismas entradas
    [many] { $names } que aparecen en las mismas entradas
   *[other] { $names } que aparecen en las mismas entradas
}

journal.window.entities.folder.tools = herramientas

journal.window.entities.heading.couldn.t.load.entities = No se pudieron cargar las entidades

journal.window.entities.heading.that.search.couldn.t.be.run = no se pudo ejecutar esa búsqueda

journal.window.entities.heading.this.entity.couldn.t.be.loaded = no se pudo cargar esta entidad

journal.window.entities.link.label.back.to.entities = ← volver a las entidades

journal.window.entities.link.label.edit = editar

journal.window.entities.link.label.in.all.facets = en todas las facetas →

journal.window.entities.message.it.may.already.be.back.in = puede que esto ya haya vuelto a tu diario. recarga para revisar.

journal.window.entities.message.it.may.already.be.erased.reload = puede que esto ya se haya borrado. recarga para revisar.

journal.window.entities.message.it.may.already.be.in.the = puede que esto ya esté en la papelera. recarga para revisar.

journal.window.entities.message.it.s.back.in.your.journal = volvió a tu diario.

journal.window.entities.message.it.s.in.the.trash.you = esto está en la papelera. puedes volver a intentarlo desde ahí.

journal.window.entities.message.it.s.still.in.the.trash = sigue en la papelera. puedes volver a intentarlo desde ahí.

journal.window.entities.message.it.s.still.in.your.journal = sigue en tu diario.

journal.window.entities.message.they.may.already.be.back.in = puede que ya hayan vuelto a tu diario. recarga para revisar.

journal.window.entities.message.they.may.already.be.erased.reload = puede que ya se hayan borrado. recarga para revisar.

journal.window.entities.message.they.may.already.be.in.the = puede que ya estén en la papelera. recarga para revisar.

journal.window.entities.message.they.re.back.in.your.journal = volvieron a tu diario.

journal.window.entities.message.they.re.still.in.the.trash = siguen en la papelera. puedes volver a intentarlo desde ahí.

journal.window.entities.notes.none = sin notas

journal.window.entities.response.candidate.facet.already.exists = La faceta '{ $facet }' ya existe

journal.window.entities.response.candidate.facet.candidate.accept.failed = no se pudo aceptar el candidato

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = no se pudo descartar el candidato

journal.window.entities.response.candidate.facet.candidate.read.failed = no se pudo leer el candidato

journal.window.entities.response.candidate.facet.facet.creation.failed = no se pudo crear la faceta

journal.window.entities.response.candidate.facet.facet.lookup.failed = no se pudo buscar la faceta

journal.window.entities.response.candidate.facet.slug.invalid = Nombre de faceta no válido '{ $facet }': debe estar en minúsculas, empezar con una letra y contener solo letras, dígitos, guiones o guiones bajos

journal.window.entities.response.candidate.not.found = no se encontró el candidato

journal.window.entities.response.candidate.record.missing = el candidato de fusión no tiene un registro activo que coincida

journal.window.entities.response.candidate.status.accept = no se puede aceptar el candidato con estado{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.dismiss = no se puede descartar el candidato con estado{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.preview = no se puede previsualizar el candidato con estado{ $slot1 }{ $status }

journal.window.entities.response.delete.refusal.ambiguities.unreadable = no se pudieron leer los registros de ambigüedades de tu diario

journal.window.entities.response.delete.refusal.bad.request = no se pudo leer la solicitud de eliminación

journal.window.entities.response.delete.refusal.busy = tu diario está ocupado; vuelve a intentarlo en un momento

journal.window.entities.response.delete.refusal.failed = tu diario no pudo mover esto a la papelera

journal.window.entities.response.delete.refusal.gone = esa entidad no está en tu diario

journal.window.entities.response.delete.refusal.link.unreadable = no se pudo leer un enlace de faceta

journal.window.entities.response.delete.refusal.principal = no puedes eliminarte

journal.window.entities.response.delete.refusal.record.damaged = no se pudo actualizar el registro de entidades eliminadas de tu diario

journal.window.entities.response.detail.access.denied = acceso denegado

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 } y offset no se pueden usar juntos

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } debe ser un entero no negativo

journal.window.entities.response.detail.aka.is.required = el alias es obligatorio

journal.window.entities.response.detail.ambiguity.dismiss.failed = no se pudo descartar la ambigüedad

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.ambiguity.not.found = no se encontró la ambigüedad

journal.window.entities.response.detail.ambiguity.read.failed = no se pudo leer la ambigüedad

journal.window.entities.response.detail.ambiguity.resolve.failed = no se pudo resolver la ambigüedad

journal.window.entities.response.detail.batch.block.failed = no se pudo bloquear el lote

journal.window.entities.response.detail.batch.unblock.failed = no se pudo desbloquear el lote

journal.window.entities.response.detail.body.is.not.valid.json = el cuerpo no es un { $slot1 } válido

journal.window.entities.response.detail.body.must.be.a.json.object = el cuerpo debe ser un objeto { $slot1 }

journal.window.entities.response.detail.candidate.read.failed = no se pudo leer el candidato

journal.window.entities.response.detail.content.is.required = el contenido es obligatorio

journal.window.entities.response.detail.couldn.t.hide.entity = no se pudo ocultar la entidad

journal.window.entities.response.detail.couldn.t.unhide.entity = no se pudo dejar de ocultar la entidad

journal.window.entities.response.detail.day.is.required = el día es obligatorio

journal.window.entities.response.detail.description.is.required = la descripción es obligatoria

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = la actividad de la entidad detectada no está disponible

journal.window.entities.response.detail.detected.entity.not.found = no se encontró la entidad detectada

journal.window.entities.response.detail.detected.entity.save.failed = no se pudo guardar la entidad detectada

journal.window.entities.response.detail.detected.entity.update.failed = no se pudo actualizar la entidad detectada

journal.window.entities.response.detail.detected.read.failed = no se pudo leer lo detectado

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = no se pueden mostrar las detecciones aquí: no se puede leer qué nombres están ocultos

journal.window.entities.response.detail.entity.alias.update.failed = no se pudo actualizar el alias de la entidad

journal.window.entities.response.detail.entity.already.exists = la entidad ya existe

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = La entidad ya existe en la faceta de destino. Usa { $slot1 } para fusionar.

journal.window.entities.response.detail.entity.busy = entidad ocupada

journal.window.entities.response.detail.entity.create.failed = no se pudo crear la entidad

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = No se encontró el directorio de datos de la entidad en la faceta de origen.

journal.window.entities.response.detail.entity.description.update.failed = no se pudo actualizar la descripción de la entidad

journal.window.entities.response.detail.entity.detach.failed = no se pudo dejar fuera esta entidad

journal.window.entities.response.detail.entity.hidden = entidad oculta

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.entity.is.required = la entidad es obligatoria

journal.window.entities.response.detail.entity.move.failed = no se pudo mover la entidad

journal.window.entities.response.detail.entity.name.is.invalid = el nombre de la entidad no es válido

journal.window.entities.response.detail.entity.not.found = no se encontró la entidad

journal.window.entities.response.detail.entity.not.found.in.facet = No se encontró la entidad en la faceta

journal.window.entities.response.detail.entity.not.found.variant2 = No se encontró la entidad

journal.window.entities.response.detail.entity.read.failed = no se pudo leer la entidad

journal.window.entities.response.detail.entity.restore.failed = no se pudo restaurar la entidad

journal.window.entities.response.detail.entity.search.index.is.busy = el índice de búsqueda de entidades está ocupado

journal.window.entities.response.detail.entity.search.index.is.stale = el índice de búsqueda de entidades está desactualizado

journal.window.entities.response.detail.entity.search.index.is.unavailable = el índice de búsqueda de entidades no está disponible

journal.window.entities.response.detail.entity.update.failed = no se pudo actualizar la entidad

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = Ya existe una entidad con este nombre en la faceta

journal.window.entities.response.detail.evidence.is.required = la evidencia es obligatoria

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.facet.is.required = la faceta es obligatoria

journal.window.entities.response.detail.facet.not.found = no se encontró la faceta

journal.window.entities.response.detail.facet.read.failed = no se pudo leer la faceta

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.grid.read.failed = no se pudo leer la cuadrícula

journal.window.entities.response.detail.group.resolve.failed = no se pudo resolver el grupo

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } debe ser { $slot2 }, { $slot3 } o { $slot4 }

journal.window.entities.response.detail.history.read.failed = no se pudo leer el historial

journal.window.entities.response.detail.history.version.was.not.found = no se encontró la versión del historial

journal.window.entities.response.detail.ids.elements.must.be.strings = los elementos de ids deben ser cadenas

journal.window.entities.response.detail.ids.is.required = ids es obligatorio

journal.window.entities.response.detail.ids.must.be.an.array = ids debe ser un arreglo

journal.window.entities.response.detail.index.plate.task.failed = falló una operación del índice

journal.window.entities.response.detail.invalid.detected.entity = entidad detectada no válida

journal.window.entities.response.detail.invalid.target.kind = tipo de destino no válido

journal.window.entities.response.detail.journal.read.failed = no se pudo leer el diario

journal.window.entities.response.detail.limit.bounded.two.hundred = el límite debe estar entre 0 y 200

journal.window.entities.response.detail.limit.is.required = el límite es obligatorio

journal.window.entities.response.detail.limit.must.be.an.integer = el límite debe ser un entero

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } debe contener solo cadenas

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } no debe estar vacío

journal.window.entities.response.detail.merge.candidate.accept.failed = no se pudo aceptar el candidato de fusión

journal.window.entities.response.detail.merge.candidate.dismiss.failed = no se pudo descartar el candidato de fusión

journal.window.entities.response.detail.merge.candidate.record.failed = no se pudo registrar el candidato de fusión

journal.window.entities.response.detail.merge.commit.failed = no se pudo aplicar la fusión

journal.window.entities.response.detail.merge.preview.failed = no se pudo previsualizar la fusión

journal.window.entities.response.detail.missing.name.key = Falta { $slot1 }

journal.window.entities.response.detail.name.is.required = el nombre es obligatorio

journal.window.entities.response.detail.no.data.provided = No se proporcionaron datos

journal.window.entities.response.detail.observation.content.cannot.be.empty = el contenido de la observación no puede estar vacío

journal.window.entities.response.detail.observation.entity.lookup.failed = no se pudo buscar la entidad de la observación

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = el desplazamiento debe ser un entero no negativo

journal.window.entities.response.detail.offset.must.not.be.negative = el desplazamiento no debe ser negativo

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } y { $slot2 } son obligatorios

journal.window.entities.response.detail.operation.is.required = la operación es obligatoria

journal.window.entities.response.detail.operation.must.be.a.string = la operación debe ser una cadena

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = la entidad que elegiste no está en esta faceta

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = la entidad que elegiste está oculta

journal.window.entities.response.detail.request.body.could.not.be.read = no se pudo leer el cuerpo de la solicitud

journal.window.entities.response.detail.resolution.task.failed = falló la tarea de resolución

journal.window.entities.response.detail.restore.is.not.available = la restauración no está disponible

journal.window.entities.response.detail.review.item.not.found = no se encontró el elemento de revisión

journal.window.entities.response.detail.review.read.failed = no se pudo leer la revisión

journal.window.entities.response.detail.review.restore.failed = no se pudo restaurar la revisión

journal.window.entities.response.detail.review.sweep.failed = falló la revisión automática

journal.window.entities.response.detail.revision.is.required = el campo "revision" es obligatorio

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since debe ser una fecha en formato { $slot1 }

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } debe ser { $slot2 } o { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = la fuente y el destino corresponden a la misma entidad.

journal.window.entities.response.detail.source.is.required = la fuente es obligatoria

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } debe ser { $slot2 } o { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = se están procesando las sugerencias. vuelve a intentarlo

journal.window.entities.response.detail.target.is.required = el destino es obligatorio

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = no se pudo cambiar el nombre, así que no cambió nada

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = no se pueden leer los nombres ocultos en esta faceta, así que no cambió nada

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = esta entidad está oculta. vuelve a mostrarla para poder cambiar sus nombres

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = esta entidad está oculta. primero vuelve a mostrarla en la vista de entidades.

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } es obligatorio

journal.window.entities.response.detail.type.and.name.are.required = El tipo y el nombre son obligatorios

journal.window.entities.response.detail.type.is.required = el tipo es obligatorio

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = el tipo debe ser un tipo de entidad canónico o "other"

journal.window.entities.response.detail.version.id.is.required = { $slot1 } es obligatorio

journal.window.entities.response.merge.refusal.both.principal = no se pueden fusionar: ambas están marcadas como "tú".

journal.window.entities.response.merge.refusal.person.place = no se puede fusionar una persona con un lugar.

journal.window.entities.response.merge.refusal.person.type = solo se puede fusionar una persona con otra persona.

journal.window.entities.response.merge.refusal.principal.type = solo puedes fusionar la entidad que te representa con una persona.

journal.window.entities.response.merge.refusal.same.entity = La fuente y el destino deben ser entidades distintas.

journal.window.entities.response.merge.refusal.source.hidden = para fusionar la entidad oculta, primero vuelve a mostrarla.

journal.window.entities.response.merge.refusal.source.missing = No se encontró la entidad de origen:{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = vuelve a mostrar la entidad de destino antes de fusionar.

journal.window.entities.response.merge.refusal.target.missing = No se encontró la entidad de destino:{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = Contacta a un operador para reparar esta fusión.

journal.window.entities.response.photo.entity.not.found = no se pudo encontrar a esa persona.

journal.window.entities.response.photo.face.action.changed = esto cambió desde que se cargó la página. recarga la página.

journal.window.entities.response.photo.face.not.found = esa foto ya no está disponible.

journal.window.entities.response.photo.faces.busy = los datos del rostro están en uso. inténtalo en breve.

journal.window.entities.response.photo.faces.disabled = activa las sugerencias de foto de perfil antes de cambiar una foto de perfil.

journal.window.entities.response.photo.faces.enabled = desactiva las sugerencias de foto de perfil antes de borrar los datos del rostro.

journal.window.entities.response.photo.faces.read.failed = no se pudieron leer esas fotos. vuelve a intentarlo.

journal.window.entities.response.photo.request.invalid = no se pudo leer esa solicitud de foto.

journal.window.entities.response.refused = Solicitud de entidad rechazada

journal.window.entities.section.heading.detach = dejar fuera de esta faceta

journal.window.entities.section.heading.no.entities.yet = todavía no hay entidades

journal.window.entities.state.edit.loading = cargando…

journal.window.entities.state.edit.unavailable = no disponible

journal.window.entities.text.couldn.t.hide.them = no se pudieron ocultar.

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = el proceso se interrumpió. "deshacer" vuelve a mostrar lo que se ocultó.

journal.window.entities.text.loading = cargando…

journal.window.entities.text.loading.entities = cargando entidades…

journal.window.entities.text.undo.stopped.before.putting.any.back = no se restauró ninguna entidad. siguen en la sección "ocultas".

journal.window.entities.title.couldn.t.erase.those = no se pudieron borrar esas entidades

journal.window.entities.title.couldn.t.move.that.to.the = no se pudo mover esa entidad a la papelera

journal.window.entities.title.couldn.t.move.those.to.the = no se pudieron mover esas entidades a la papelera

journal.window.entities.title.couldn.t.recover.those = no se pudieron recuperar esas entidades

journal.window.entities.title.delete.this.entity = ¿eliminar esta entidad?

journal.window.entities.title.erase.this.entity.now = ¿borrar esta entidad ahora?

journal.window.entities.title.moved.to.the.trash = se movió a la papelera

journal.window.entities.title.your.journal.didn.t.answer = tu diario no respondió

journal.window.entities.tooltip.add.to.facet = Agregar a la faceta

journal.window.entities.tooltip.cannot.hide.yourself = no puedes ocultarte

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = oculta y fuera de esta faceta

journal.window.entities.tooltip.has.voiceprint = Tiene huella de voz

journal.window.entities.tooltip.this.entity.is.hidden = esta entidad está oculta

journal.window.entities.tooltip.this.is.you = eres tú

journal.window.entities.tooltip.this.is.your.entity.in.this = Esta es tu entidad en esta faceta

journal.window.entities.tooltip.unhide.this.entity = volver a mostrar esta entidad

journal.window.entities.visible.text.attach.to = asociar a

journal.window.entities.visible.text.attach.to.facet = asociar a la faceta

journal.window.entities.visible.text.attaching = asociando…

journal.window.entities.visible.text.cancel = cancelar

journal.window.entities.visible.text.clear.selection = quitar la selección

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = lista separada por comas de nombres alternativos para la transcripción de audio

journal.window.entities.visible.text.connections = conexiones

journal.window.entities.visible.text.couldn.t.load.that.page.of = no se pudo cargar esa página de entidades.

journal.window.entities.visible.text.description = descripción

journal.window.entities.visible.text.detach = dejar fuera

journal.window.entities.visible.text.detached = fuera

journal.window.entities.visible.text.dots.are.the.facets.a.name = los puntos son las facetas en las que aparece un nombre.

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = cada par de abajo se convierte en una entidad. la fusión no se puede deshacer.

journal.window.entities.visible.text.edit.entity = editar entidad

journal.window.entities.visible.text.entities = entidades

journal.window.entities.visible.text.facets = facetas

journal.window.entities.visible.text.failed.to.save.changes = no se pudieron guardar los cambios

journal.window.entities.visible.text.found.by.ai.in.the.last = la IA las encontró en los últimos 30 días. usa la estrella para agregarlas a tu diario

journal.window.entities.visible.text.has.voiceprint = Tiene huella de voz

journal.window.entities.visible.text.hidden = oculta

journal.window.entities.visible.text.hide = ocultar

journal.window.entities.visible.text.hiding = ocultando…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (¿cómo se relaciona esta entidad con esta faceta?)

journal.window.entities.visible.text.loading = cargando…

journal.window.entities.visible.text.loading.entities = cargando entidades…

journal.window.entities.visible.text.loading.this.entity = cargando esta entidad…

journal.window.entities.visible.text.more.about.hidden = más sobre las entidades ocultas

journal.window.entities.visible.text.name.is.required = el nombre es obligatorio

journal.window.entities.visible.text.names.shaped.like.codes.file.names = nombres con forma de códigos, nombres de archivo o números de solicitud. ninguno tiene una nota.

journal.window.entities.visible.text.no.description.click.to.add = sin descripción. haz clic para agregar…

journal.window.entities.visible.text.no.entities.match.your.search = ninguna entidad coincide con tu búsqueda.

journal.window.entities.visible.text.no.entity.matches.that.name = ninguna entidad coincide con ese nombre.

journal.window.entities.visible.text.not.attached = sin faceta asociada

journal.window.entities.visible.text.not.attached.to.any.facets.yet = todavía no está asociada a ninguna faceta.

journal.window.entities.visible.text.only.in.facets.you.muted = solo en facetas que silenciaste.

journal.window.entities.visible.text.not.now = ahora no

journal.window.entities.visible.text.nothing.here = aquí no hay nada.

journal.window.entities.visible.text.pairs.that.might.be.the.same = pares que podrían ser la misma persona o cosa. la fusión no se puede deshacer.

journal.window.entities.visible.text.people.places.and.things.you.re = personas, lugares y cosas que cuidas

journal.window.entities.visible.text.review.the.group = revisar el grupo

journal.window.entities.visible.text.save = guardar

journal.window.entities.visible.text.save.changes = guardar cambios

journal.window.entities.visible.text.saved = ¡se guardó!

journal.window.entities.visible.text.saving = guardando…

journal.window.entities.visible.text.select.a.facet.to.add.entities = Selecciona una faceta para agregar entidades a tu diario.

journal.window.entities.visible.text.still.working = todavía en curso…

journal.window.entities.visible.text.they.move.to.hidden.where.you = pasan a "ocultas", donde puedes volver a mostrarlas. los agentes conectados no pueden acceder a ellas. tu entidad nunca está en este grupo.

journal.window.entities.visible.text.try.again = reintentar

journal.window.entities.visible.text.undo = deshacer

journal.window.entities.visible.text.unhide = volver a mostrar

journal.window.entities.visible.text.unhiding = volviendo a mostrar…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = las que no están seleccionadas se quedan como están.

journal.window.entities.visible.text.worth.a.look = merece un vistazo

journal.window.entities.visible.text.you = tú

journal.window.entities.voice.invalid.key = clave de muestra de voz no válida

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = no se pudo mantener por separado. sigue en la lista.

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = no se pudieron mantener por separado. siguen en la lista.

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = no se pudo fusionar. sigue en la lista.

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = no se pudieron fusionar. siguen en la lista.

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = no se pudo buscar un destino para fusionar.

journal.window.entities.window.explanation.failed.to.load.observations = estas notas no se pudieron cargar

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = no se pudo cargar esta entidad, así que no se puede editar.

journal.window.entities.window.state.text.couldn.t.attach.entity = no se pudo asociar la entidad a la faceta

journal.window.entities.window.state.text.couldn.t.detach.entity = no se pudo dejar fuera esta entidad

journal.window.entities.window.state.text.couldn.t.hide.entity = no se pudo ocultar la entidad

journal.window.entities.window.state.text.couldn.t.re.attach.entity = no se pudo volver a agregar esta entidad

journal.window.entities.window.state.text.couldn.t.save.description = no se pudo guardar la descripción

journal.window.entities.window.state.text.couldn.t.unhide.entity = no se pudo volver a mostrar la entidad

journal.window.entities.window.state.text.failed.to.attach = No se pudo asociar

journal.window.entities.window.state.text.failed.to.attach.variant2 = no se pudo asociar

journal.window.entities.window.state.text.failed.to.detach = No se pudo separar

journal.window.entities.window.state.text.failed.to.re.attach = No se pudo volver a asociar

journal.window.entities.window.state.text.failed.to.save = No se pudo guardar

journal.window.entities.window.state.text.finding.entities = buscando entidades…

journal.window.entities.window.state.text.loading.this.entity = cargando esta entidad…

journal.window.entities.window.state.text.next.page = página siguiente

journal.window.entities.window.state.text.not.set = sin definir

journal.window.entities.window.state.text.previous.page = página anterior

journal.window.entities.window.state.text.suggested.match = coincidencia sugerida

journal.window.entities.window.state.text.try.again = vuelve a intentarlo.

journal.window.facets.activities.copy.action.correct = eso no está bien

journal.window.facets.activities.copy.action.edit = editar

journal.window.facets.activities.copy.action.hide = ocultar

journal.window.facets.activities.copy.action.separate = separar

journal.window.facets.activities.copy.action.separate.yes = separarla

journal.window.facets.activities.copy.action.unhide = volver a mostrar

journal.window.facets.activities.copy.back = atrás

journal.window.facets.activities.copy.cancel = cancelar

journal.window.facets.activities.copy.correct.title = eso no está bien

journal.window.facets.activities.copy.correct.what = qué pasó en realidad

journal.window.facets.activities.copy.correct.who = quién lo dijo

journal.window.facets.activities.copy.corrected.by.you = la corregiste tú

journal.window.facets.activities.copy.cue.edited = la editaste tú

journal.window.facets.activities.copy.empty.facet.show.all = mostrar todas las facetas

journal.window.facets.activities.copy.empty.today.heading = todavía no hay nada hoy

journal.window.facets.activities.copy.evidence.open = abrir en recuerdos ›

journal.window.facets.activities.copy.heading.accounts = qué la registró

journal.window.facets.activities.copy.heading.description = descripción

journal.window.facets.activities.copy.heading.history = historial

journal.window.facets.activities.copy.heading.summary = resumen

journal.window.facets.activities.copy.hidden.outline = oculta

journal.window.facets.activities.copy.history.remove = deshacer edición

journal.window.facets.activities.copy.history.removed = quitada

journal.window.facets.activities.copy.history.you.hid = la ocultaste

journal.window.facets.activities.copy.history.you.unhid = volviste a mostrarla

journal.window.facets.activities.copy.home.today.link = todas las actividades de hoy →

journal.window.facets.activities.copy.label.description = descripción

journal.window.facets.activities.copy.label.title = título

journal.window.facets.activities.copy.lines.loading = buscando las líneas de diálogo…

journal.window.facets.activities.copy.lines.only = solo estas líneas

journal.window.facets.activities.copy.lines.others = otras líneas de diálogo

journal.window.facets.activities.copy.load.error = no se pudieron cargar las actividades

journal.window.facets.activities.copy.loading = cargando actividades…

journal.window.facets.activities.copy.now = ahora

journal.window.facets.activities.copy.people.loading = cargando las personas de tu diario…

journal.window.facets.activities.copy.person.search = encontrar una persona

journal.window.facets.activities.copy.reason.other = oculta

journal.window.facets.activities.copy.reason.owner = ocultaste esto

journal.window.facets.activities.copy.save = guardar

journal.window.facets.activities.copy.scope.all.option = todas las facetas

journal.window.facets.activities.copy.sheet.close = cerrar

journal.window.facets.activities.copy.show.hidden = mostrar ocultas

journal.window.facets.activities.copy.speaker.me = yo

journal.window.facets.activities.copy.speaker.person = una persona

journal.window.facets.activities.copy.state.removed = quitada

journal.window.facets.activities.copy.state.removed.by.you = la quitaste tú

journal.window.facets.activities.copy.stop.showing.hidden = dejar de mostrar ocultas

journal.window.facets.activities.copy.unhide = volver a mostrar

journal.window.facets.activities.copy.untimed.heading = sin hora

journal.window.facets.activities.copy.updating = actualizando…

journal.window.facets.activities.months.short.apr = abr

journal.window.facets.activities.months.short.aug = ago

journal.window.facets.activities.months.short.dec = dic

journal.window.facets.activities.months.short.feb = feb

journal.window.facets.activities.months.short.jan = ene

journal.window.facets.activities.months.short.jul = jul

journal.window.facets.activities.months.short.jun = jun

journal.window.facets.activities.months.short.mar = mar

journal.window.facets.activities.months.short.may = may

journal.window.facets.activities.months.short.nov = nov

journal.window.facets.activities.months.short.oct = oct

journal.window.facets.activities.months.short.sep = sep

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = las actividades están en uso y no se pudieron actualizar. vuelve a intentarlo en un momento.

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = el día no debe ser posterior a hoy

journal.window.facets.activities.response.error.detail.day.not.found = No se encontró el día

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = cada línea indica sus campos stream, segment, source y sentence_id

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = la faceta no debe estar vacía

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = Formato de mes no válido, se esperaba { $slot1 }

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = el campo "lines" debe contener una lista de líneas

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = solo un registro en un grupo de dos o más se puede separar

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patch debe ser un objeto no vacío

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patch no debe estar vacío

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback debe ser true o false

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position, timestamp y actor identifican la edición que quieres quitar

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = solo la persona propietaria del diario puede quitar una edición

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = solo quien posee el diario puede indicar quién dijo una línea

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = solo la persona propietaria del diario puede separar un grupo

journal.window.facets.activities.response.error.detail.source.must.be.user = source debe ser { $slot1 }

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speaker es { $slot1 }, { $slot2 } o { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = el título no debe estar vacío

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = las actividades están en uso y no se pudieron actualizar. vuelve a intentarlo en un momento.

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = solo tú puedes quitar una corrección.

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = solo tú puedes decir quién dijo estas líneas.

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = solo tú puedes separar un grupo.

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = no se pudo crear esa actividad porque ya existe.

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = esa actividad no está en la faceta.

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = no se pudo usar esa configuración de actividad.

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = no se pudo usar ese día.

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = no se pudo quitar esa edición.

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = no se pudo usar ese mes.

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = esa solicitud no terminó.

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = esto no forma parte de ningún grupo.

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = se está moviendo este registro. podrás editarlo cuando termine el traslado.

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = no se pudo guardar quién dijo esas líneas.

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = una línea se atribuye a la persona equivocada

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = las actividades aparecen aquí poco después de terminar y pueden ampliarse conforme llega más información.

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = agregada con el comando de solstone

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = a medida que pasa el día, aquí aparecen actividades de lo que compartes.

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = no se puede leer en este momento

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = cambiada con el comando de solstone

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = no se pudieron cargar las personas de tu diario.

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = no se pudo quitar eso. vuelve a intentarlo en un momento.

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = no se pudo guardar eso. vuelve a intentarlo en un momento.

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = no se pudo guardar. tus cambios siguen aquí, así que puedes volver a intentarlo.

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = se encontró en segmentos de una fuente desconocida

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = se encontró en segmentos de más de una fuente

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = se amplió al recibirse más información

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = oculta de las vistas, la búsqueda y las nuevas solicitudes de agentes. sigue en tu diario.

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = oculta con el comando de solstone

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = no volverá a unirse a este grupo. no se elimina nada.

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = líneas que tu diario te atribuye

journal.window.facets.activities.window.explanation.more.than.one.source = más de una fuente

journal.window.facets.activities.window.explanation.no.activities.on.this.day = no hay actividades ese día

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = ya no está en tu diario

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = nadie en tu diario coincide con eso.

journal.window.facets.activities.window.explanation.on.your.calendar.then = en tu calendario en ese momento

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = hay actividades de otras facetas ese día.

journal.window.facets.activities.window.explanation.part.of.it.removed = se quitó una parte

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = elige una actividad para ver en qué se basa.

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = dilo como se lo contarías a alguien cercano: quién hizo qué, qué se decidió, qué sigue abierto.

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = vista como cancelada o rechazada

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = algunas de esas líneas no son parte de esta actividad.

journal.window.facets.activities.window.explanation.someone.i.don.t.know = alguien que no conozco

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = cuéntale a tu diario con tus propias palabras

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = eso cambió desde que se mostró. así está ahora.

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = no se puede elegir a esa persona. elige a alguien más, o a alguien que no conoces.

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = el diario agrega actividades a medida que revisa lo que has compartido.

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = no puedes indicar quién dijo estas líneas. sí puedes contarle a tu diario qué pasó.

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = estas líneas han cambiado desde que se mostraron. vuelve atrás y ábrelas de nuevo.

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = esto era una grabación o un video en reproducción

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = marca primero las líneas que quieres corregir.

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = volvió a mostrarse con el comando de solstone

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = volver a mostrar el día en la vista del cuerpo

journal.window.facets.activities.window.explanation.what.it.s.based.on = en qué se basa

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = ¿quién dijo las líneas que marcaste?

journal.window.facets.activities.window.explanation.yes.it.was.playing = sí, estaba en reproducción

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = ocultaste los datos del cuerpo de este día

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = dijiste que esto era una grabación o un video en reproducción

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = le contaste a tu diario qué pasó

journal.window.facets.activities.window.explanation.your.account.of.it = tu relato de lo ocurrido

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = no se pueden leer tus respuestas anteriores sobre quién habló aquí, así que esta no se guardó.

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = tu diario todavía no sabe qué persona eres, así que no puede marcar las líneas como tuyas.

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = tu diario va a reconsiderarlo como algo que viste o escuchaste, sin que nadie más participe.

journal.window.facets.awareness.response.error.detail.kind.is.required = kind es obligatorio

journal.window.facets.awareness.response.error.detail.no.request.body = no hay cuerpo de la solicitud

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = el cuerpo de la solicitud debe ser un objeto { $slot1 }

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = falta un campo obligatorio.

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = no se pudo leer esa solicitud { $slot1 }.

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = no se pudo encontrar esa parte de tu diario.

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = esa solicitud no terminó.

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = esa solicitud no tenía datos.

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = La operación de awareness está en curso.

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = no se pudo leer tu configuración.

journal.window.facets.awareness.response.imports.busy.detail = hay importaciones en curso. vuelve a intentarlo

journal.window.facets.awareness.response.one.import.answer = indica solo una de estas opciones: { $slot1 }

journal.window.facets.curation.button.label.try.again = reintentar

journal.window.facets.curation.disclosure.label.source.evidence = evidencia de la fuente

journal.window.facets.curation.disclosure.label.technical.details = detalles técnicos

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = esta es una etiqueta de hablante, no un nombre

journal.window.facets.curation.response.batch.candidate.identity.missing = a la candidata le falta facet, source_slug o target_slug

journal.window.facets.curation.response.candidate.absent = no se encontró la candidata

journal.window.facets.curation.response.candidate.accept.status = no se puede aceptar la candidata con estado{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.dismiss.status = no se puede descartar la candidata con estado{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.kept.name.missing = "{ $name }" ya se fusionó con "{ $kept }" sin conservar su nombre. en entidades, agrega "{ $name }" a los nombres alternativos de "{ $kept }" y vuelve a aceptar.

journal.window.facets.curation.response.candidate.preview.status = no se puede previsualizar la candidata con estado{ $slot1 }{ $status }

journal.window.facets.curation.response.copy.action.failed = eso no se completó. vuelve a intentarlo.

journal.window.facets.curation.response.copy.ambiguity.body = ¿cuál coincide con "{ $slot1 }"?

journal.window.facets.curation.response.copy.ambiguity.choose.action = elegir { $slot1 }

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = ninguna de estas

journal.window.facets.curation.response.copy.ambiguity.origin.label = detectado en

journal.window.facets.curation.response.copy.empty.state = no hay nada que revisar ahora.

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = dejar todos por separado

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = fusionar todo

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = dejar la selección por separado

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = estos pares se van a dejar por separado:

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = se dejaron { $slot1 } de { $slot2 } por separado.

journal.window.facets.curation.response.copy.entity.batch.failed.note = todavía quedan { $slot1 } por revisar abajo.

journal.window.facets.curation.response.copy.entity.batch.merge.action = fusionar la selección

journal.window.facets.curation.response.copy.entity.batch.merge.lead = estos pares se van a fusionar. las fusiones no se pueden deshacer:

journal.window.facets.curation.response.copy.entity.batch.merge.summary = se fusionaron { $slot1 } de { $slot2 }.

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" y "{ $slot2 }" parecen la misma entidad. ¿fusionarlas?

journal.window.facets.curation.response.copy.entity.cancel.action = cancelar

journal.window.facets.curation.response.copy.entity.confirm.action = confirmar fusión

journal.window.facets.curation.response.copy.entity.dismiss.action = dejar por separado

journal.window.facets.curation.response.copy.entity.done.for.now.action = listo por ahora

journal.window.facets.curation.response.copy.entity.facets.label = (en { $slot1 })

journal.window.facets.curation.response.copy.entity.group.lede = estos { $slot1 } pares se parecen. fusionarlos evita que se mezclen tus nombres.

journal.window.facets.curation.response.copy.entity.merge.action = fusionar

journal.window.facets.curation.response.copy.entity.preview.empty = esta fusión no necesita cambios en el diario.

journal.window.facets.curation.response.copy.entity.preview.errors = algunas actualizaciones de segmentos pueden necesitar atención.

journal.window.facets.curation.response.copy.entity.preview.lead = antes de fusionar, esto es lo que va a cambiar. una fusión no se puede deshacer.

journal.window.facets.curation.response.copy.entity.progress.label = se revisaron { $slot1 } · quedan { $slot2 }

journal.window.facets.curation.response.copy.entity.select.all.action = seleccionar todo

journal.window.facets.curation.response.copy.entity.show.rest.action = mostrar el resto ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = la actividad del diario no encaja bien con tus facetas. ¿crear la faceta "{ $slot1 }"?

journal.window.facets.curation.response.copy.facet.create.action = crear faceta

journal.window.facets.curation.response.copy.facet.dismiss.action = no volver a sugerir

journal.window.facets.curation.response.copy.heading = sugerencias

journal.window.facets.curation.response.copy.preview.activities = registros de actividad modificados

journal.window.facets.curation.response.copy.preview.akas.label = alias agregados

journal.window.facets.curation.response.copy.preview.emails.label = direcciones de correo electrónico agregadas

journal.window.facets.curation.response.copy.preview.facets.label = enlaces de facetas

journal.window.facets.curation.response.copy.preview.labels = etiquetas de hablante modificadas

journal.window.facets.curation.response.copy.preview.notes.source = notas del nombre que se incorpora

journal.window.facets.curation.response.copy.preview.observations.label = notas movidas

journal.window.facets.curation.response.copy.preview.partial = la fusión también une enlaces de facetas y fotos.

journal.window.facets.curation.response.copy.preview.segments.label = etiquetas de hablante actualizadas

journal.window.facets.curation.response.copy.preview.voiceprints.label = muestras de voz movidas

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = devolver a revisión

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }" y "{ $slot2 }" pueden ser el mismo hablante. ¿los fusionas?

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = dos voces en tu diario suenan parecido. ¿las combinas?

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = dejar por separado

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = intervalos

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = combinar voces

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = coseno

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = voz 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = voz 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = dejar por separado

journal.window.facets.curation.response.copy.speaker.merge.action = revisar fusión

journal.window.facets.curation.response.entity.busy.detail = se están procesando las fusiones sugeridas. vuelve a intentarlo

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = la clave no coincide con { $slot1 }

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = la clave no coincide con { $slot1 }

journal.window.facets.curation.response.error.message.a.required.field.is.missing = falta un campo obligatorio.

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = no se pudo completar esa operación de entidad.

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = no se puede paginar esa lista en curation.

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = La operación de entidad está en curso.

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = no se pudo leer tu configuración.

journal.window.facets.curation.response.pair.already.confirmed = no se pueden fusionar dos candidatas confirmadas

journal.window.facets.curation.response.pair.already.merged = el par de candidatas ya está fusionado

journal.window.facets.curation.response.pair.anchor.absent = no se encontró el ancla de la candidata

journal.window.facets.curation.response.pair.below.threshold = el par de candidatas está bajo el umbral de revisión

journal.window.facets.curation.response.pair.rejected = no se puede fusionar una candidata rechazada

journal.window.facets.curation.response.speaker.busy.detail = se están procesando las sugerencias de hablantes. vuelve a intentarlo

journal.window.facets.curation.status.text.restore.to.review = devolver a revisión

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = hay otro cambio en curso. vuelve a intentarlo en un momento.

journal.window.facets.curation.suggestion.display.text.automatic.review = revisión automática

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = no se pudo aplicar esa elección. actualiza las sugerencias y vuelve a intentarlo.

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = no se pudo guardar ese cambio. vuelve a intentarlo.

journal.window.facets.curation.suggestion.display.text.facet.suggestions = sugerencias de facetas

journal.window.facets.curation.suggestion.display.text.names.to.clarify = nombres por aclarar

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = posibles voces duplicadas

journal.window.facets.curation.suggestion.display.text.show.more = mostrar más

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = esta sugerencia o una de sus coincidencias ya no está disponible. actualiza las sugerencias.

journal.window.facets.curation.suggestions.accept = aceptar

journal.window.facets.curation.suggestions.cancel = cancelar

journal.window.facets.curation.suggestions.dismiss = descartar

journal.window.facets.curation.suggestions.earlier.accepted = lo aceptaste

journal.window.facets.curation.suggestions.earlier.agent = un agente anterior

journal.window.facets.curation.suggestions.earlier.dismissed = lo descartaste

journal.window.facets.curation.suggestions.earlier.in.duplicates = en posibles duplicados

journal.window.facets.curation.suggestions.earlier.not.accepted = sin aceptar

journal.window.facets.curation.suggestions.earlier.stale = ya cambió

journal.window.facets.curation.suggestions.edit = editar

journal.window.facets.curation.suggestions.edit.name.label = nombre

journal.window.facets.curation.suggestions.group = de tus agentes

journal.window.facets.curation.suggestions.keep.name = nombre que se usará

journal.window.facets.curation.suggestions.kind.name = un nombre

journal.window.facets.curation.suggestions.kind.same.person = la misma persona

journal.window.facets.curation.suggestions.kind.what.happened = qué pasó en realidad

journal.window.facets.curation.suggestions.kind.who.said.it = quién lo dijo

journal.window.facets.curation.suggestions.now = tu diario dice

journal.window.facets.curation.suggestions.now.people = tu diario tiene

journal.window.facets.curation.suggestions.ok = aceptar

journal.window.facets.curation.suggestions.open = abrir

journal.window.facets.curation.suggestions.open.activity = abrir la actividad

journal.window.facets.curation.suggestions.open.duplicates = abrir posibles duplicados

journal.window.facets.curation.suggestions.open.lines = abrir las líneas

journal.window.facets.curation.suggestions.retry = reintentar

journal.window.facets.curation.suggestions.show.all = mostrar todos los agentes

journal.window.facets.curation.suggestions.show.more = mostrar más

journal.window.facets.curation.suggestions.stale.chip = ya cambió

journal.window.facets.curation.suggestions.suggested = sugerido

journal.window.facets.curation.suggestions.then = si aceptas

journal.window.facets.curation.suggestions.undo = deshacer

journal.window.facets.curation.suggestions.undone.plain = deshecho.

journal.window.facets.curation.suggestions.updating = actualizando…

journal.window.facets.curation.suggestions.why = por qué

journal.window.facets.curation.text.loading.suggestions = cargando sugerencias…

journal.window.facets.curation.visible.text.cluster = grupo:

journal.window.facets.curation.visible.text.could.not.load.suggestions = no se pudieron cargar las sugerencias.

journal.window.facets.curation.visible.text.day = día:

journal.window.facets.curation.visible.text.loading.suggestions = cargando sugerencias…

journal.window.facets.curation.visible.text.segment = segmento:

journal.window.facets.curation.visible.text.source = fuente:

journal.window.facets.curation.visible.text.stream = flujo:

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = se eligió automáticamente una opción con una escritura similar

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = no se pudo aceptar eso, así que nada cambió. vuelve a intentarlo en un momento.

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = no se pudo cargar lo que sugirieron tus agentes.

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = no se pudo deshacer porque después hiciste otro cambio. tu cambio se conserva.

journal.window.facets.curation.window.explanation.earlier.from.your.agents = lo anterior de tus agentes

journal.window.facets.curation.window.explanation.merge.them.into.one.person = fusionarlas en una sola persona

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = posibles nombres de hablante duplicados

journal.window.facets.curation.window.explanation.saved.for.some.activities = se guardó para algunas actividades

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = eso no se completó. vuelve a intentarlo.

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = los nombres tienen poco en común

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = la entidad sugerida ya no está aquí

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = ninguna de las entidades sugeridas aquí está guardada como persona. si alguna es una persona, cambia su tipo a persona en la vista de entidades.

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = esto no se puede aceptar ahora mismo.

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = esto era una grabación o un video en reproducción

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = deshecho, pero tu diario no pudo confirmar que va a volver a pensar en esto.

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = deshecho. tu diario va a volver a pensar en esto sin ese cambio.

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = lo que aceptas se guarda como tu propio relato.

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = lo aceptaste y luego lo deshiciste

journal.window.facets.curation.window.explanation.you.kept.them.separate = los dejaste por separado

journal.window.facets.curation.window.explanation.your.account.of.it = tu relato de esto

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = tu diario no respondió y puede que esto ya se haya hecho. si reintentas, no se hará dos veces.

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = tu diario no respondió y puede que esto ya se haya aceptado. si reintentas, no se aceptará dos veces.

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = tu diario va a reconsiderarlo como algo que viste o escuchaste, sin que nadie más participe.

journal.window.map.accessible.name.edit.this.place = editar este lugar

journal.window.map.accessible.name.location.accuracy = precisión de ubicación

journal.window.map.accessible.name.map = mapa

journal.window.map.accessible.name.map.of.the.records.listed.here = mapa de los registros de esta lista, con localidades y fronteras

journal.window.map.accessible.name.more.of.your.location = más de tu historial de ubicaciones

journal.window.map.accessible.name.other.weeks.and.this.month = otras semanas y este mes

journal.window.map.accessible.name.the.day.in.order = el día, en orden

journal.window.map.accessible.name.the.stops.across.the.day.shown = las paradas a lo largo del día, mostradas en la lista de abajo

journal.window.map.accessible.name.visits.and.stays.across.the.day = visitas y estancias a lo largo del día

journal.window.map.accessible.name.zoom = zoom

journal.window.map.accessible.name.zoom.in = acercar

journal.window.map.accessible.name.zoom.out = alejar

journal.window.map.accuracy.download.explanation = pesa{ $slot1 }{ $size }{ $slot2 }y viene de { $slot3 }. es la misma descarga para todos, así que descargarla no revela dónde has estado. los nombres se buscan en tu computadora.

journal.window.map.accuracy.download.progress = descargando precisión de ubicación:{ $slot1 }{ $received }{ $slot2 }de{ $slot3 }{ $total }. puedes seguir usando tu diario mientras se descarga.

journal.window.map.accuracy.explanation.names = tu teléfono reporta la visita. se usa el nombre de los lugares en su margen de error: "cerca de { $slot1 }".

journal.window.map.accuracy.explanation.outlines = una visita reportada por tu teléfono toma el nombre del edificio, parque o campus donde ocurrió y el de los lugares en su margen de error: "en { $slot1 }", "cerca de { $slot2 }".

journal.window.map.accuracy.status.verification.unavailable = no se pudieron verificar los paquetes de precisión instalados

journal.window.map.area.label.at.place = en{ $slot1 }{ $name }

journal.window.map.area.label.inside = dentro de{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = dentro de{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = cerca de{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = cerca de{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = un lugar sin una localidad nombrada cerca

journal.window.map.button.label.clear = limpiar

journal.window.map.button.label.download.again = descargar de nuevo

journal.window.map.button.label.fit = ajustar

journal.window.map.button.label.remove.location.accuracy = quitar la precisión de ubicación

journal.window.map.button.label.save = guardar

journal.window.map.button.label.show.on.the.map = mostrar en el mapa

journal.window.map.button.label.update = actualizar

journal.window.map.calendar.group.accessible.name = días de{ $slot1 }{ $month }. usa las teclas de flecha para moverte entre los días.

journal.window.map.calendar.location.kept = ubicación guardada

journal.window.map.calendar.location.none = sin ubicación guardada

journal.window.map.calendar.stops.elsewhere = paradas en otra parte

journal.window.map.calendar.stops.here = paradas aquí

journal.window.map.calendar.stops.none = sin paradas

journal.window.map.date.long = { $weekday },{ $slot1 }{ $day }{ $slot2 }de { $month }

journal.window.map.date.short = { $day } de{ $slot1 }{ $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday },{ $slot1 }{ $date }

journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }a{ $slot2 }{ $last }

journal.window.map.device.android.phone = teléfono { $slot1 }

journal.window.map.device.android.tablet = tableta { $slot1 }

journal.window.map.device.from = de{ $slot1 }{ $device }

journal.window.map.device.phone = teléfono

journal.window.map.device.possessive = tu{ $slot1 }{ $device }

journal.window.map.device.possessive.named = tu{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.tablet = tableta

journal.window.map.disclosure.label.how.places.are.worked.out = cómo se identifican los lugares

journal.window.map.disclosure.label.how.the.month.is.drawn = cómo se dibuja el mes

journal.window.map.disclosure.label.how.this.is.drawn = cómo se dibuja esto

journal.window.map.disclosure.label.licences = licencias

journal.window.map.disclosure.label.why.these.words = por qué estas palabras

journal.window.map.entry.precision.approximate = aproximada

journal.window.map.entry.reported.visit = una visita que{ $slot1 }{ $device }{ $slot2 }reportó

journal.window.map.entry.time.arrival = llegada:{ $slot1 }{ $time }

journal.window.map.entry.time.departure = salida:{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = no se conoce la llegada

journal.window.map.entry.time.missing.departure = sin salida reportada

journal.window.map.field.label.call.it = nombre para este lugar

journal.window.map.field.label.hide.this.place = ocultar este lugar

journal.window.map.field.label.name = nombre

journal.window.map.heading.couldn.t.open.this.day.s = no se pudo abrir la ubicación de este día.

journal.window.map.heading.no.location.in.your.journal.yet = todavía no hay ubicación en tu diario

journal.window.map.heading.no.location.kept.for.this.day = sin ubicación guardada para este día

journal.window.map.label.about.distance = alrededor de { $distance }

journal.window.map.leaflet.zoom.in = Acercar

journal.window.map.leaflet.zoom.out = Alejar

journal.window.map.link.label.next.month = mes siguiente

journal.window.map.link.label.open.in.transcripts = abrir en recuerdos

journal.window.map.link.label.open.the.day = abrir el día

journal.window.map.link.label.place = lugar

journal.window.map.link.label.places = lugares

journal.window.map.link.label.previous.month = mes anterior

journal.window.map.link.label.the.day = el día

journal.window.map.link.label.the.week.after = la semana siguiente

journal.window.map.link.label.the.week.before = la semana anterior

journal.window.map.link.label.this.month = este mes

journal.window.map.link.label.this.week = esta semana

journal.window.map.month.area.around = alrededor de{ $slot1 }{ $name }

journal.window.map.month.day.location.none = tu diario no tiene datos de ubicación del{ $slot1 }{ $date }. la ubicación pudo estar en pausa o desactivada, o el teléfono pudo no conectarse con tu diario. tu diario no sabe la causa.

journal.window.map.month.days.show.fewer = mostrar menos días

journal.window.map.month.explanation.midnight = solo cuenta el tiempo de{ $slot1 }{ $month }.{ $slot2 }una visita que comenzó el{ $slot3 }{ $day } de{ $slot4 }{ $previous }{ $slot5 }cuenta desde medianoche.

journal.window.map.month.heading = { $month } de{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = se muestran todas las áreas

journal.window.map.month.live.choice.none = nada elegido

journal.window.map.month.live.fit = mapa ajustado

journal.window.map.month.live.showing.choice = mostrando{ $slot1 }{ $name }

journal.window.map.month.map.nothing.drawn = aquí no hay nada dibujado

journal.window.map.month.strip.visits.and.stays = las barras rellenas muestran paradas reportadas. las barras con contorno muestran estancias que dedujo tu diario.

journal.window.map.month.time.all.day = todo el día

journal.window.map.month.time.from = desde{ $slot1 }{ $time }

journal.window.map.month.time.until = hasta{ $slot1 }{ $time }

journal.window.map.months.label.april = abril

journal.window.map.months.label.august = agosto

journal.window.map.months.label.december = diciembre

journal.window.map.months.label.february = febrero

journal.window.map.months.label.january = enero

journal.window.map.months.label.july = julio

journal.window.map.months.label.june = junio

journal.window.map.months.label.march = marzo

journal.window.map.months.label.may = mayo

journal.window.map.months.label.november = noviembre

journal.window.map.months.label.october = octubre

journal.window.map.months.label.september = septiembre

journal.window.map.option.label.home = casa

journal.window.map.option.label.nothing = nada

journal.window.map.option.label.work = trabajo

journal.window.map.place.named.link = un lugar que nombraste "{ $name }"

journal.window.map.place.named.reason = nombraste este lugar "{ $name }".

journal.window.map.response.accuracy.busy = la precisión de ubicación ya se está descargando.

journal.window.map.response.accuracy.busy.detail = Hay una descarga en curso

journal.window.map.response.accuracy.download.failed = no se pudo descargar la precisión de ubicación.

journal.window.map.response.accuracy.not.offered = esta versión de tu diario no tiene descarga de precisión de ubicación.

journal.window.map.response.accuracy.not.offered.detail = No se ofrece nada

journal.window.map.response.accuracy.remove.failed = no se pudo quitar la precisión de ubicación.

journal.window.map.response.area.unavailable = no se pudieron leer los nombres de lugares que vienen con tu diario.

journal.window.map.response.day.invalid = no se pudo usar ese día.

journal.window.map.response.day.invalid.detail = No se encontró el día

journal.window.map.response.edit.alias = { $slot1 } debe ser { $slot2 }, { $slot3 } o { $slot4 }

journal.window.map.response.edit.body = El cuerpo debe ser un objeto { $slot1 }

journal.window.map.response.edit.failed = no se pudo guardar ese cambio.

journal.window.map.response.edit.hidden = { $slot1 } debe ser { $slot2 } o { $slot3 }

journal.window.map.response.edit.invalid = no se pudo usar ese cambio.

journal.window.map.response.edit.name = { $slot1 } debe ser una cadena o { $slot2 }

journal.window.map.response.month.invalid = no se pudo usar ese mes.

journal.window.map.response.month.invalid.detail = El mes debe ser { $slot1 }

journal.window.map.response.place.unknown = ese lugar no está en tu diario.

journal.window.map.response.place.unknown.detail = Lugar no encontrado

journal.window.map.section.heading.areas.this.month = áreas de este mes

journal.window.map.section.heading.day.by.day = día a día

journal.window.map.section.heading.deleting.any.of.this = eliminar parte de estos datos

journal.window.map.section.heading.edit.this.place = editar este lugar

journal.window.map.section.heading.location.accuracy = precisión de ubicación

journal.window.map.section.heading.the.day.in.order = el día, en orden

journal.window.map.section.heading.the.map = el mapa

journal.window.map.section.heading.the.month.at.a.glance = el mes de un vistazo

journal.window.map.section.heading.visits.and.stays.here = visitas y estancias aquí

journal.window.map.status.text.couldn.t.open.this.month.s = no se pudo abrir la ubicación de este mes.

journal.window.map.text.loading = cargando…

journal.window.map.text.loading.this.day.s.location = cargando la ubicación de este día…

journal.window.map.text.loading.your.journal.s.location = cargando la ubicación de tu diario…

journal.window.map.visible.text.a.hidden.place.is.off.the = un lugar oculto no aparece en el mapa. tu diario lo omite cuando describe dónde estuviste cada día: en la búsqueda, para los agentes conectados y en las actividades. también lo omite en los nuevos resúmenes diarios.

journal.window.map.visible.text.a.place.is.a.spot.your = un lugar reúne visitas reportadas por tu teléfono o estancias en dos fechas distintas, lo bastante cerca para ser un solo punto. la ubicación aproximada nunca genera un lugar.

journal.window.map.visible.text.a.place.lasts.as.long.as = un lugar dura mientras exista un segmento del que proviene. si eliminas esos segmentos en la vista recuerdos, también se eliminan el lugar y su nombre.

journal.window.map.visible.text.a.place.starts.from.visits.within = un lugar empieza a partir de visitas o estancias en dos o más fechas, todas dentro de { $near } entre sí y a más de { $apart } de cualquier otro lugar. las posteriores dentro de { $near } de él se le unen. una estancia o visita con un margen de error de más de { $near } nunca forma uno ni se une a uno.

journal.window.map.visible.text.a.place.you.hid.isn.t = un lugar que ocultaste no aparece en el mapa. sus visitas siguen en la lista de cada día.

journal.window.map.visible.text.a.stay.is.worked.out.within = una estancia se deduce de lecturas precisas, separadas por no más de cinco minutos, dentro de { $distance } de la primera por al menos cinco minutos. las lecturas aproximadas nunca forman una estancia. el inicio y el fin son la primera y la última hora de lectura.

journal.window.map.visible.text.a.stop.at.one.of.your.places = una parada en uno de tus lugares se dibuja donde está el lugar, así que un lugar nunca se divide entre dos áreas. una parada cuyo margen de error no se reportó, o es de más de { $margin }, no se dibuja, y tampoco el tiempo entre paradas.

journal.window.map.visible.text.also.in.this.area = también en esta área

journal.window.map.visible.text.checking.location.accuracy.before.using.it = revisando la precisión de ubicación antes de usarla. puedes seguir usando tu diario.

journal.window.map.visible.text.days.here = días aquí

journal.window.map.visible.text.days.with.a.stop = días con una parada

journal.window.map.visible.text.each.area.is.about.across = cada área mide alrededor de { $distance } de ancho. incluye las paradas reportadas y cualquier estancia que dedujo tu diario.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = cada registro de arriba se abre en la vista recuerdos, donde eliminas sus segmentos como cualquier otro. un segmento eliminado sale de la vista mapa y de la búsqueda.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = las barras rellenas muestran paradas reportadas. las de contorno muestran estancias que dedujo tu diario. elige un día para ver sus lecturas.

journal.window.map.visible.text.for.readings.the.times.are.the = en las lecturas, las horas indican cuándo se tomaron la primera y la última lectura de la fila. no indican cuánto tiempo estuviste en un lugar.

journal.window.map.visible.text.hidden = oculto

journal.window.map.visible.text.hours.are.shown.for.one.area = las horas se muestran para un área a la vez, y solo para el tiempo con ambos extremos conocidos. no se suman entre áreas, porque dos reportes pueden ubicar la misma hora en dos áreas.

journal.window.map.visible.text.hours.with.both.ends.known = horas con inicio y fin conocidos

journal.window.map.visible.text.location.accuracy.is.on = la precisión de ubicación está activada.

journal.window.map.visible.text.location.accuracy.is.unavailable = la precisión de ubicación no está disponible.

journal.window.map.visible.text.location.may.have.been.paused.or = la ubicación pudo estar en pausa o desactivada, o puede que el teléfono no se haya conectado con tu diario. tu diario no sabe la causa.

journal.window.map.visible.text.location.was.kept.this.day.but = la ubicación se guardó este día, pero no hay paradas.

journal.window.map.visible.text.named.features.only.streets.not.shown = solo elementos con nombre. las calles no se muestran.

journal.window.map.visible.text.nights = noches

journal.window.map.visible.text.no.location.kept.for.this.day = sin ubicación guardada para este día.

journal.window.map.visible.text.no.location.kept.for.this.month = sin ubicación guardada para este mes.

journal.window.map.visible.text.no.places.yet = todavía no hay lugares.

journal.window.map.visible.text.no.stops.to.draw.this.month = no hay paradas para mostrar este mes.

journal.window.map.visible.text.not.drawn.here = no se dibuja aquí:

journal.window.map.visible.text.nothing.drawn.here = · aquí no hay nada dibujado

journal.window.map.visible.text.on.the.map.a.run.of = en el mapa, una serie de lecturas precisas aparece como un punto en la lectura intermedia. así, el día no parece una ruta. la lista cuenta todas las lecturas.

journal.window.map.visible.text.saved = se guardó.

journal.window.map.visible.text.shades.run.from.day.lightest.through = los cinco sombreados muestran cuántos días hiciste una parada aquí. los rangos son 1 día, 2 a 3 días, 4 a 7 días, 8 a 14 días y 15 días o más.

journal.window.map.visible.text.show.fewer = mostrar menos

journal.window.map.visible.text.stops = paradas

journal.window.map.visible.text.stops.in.order = paradas, en orden

journal.window.map.visible.text.that.change.couldn.t.be.saved = no se pudo guardar ese cambio.

journal.window.map.visible.text.the.shade.counts.days.not.hours = el sombreado indica días, no horas. cada día cuenta una vez por área, sin importar cuántos reportes haya. una visita cuenta ese día aunque falte su hora de llegada o salida.

journal.window.map.visible.text.the.stops.your.journal.holds.for = las paradas que tu diario guarda de este mes. cada área se sombrea según cuántos días tienen una parada en ella.

journal.window.map.visible.text.there.s.no.street.map.a = no hay un mapa de calles. un mapa de calles se carga por partes desde un servicio de mapas, y pedir la parte correcta le dice a ese servicio dónde estuviste.

journal.window.map.visible.text.there.s.no.street.map.the = no hay un mapa de calles. los nombres son los que vinieron con tu diario o los que descargaste, y no se le pide nada a ningún servicio de mapas.

journal.window.map.visible.text.to.remove.a.visit.or.stay = para quitar una visita o estancia, abre su día y elimina sus entradas en la vista recuerdos. un lugar se conserva mientras exista una visita o estancia en él.

journal.window.map.visible.text.what.you.call.a.place.a = el nombre que le das a un lugar, incluso casa o trabajo, se usa en la búsqueda y en el razonamiento de tu diario. puede leerlo un agente con acceso a las transcripciones de todo tu diario.

journal.window.map.visible.text.where = dónde

journal.window.map.visible.text.where.starts.around.the.area.within = "dónde" parte del área con más días e incluye todas las paradas a { $distance } o menos. una serie de días con una parada más lejos forma un viaje, que lleva sus fechas como nombre.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = con precisión de ubicación, una visita puede decir "cerca de" los lugares dentro del margen de error de tu teléfono. cada registro explica por qué lleva esa descripción.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = con precisión de ubicación, una visita dice "en" un lugar si todo el margen de error del teléfono queda en su contorno. dice "cerca de" los lugares en ese margen. "dentro de" indica que todo el margen cabe en un contorno mayor, un barrio o una localidad. cada registro explica su descripción.

journal.window.map.visible.text.without.it.a.visit.is.named = sin esa precisión, la visita lleva el nombre de la localidad cercana.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = sin precisión de ubicación, cada lectura lleva el nombre de la localidad que mejor representa su área. quizá no sea donde estuviste. por eso aparece "cerca de".

journal.window.map.visible.text.you.can.name.a.place.hiding.within = puedes darle nombre a un lugar, llamarlo casa o trabajo, u ocultarlo. al ocultarlo, no aparecen en el mapa el lugar ni lo que está a { $distance } o menos. tu diario lo omite al describir dónde estuviste cada día. la lista del día lo sigue mostrando.

journal.window.map.visible.text.your.journal.couldn.t.read.the = tu diario no pudo leer la ubicación guardada de este día.

journal.window.map.visible.text.your.journal.draws.this.from.the = tu diario dibuja esto a partir de las lecturas que le envió tu teléfono, y de los nombres que vinieron con tu diario o que descargaste. no se le pide nada a ningún servicio de mapas.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = tu teléfono a menudo reporta primero una llegada y después la visita completa. los dos reportes corresponden a una sola visita.

journal.window.map.week.heading = la semana del{ $slot1 }{ $date }

journal.window.map.window.explanation.a.place.in.your.journal = un lugar en tu diario

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = un segmento que tu diario no pudo leer

journal.window.map.window.explanation.a.stay.your.journal.worked.out = una estancia que calculó tu diario

journal.window.map.window.explanation.a.visit.your.device.reported = una visita de la que informó tu dispositivo

journal.window.map.window.explanation.a.visit.your.phone.reported = una visita que reportó tu teléfono

journal.window.map.window.explanation.approximate.location.each.reading.is.only = ubicación aproximada: cada lectura tiene un margen de unos kilómetros. basta para identificar la localidad, pero no el edificio.

journal.window.map.window.explanation.approximate.location.miles = ubicación aproximada: cada lectura tiene un margen de un par de millas. basta para identificar la localidad, pero no el edificio.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = elige un día en el calendario.

journal.window.map.window.explanation.choose.an.area.on.the.map = elige un área en el mapa o en la lista, o un día en el calendario.

journal.window.map.window.explanation.each.bar.is.a.visit.your = cada barra muestra una parada reportada.

journal.window.map.window.explanation.from.a.checkin = de un check-in

journal.window.map.window.explanation.from.a.photo = de una foto
journal.window.map.window.explanation.hidden.from.the.map = oculto del mapa

journal.window.map.window.explanation.in.the.chosen.area = en el área elegida

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = no se pudo descargar la precisión de ubicación. vuelve a intentarlo en un rato.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = no se pudo guardar la precisión de ubicación en la carpeta de tu diario.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = no pasó la revisión del archivo de precisión de ubicación. descárgalo de nuevo antes de usarlo.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = la ubicación viene de la app de solstone en tu teléfono, una vez que la activas ahí. lo que recibe entra en tu diario y aparece aquí, día a día.

journal.window.map.window.explanation.location.couldn.t.be.read = no se pudo leer la ubicación

journal.window.map.window.explanation.map.fitted.to.these.areas = mapa ajustado a estas áreas

journal.window.map.window.explanation.margin.of.error.over.or = margen de error de más de { $margin } o sin reportar

journal.window.map.window.explanation.no.named.town.nearby = no hay una localidad con nombre cerca

journal.window.map.window.explanation.open.it.in.transcripts.to.see = ábrelo en la vista recuerdos para verlo o eliminarlo

journal.window.map.window.explanation.the.area.with.the.most.days = el área con más días

journal.window.map.window.explanation.this.trip.s.busiest.area = el área con más días de este viaje

journal.window.map.window.explanation.this.version.of.your.journal.has = esta versión de tu diario no tiene descarga de precisión de ubicación.

journal.window.map.window.explanation.tied.for.the.most.days = empate con la mayor cantidad de días

journal.window.map.window.explanation.where.two.reports.cover.the.same = si dos reportes abarcan el mismo intervalo, ese tiempo se suma una sola vez.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = tu diario no pudo leer parte de la ubicación de este día.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = tu reloj solo da una ubicación aproximada, así que sus lecturas nombran la localidad, no el edificio.

journal.window.location.day.area.unnamed = sin una localidad identificada cerca ({ $area })

journal.window.location.day.empty = se guardaron datos de ubicación, pero no se pudo asignar un nombre a ninguna lectura.

journal.window.location.day.heading = ubicación el { $date }

journal.window.location.day.instant = a las { $time }

journal.window.location.day.moment = { $date } a las { $clock }

journal.window.location.day.nearby.list = cerca de { $leading } y de { $last }

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = en { $place }, dentro de { $inside }

journal.window.location.day.place.named = en el lugar "{ $owner_name }" (nombrado por ti); { $location }

journal.window.location.day.readings.area =
    { $quantity ->
        [one] lecturas { $area }, { $when }: { $count } lectura de { $device }.
        [many] lecturas { $area }, { $when }: { $count } lecturas de { $device }.
       *[other] lecturas { $area }, { $when }: { $count } lecturas de { $device }.
    }

journal.window.location.day.readings.area.approximate =
    { $quantity ->
        [one] lecturas { $area }, { $when }: { $count } lectura aproximada de { $device }.
        [many] lecturas { $area }, { $when }: { $count } lecturas aproximadas de { $device }.
       *[other] lecturas { $area }, { $when }: { $count } lecturas aproximadas de { $device }.
    }

journal.window.location.day.readings.unlocated =
    { $quantity ->
        [one] lecturas, { $when }: { $count } lectura de { $device }.
        [many] lecturas, { $when }: { $count } lecturas de { $device }.
       *[other] lecturas, { $when }: { $count } lecturas de { $device }.
    }

journal.window.location.day.readings.unlocated.approximate =
    { $quantity ->
        [one] lecturas, { $when }: { $count } lectura aproximada de { $device }.
        [many] lecturas, { $when }: { $count } lecturas aproximadas de { $device }.
       *[other] lecturas, { $when }: { $count } lecturas aproximadas de { $device }.
    }

journal.window.location.day.stay = una estancia que tu diario calculó a partir de { $count } lecturas de { $device } { $location }: primera lectura { $first }, última { $last }.

journal.window.location.day.visit = una visita que { $device } reportó { $location }: { $arrival }, { $departure }.

journal.window.entities.merge.evidence.meeting.photos = las fotos de reuniones sugieren que podría tratarse de la misma persona.

journal.window.entities.copy.conn.index.status.action = revisar el estado del diario →

journal.window.entities.merge.evidence.same.email = ambos tienen la misma dirección de correo electrónico

journal.window.entities.merge.evidence.shared.alias = ambos se conocen por el mismo nombre

journal.window.entities.merge.evidence.name.variant = los dos nombres son parecidos

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } se fusiona en { $target_name } · "{ $source_name }" se conserva como otro nombre

journal.window.entities.detail.last.spoke.or.met.date = última conversación o encuentro: { $day }

journal.window.entities.detail.last.message.date = último mensaje: { $day }

journal.window.facets.activities.calendar.standalone.title = en tu calendario: { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = en tu calendario

journal.window.facets.activities.experiences.open = abrir experiencia

journal.window.facets.activities.experiences.part.of = parte de: { $experience_title }

journal.window.facets.activities.experiences.start = iniciar una experiencia a partir de esta actividad

journal.window.facets.activities.tip.body = las actividades son tramos de tiempo individuales de tus grabaciones, pantallas, notas y fotos, cada uno en una faceta. cuando una o varias forman parte de una historia más amplia, tu diario también las agrupa en experiencias.

journal.window.facets.activities.tip.dismiss = entendido

journal.window.facets.activities.tip.heading = qué son las actividades

journal.window.facets.activities.tip.schematic.activity = una actividad

journal.window.facets.activities.tip.schematic.activity.sub = bloque de tiempo dedicado a una faceta

journal.window.facets.activities.tip.schematic.experience = experiencia

journal.window.facets.activities.tip.schematic.experience.sub = se agrupan aquí cuando son destacadas

journal.window.facets.activities.tip.schematic.segments = segmentos

journal.window.facets.activities.tip.schematic.segments.sub = grabaciones, pantallas, fotos

journal.window.facets.experiences.action.add = agregar

journal.window.facets.experiences.action.back.to.list = volver a la lista

journal.window.facets.experiences.action.cancel = cancelar

journal.window.facets.experiences.action.done = listo

journal.window.facets.experiences.action.edit = editar

journal.window.facets.experiences.action.edit.activities = agregar o quitar actividades

journal.window.facets.experiences.action.hide = ocultar

journal.window.facets.experiences.action.load.more = cargar experiencias anteriores

journal.window.facets.experiences.action.new = nueva experiencia

journal.window.facets.experiences.action.open.in.activities = abrir en actividades

journal.window.facets.experiences.action.open.photo = abrir foto

journal.window.facets.experiences.action.open.transcripts = abrir en recuerdos

journal.window.facets.experiences.action.remove = quitar

journal.window.facets.experiences.action.save.changes = guardar cambios

journal.window.facets.experiences.action.show.hidden = mostrar lo oculto

journal.window.facets.experiences.action.stop.showing.hidden = dejar de mostrar lo oculto

journal.window.facets.experiences.action.undo = deshacer

journal.window.facets.experiences.action.unhide = volver a mostrar

journal.window.facets.experiences.activities.alike = algunas de estas actividades se ven iguales, así que no puedes quitarlas aquí. revisa el día para ver qué hay.

journal.window.facets.experiences.activities.cross.helper = muestra actividades cercanas de otras facetas. esta experiencia se queda en { $facet_name }.

journal.window.facets.experiences.activities.cross.toggle = incluir actividades de otras facetas

journal.window.facets.experiences.activities.heading = actividades de esta experiencia

journal.window.facets.experiences.activities.included = incluidas

journal.window.facets.experiences.activities.nearby.cross = actividades cercanas en tus facetas

journal.window.facets.experiences.activities.nearby.empty.cross = no hay otras actividades cercanas en tus facetas.

journal.window.facets.experiences.activities.nearby.empty.facet = no hay otras actividades cercanas en { $facet_name }.

journal.window.facets.experiences.activities.nearby.facet = actividades cercanas en { $facet_name }

journal.window.facets.experiences.activities.remove.note = quitar una actividad impide que tu diario vuelva a agregarla automáticamente.

journal.window.facets.experiences.detail.not.found = no se encontró esta experiencia en tu diario. puedes elegir otra de la lista.

journal.window.facets.experiences.activities.update.error = no se pudieron actualizar las actividades. no cambió nada.

journal.window.facets.experiences.create.day = día

journal.window.facets.experiences.create.error = no se pudo crear esta experiencia. no cambió nada.

journal.window.facets.experiences.create.facet = faceta

journal.window.facets.experiences.create.heading = nueva experiencia

journal.window.facets.experiences.create.no.activities = no se encontraron actividades en este día.

journal.window.facets.experiences.create.optional.placeholder = deja el campo en blanco para que tu diario lo escriba

journal.window.facets.experiences.create.pick.activities = elige las actividades que quieres agrupar

journal.window.facets.experiences.create.submit = crear experiencia

journal.window.facets.experiences.create.summary.optional = resumen (opcional)

journal.window.facets.experiences.create.title.optional = título (opcional)

journal.window.facets.experiences.create.validation.pick = elige al menos una actividad para iniciar una experiencia.

journal.window.facets.experiences.cue.edited = la editaste tú

journal.window.facets.experiences.cue.hidden = oculta

journal.window.facets.experiences.day.show.all = mostrar todos los días

journal.window.facets.experiences.detail.placeholder = elige una experiencia para leer sus momentos y las actividades que la componen.

journal.window.facets.experiences.edit.helper = los campos que edites se quedan como los escribiste mientras sus actividades sigan en esta experiencia.

journal.window.facets.experiences.edit.save.error = no se pudieron guardar tus cambios. no cambió nada.

journal.window.facets.experiences.empty.all.body = tu diario agrupa los episodios destacados cuando termina el día. también puedes agrupar tus actividades en una experiencia.

journal.window.facets.experiences.empty.all.heading = todavía no hay experiencias

journal.window.facets.experiences.empty.day.create = crear una con las actividades de este día

journal.window.facets.experiences.empty.day.heading = no hay experiencias de este día

journal.window.facets.experiences.empty.day.none.body = cuando lleguen las actividades de este día, aquí aparecerán los episodios destacados.

journal.window.facets.experiences.empty.day.none.heading = no hay experiencias ni actividades en este día

journal.window.facets.experiences.empty.day.view.activities = ver actividades

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
    [one] 1 actividad se quedó en actividades. tu diario solo convierte los episodios destacados en experiencias. también puedes crear una.
    [many] { $count } actividades se quedaron en actividades. tu diario solo convierte los episodios destacados en experiencias. también puedes crear una.
   *[other] { $count } actividades se quedaron en actividades. tu diario solo convierte los episodios destacados en experiencias. también puedes crear una.
}

journal.window.facets.experiences.empty.facet.body = puedes explorar las experiencias de otras facetas.

journal.window.facets.experiences.empty.facet.heading = no hay experiencias en { $facet_name }

journal.window.facets.experiences.empty.facet.show.all = mostrar todas las facetas

journal.window.facets.experiences.field.moments = momentos

journal.window.facets.experiences.field.summary = resumen

journal.window.facets.experiences.field.time = hora

journal.window.facets.experiences.field.time.end = hora de fin

journal.window.facets.experiences.field.title = título

journal.window.facets.experiences.field.what.happened = qué pasó

journal.window.facets.experiences.heading = experiencias

journal.window.facets.experiences.heading.moments = momentos

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
    [one] 1 oculta
    [many] { $count } ocultas
   *[other] { $count } ocultas
}

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
    [one] mostrando 1 oculta
    [many] mostrando { $count } ocultas
   *[other] mostrando { $count } ocultas
}

journal.window.facets.experiences.hide.error = no se pudo ocultar esta experiencia. no cambió nada.

journal.window.facets.experiences.hold.kept = se conserva como lo escribiste

journal.window.facets.experiences.hold.release = dejar que tu diario lo reescriba

journal.window.facets.experiences.load.error = no se pudieron cargar las experiencias. vuelve a cargar la página para intentarlo de nuevo.

journal.window.facets.experiences.loading = cargando experiencias…

journal.window.facets.experiences.loading.more = cargando experiencias anteriores…

journal.window.facets.experiences.media.photo.alt = foto de este momento

journal.window.facets.experiences.meta.moments.count = { $quantity ->
    [one] 1 momento
    [many] { $count } momentos
   *[other] { $count } momentos
}

journal.window.facets.experiences.meta.photos.count = { $quantity ->
    [one] 1 foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

journal.window.facets.experiences.meta.about = sobre { $names }

journal.window.facets.experiences.meta.with = con { $people }

journal.window.facets.experiences.moment.add = agregar un momento

journal.window.facets.experiences.moment.move.down = bajar el momento

journal.window.facets.experiences.moment.move.up = subir el momento

journal.window.facets.experiences.moment.photo.attach = adjuntar

journal.window.facets.experiences.moment.photo.attached = adjunta

journal.window.facets.experiences.moment.photos.empty = no hay fotos adjuntas a las actividades de esta experiencia.

journal.window.facets.experiences.moment.photos.label = fotos de este momento

journal.window.facets.experiences.moment.remove = quitar momento

journal.window.facets.experiences.provenance.helper = abre una actividad para ver todos sus detalles o ve directo a un segmento de transcripción.

journal.window.facets.experiences.provenance.summary = { $quantity ->
    [one] a partir de 1 actividad
    [many] a partir de { $count } actividades
   *[other] a partir de { $count } actividades
}

journal.window.facets.experiences.scope.all = todas las facetas

journal.window.facets.experiences.scope.facet = mostrando { $facet_name }

journal.window.facets.experiences.source.unknown = una fuente desconocida

journal.window.facets.experiences.tip.body = una experiencia reúne una o más actividades de una conversación, una salida o un rato de trabajo destacado. las demás se quedan en actividades, o puedes agruparlas en una experiencia por tu cuenta.

journal.window.facets.experiences.tip.dismiss = entendido

journal.window.facets.experiences.tip.heading = qué son las experiencias

journal.window.facets.experiences.tip.schematic.activities = actividades (tramos individuales en una faceta)

journal.window.facets.experiences.tip.schematic.ex1 = 5:40 p. m. · compras de supermercado

journal.window.facets.experiences.tip.schematic.ex2 = 7:15 p. m. · charla durante la cena

journal.window.facets.experiences.tip.schematic.ex3 = 7:20 p. m. · foto de la mesa

journal.window.facets.experiences.tip.schematic.exp.meta = 2 momentos · 1 foto

journal.window.facets.experiences.tip.schematic.exp.title = cena con vecinos

journal.window.facets.experiences.tip.schematic.experience = experiencia

journal.window.facets.experiences.unhide.error = no se pudo volver a mostrar esta experiencia. no cambió nada.

journal.window.facets.experiences.updating.create = escribiendo un primer borrador con las actividades que elegiste.

journal.window.facets.experiences.updating.plain = actualizando esta experiencia a partir de sus actividades.

journal.window.facets.experiences.updating.with.holds = actualizando las partes que no editaste a partir de sus actividades. tus cambios se quedan mientras sigan ahí sus actividades.

journal.window.facets.experiences.moment.from = de { $activity }

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
    [one] ocultar su segmento
    [many] ocultar sus segmentos
   *[other] ocultar sus segmentos
}

journal.window.facets.experiences.prov.parts.show = { $quantity ->
    [one] mostrar su segmento
    [many] mostrar sus { $count } segmentos
   *[other] mostrar sus { $count } segmentos
}

journal.window.facets.experiences.action.share = compartir

journal.window.facets.experiences.cue.shared.by = compartida por { $name }

journal.window.facets.experiences.group.add = agregar personas con su identificador de Atmosphere

journal.window.facets.experiences.group.name = nombre del grupo

journal.window.facets.experiences.group.name.help = todas las personas del grupo ven este nombre.

journal.window.facets.experiences.group.roster.note = todas las personas del grupo pueden ver quién más está en él y compartir aquí sus propias experiencias.

journal.window.facets.experiences.group.submit = crear el grupo

journal.window.facets.experiences.group.title = crear un grupo

journal.window.facets.experiences.invite.back = volver a compartir { $title }

journal.window.facets.experiences.invite.body = envíalo por donde suelan comunicarse. se abre en su diario o en cualquier app que lea recuerdos compartidos.

journal.window.facets.experiences.invite.copy = copiar enlace

journal.window.facets.experiences.invite.heading = envíale este enlace a { $name }

journal.window.facets.experiences.invite.more = otras formas de abrirlo

journal.window.facets.experiences.invite.more.body = esta es la dirección del espacio. desde aquí puede abrirla cualquier diario o app que lea recuerdos compartidos.

journal.window.facets.experiences.invite.privacy = el enlace abre una página en solstone.app, pero la parte que identifica tu espacio se queda en el navegador de la otra persona. sol pbc nunca la conoce.

journal.window.facets.experiences.link.close.group = cerrar este grupo

journal.window.facets.experiences.link.close.group.body = todo lo que compartiste se quita del grupo y nadie puede volver a agregar contenido. las copias que otras personas ya tienen se quedan con ellas.

journal.window.facets.experiences.link.handle = su identificador de Atmosphere

journal.window.facets.experiences.link.handle.help = pídeselo. se parece a una dirección web.

journal.window.facets.experiences.link.handle.placeholder = por ejemplo, rosaline.verona.example

journal.window.facets.experiences.link.leave.group = salir de este grupo

journal.window.facets.experiences.link.leave.group.body = tus experiencias se quitan del grupo y dejas de recibir las de las demás personas. las copias que ya tienen se quedan con ellas.

journal.window.facets.experiences.link.notfound = no se encontró { $handle }. revisa con esa persona que esté bien escrito.

journal.window.facets.experiences.link.shareback = permitir que esa persona también comparta aquí sus experiencias

journal.window.facets.experiences.link.shareback.help = su diario o app puede agregar contenido a este espacio para que veas lo que comparte.

journal.window.facets.experiences.link.shared.list = lo que compartiste aquí

journal.window.facets.experiences.link.shared.none = todavía no hay nada.

journal.window.facets.experiences.link.title = vincular a una persona

journal.window.facets.experiences.link.unlink = desvincular a { $name }

journal.window.facets.experiences.link.unlink.body = todo lo que compartiste con { $name } se quita de tu espacio. las copias que esa persona ya tiene se quedan con ella.

journal.window.facets.experiences.member.add = agregar a una persona

journal.window.facets.experiences.member.add.help = la persona que agregues puede ver todo lo que ya se compartió aquí.

journal.window.facets.experiences.member.can.see = puede ver

journal.window.facets.experiences.member.can.share = puede ver y compartir

journal.window.facets.experiences.member.heading = en este espacio

journal.window.facets.experiences.member.remove = quitar

journal.window.facets.experiences.member.remove.body = esa persona deja de recibir las experiencias nuevas y actualizadas de este grupo. lo que ya tiene se queda con ella.

journal.window.facets.experiences.member.remove.title = ¿quitar a { $name } de { $group }?

journal.window.facets.experiences.member.you = tú

journal.window.facets.experiences.people.account = tu cuenta de Atmosphere

journal.window.facets.experiences.people.account.none = para compartir se usa tu cuenta de Atmosphere. inicia sesión desde aquí y tu diario guardará el acceso.

journal.window.facets.experiences.people.account.renew = vuelve a iniciar sesión a más tardar el { $date } para seguir compartiendo.

journal.window.facets.experiences.people.account.signed = sesión iniciada como { $handle }

journal.window.facets.experiences.people.account.signin = iniciar sesión con Atmosphere

journal.window.facets.experiences.people.account.signout = cerrar sesión

journal.window.facets.experiences.people.detail.placeholder = elige una persona o un grupo para ver qué compartes.

journal.window.facets.experiences.people.empty.groups = todavía no hay grupos.

journal.window.facets.experiences.people.empty.people = todavía no hay personas vinculadas.

journal.window.facets.experiences.people.groups = grupos

journal.window.facets.experiences.people.link.person = vincular a una persona

journal.window.facets.experiences.people.people = personas

journal.window.facets.experiences.people.row.invited = invitación del { $date }

journal.window.facets.experiences.people.start.group = crear un grupo

journal.window.facets.experiences.people.unbuilt = las personas y los grupos todavía no están disponibles en esta versión.

journal.window.facets.experiences.preview.made.from = a partir de

journal.window.facets.experiences.preview.parts = { $quantity ->
    [one] 1 segmento
    [many] { $count } segmentos
   *[other] { $count } segmentos
}

journal.window.facets.experiences.preview.with = con { $names }

journal.window.facets.experiences.receipt.copied = enlace copiado.

journal.window.facets.experiences.receipt.linked = te vinculaste con { $name }. envíale el enlace para que pueda encontrar lo que compartes.

journal.window.facets.experiences.receipt.saved = se guardó. { $name } recibe la versión nueva.

journal.window.facets.experiences.receipt.shared = se compartió con { $name }. cuando esta experiencia cambie, su copia también se actualizará.

journal.window.facets.experiences.receipt.unshared = se dejó de compartir con { $name }.

journal.window.facets.experiences.received.empty.body = cuando alguien con quien te vinculaste comparte una experiencia, aparece aquí con el nombre de quien la compartió.

journal.window.facets.experiences.received.empty.heading = todavía no compartieron nada contigo

journal.window.facets.experiences.received.footer = { $name } compartió esto. se actualiza cuando esa persona lo cambia.

journal.window.facets.experiences.received.from.group = en { $group }

journal.window.facets.experiences.received.lost = ya no estás en el espacio de { $name }. lo que ya tenías sigue aquí.

journal.window.facets.experiences.received.made.from.help = { $name } compartió cuándo ocurrieron, sin compartir lo que dicen.

journal.window.facets.experiences.received.no.reshare = las experiencias que compartieron contigo no se pueden volver a compartir desde tu diario.

journal.window.facets.experiences.received.private = queda fuera de tus propias experiencias.

journal.window.facets.experiences.received.unbuilt = las experiencias compartidas contigo todavía no están disponibles en esta versión.

journal.window.facets.experiences.scope.activities = { $quantity ->
    [one] 1 encabezado de actividad con sus horas
    [many] { $count } encabezados de actividad con sus horas
   *[other] { $count } encabezados de actividad con sus horas
}

journal.window.facets.experiences.scope.moments = { $quantity ->
    [one] 1 momento
    [many] { $count } momentos
   *[other] { $count } momentos
}

journal.window.facets.experiences.scope.people = { $quantity ->
    [one] 1 persona
    [many] { $count } personas
   *[other] { $count } personas
}

journal.window.facets.experiences.scope.photos = { $quantity ->
    [one] 1 foto
    [many] { $count } fotos
   *[other] { $count } fotos
}

journal.window.facets.experiences.scope.places = { $quantity ->
    [one] 1 lugar
    [many] { $count } lugares
   *[other] { $count } lugares
}

journal.window.facets.experiences.shared.action.another = compartir con alguien más

journal.window.facets.experiences.shared.action.change = cambiar

journal.window.facets.experiences.shared.action.unshare = dejar de compartir

journal.window.facets.experiences.shared.heading = compartida con

journal.window.facets.experiences.shared.left.out = { $quantity ->
    [one] 1 queda fuera
    [many] { $count } quedan fuera
   *[other] { $count } quedan fuera
}

journal.window.facets.experiences.shared.state.ok = al día

journal.window.facets.experiences.shared.state.signin = volver a iniciar sesión

journal.window.facets.experiences.shared.state.signin.body = inicia sesión en la cuenta de Atmosphere que usaste para este vínculo para terminar de compartir.

journal.window.facets.experiences.shared.state.updating = actualizando

journal.window.facets.experiences.shared.state.updating.body = tu diario está reescribiendo partes de esta experiencia. { $name } recibirá la versión nueva cuando termine.

journal.window.facets.experiences.shared.state.waiting = en espera de envío

journal.window.facets.experiences.shared.state.waiting.body = tus selecciones están guardadas. tu diario volverá a intentarlo.

journal.window.facets.experiences.shared.tier.full = vista general, momentos, fotos y actividades

journal.window.facets.experiences.shared.tier.moments = vista general, momentos y fotos

journal.window.facets.experiences.shared.tier.overview = solo vista general

journal.window.facets.experiences.sheet.act.goes = se comparte con { $name }

journal.window.facets.experiences.sheet.act.goes.heading = su encabezado, "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
    [one] cuándo empezó y terminó su segmento
    [many] cuándo empezó y terminó cada uno de sus { $count } segmentos
   *[other] cuándo empezó y terminó cada uno de sus { $count } segmentos
}

journal.window.facets.experiences.sheet.act.goes.times = cuándo ocurrió, { $time }

journal.window.facets.experiences.sheet.act.hide = ocultar lo que se comparte

journal.window.facets.experiences.sheet.act.show = mostrar lo que se comparte

journal.window.facets.experiences.sheet.act.stays = se queda en tu diario

journal.window.facets.experiences.sheet.action.retry = reintentar

journal.window.facets.experiences.sheet.custody = sale de tu diario hacia tu cuenta de Atmosphere, a un espacio para las personas a las que les das acceso. sol pbc nunca lo ve.

journal.window.facets.experiences.sheet.custody.hosts = los espacios no tienen cifrado de extremo a extremo. quien opera el servidor de tu cuenta de Atmosphere y quienes operan los servidores de las personas con las que compartes pueden leer lo que se guarda allí, igual que pueden leer tus publicaciones.

journal.window.facets.experiences.sheet.custody.more = cómo funciona

journal.window.facets.experiences.sheet.custody.signed = tu diario escribe el registro directamente, con tu sesión iniciada. nada pasa por sol pbc en el camino.

journal.window.facets.experiences.sheet.custody.unshare = cuando dejas de compartir, el registro se quita del espacio y las apps de las otras personas lo quitan la próxima vez que revisan. si alguien ya tiene una copia, puede quedársela.

journal.window.facets.experiences.sheet.edit.words = ¿quieres cambiar el texto? { $edit_start }edita la experiencia{ $edit_end }. los cambios llegan a todas las personas con las que la compartiste.

journal.window.facets.experiences.sheet.error.send = no se pudo confirmar si el cambio llegó a tu cuenta de Atmosphere. tus selecciones siguen aquí. vuelve a intentarlo.

journal.window.facets.experiences.sheet.group.activities = actividades

journal.window.facets.experiences.sheet.group.members = { $quantity ->
    [one] 1 persona
    [many] { $count } personas
   *[other] { $count } personas
}

journal.window.facets.experiences.sheet.group.moments = momentos

journal.window.facets.experiences.sheet.group.about = sobre

journal.window.facets.experiences.sheet.group.people = personas

journal.window.facets.experiences.sheet.group.photos = fotos

journal.window.facets.experiences.sheet.group.places = lugares

journal.window.facets.experiences.sheet.named = { $first } todavía se menciona en { $where }.

journal.window.facets.experiences.sheet.named.fix.activity = para que el nombre no aparezca en las actividades, deja fuera esa actividad.

journal.window.facets.experiences.sheet.named.fix.words = para cambiar el texto, edita la experiencia.

journal.window.facets.experiences.sheet.pane.choose = elegir

journal.window.facets.experiences.sheet.pane.preview = vista previa

journal.window.facets.experiences.sheet.photo.help = las fotos se comparten sin su ubicación ni los datos de la cámara.

journal.window.facets.experiences.sheet.place.help = se comparte el nombre, sin un punto en el mapa.

journal.window.facets.experiences.sheet.preview = lo que verá { $name }

journal.window.facets.experiences.sheet.preview.help = esto es lo que se comparte con { $name }, además de los detalles del registro de abajo, como nombres completos, horas exactas y tu zona horaria. su app decide cómo se ve.

journal.window.facets.experiences.sheet.preview.none = lo que verá la otra persona

journal.window.facets.experiences.sheet.preview.record = ver el registro

journal.window.facets.experiences.sheet.scope = se comparte con { $name }: el título, el resumen, cuándo ocurrió y { $parts }.

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
    [one] 1 queda fuera.
    [many] { $count } quedan fuera.
   *[other] { $count } quedan fuera.
}

journal.window.facets.experiences.sheet.scope.only = se comparte con { $name }: el título, el resumen y cuándo ocurrió.

journal.window.facets.experiences.sheet.signin.action = iniciar sesión con Atmosphere

journal.window.facets.experiences.sheet.signin.body = inicia sesión con una cuenta de Bluesky o una cuenta compatible de Atmosphere para compartir experiencias. tu diario inicia sesión directamente y guarda el acceso.

journal.window.facets.experiences.sheet.signin.heading = inicia sesión para compartir

journal.window.facets.experiences.sheet.submit = compartir con { $name }

journal.window.facets.experiences.sheet.submit.none = compartir

journal.window.facets.experiences.sheet.submit.update = guardar para { $name }

journal.window.facets.experiences.sheet.them = la otra parte

journal.window.facets.experiences.sheet.tier = cuánto compartir

journal.window.facets.experiences.sheet.tier.full = vista general, momentos, fotos y actividades

journal.window.facets.experiences.sheet.tier.full.help.times = agrega las actividades que la componen: el encabezado de cada una y cuándo empezó y terminó la actividad y cada uno de sus segmentos. lo que dicen se queda en tu diario.

journal.window.facets.experiences.sheet.tier.moments = vista general, momentos y fotos

journal.window.facets.experiences.sheet.tier.moments.help = agrega cada momento y las fotos que elegiste para ese momento.

journal.window.facets.experiences.sheet.tier.overview = solo vista general

journal.window.facets.experiences.sheet.tier.overview.help = el título, el resumen y cuándo ocurrió, además de las personas y los lugares que incluyas.

journal.window.facets.experiences.sheet.title = compartir esta experiencia

journal.window.facets.experiences.sheet.validation.pick = elige primero con quién compartir.

journal.window.facets.experiences.sheet.whats.in = qué incluye

journal.window.facets.experiences.sheet.whats.in.help = lo que dejes fuera seguirá fuera, incluso cuando se actualice esta experiencia.

journal.window.facets.experiences.sheet.with = con

journal.window.facets.experiences.sheet.with.already = ya compartida

journal.window.facets.experiences.sheet.with.empty = todavía no vinculaste a nadie. vincula a una persona o crea un grupo y comparte aquí con esa persona o ese grupo.

journal.window.facets.experiences.sheet.with.link = vincular a una persona

journal.window.facets.experiences.sheet.with.unbuilt = vincular personas y grupos todavía no está disponible en esta versión. de todos modos puedes elegir qué se comparte y ver una vista previa.

journal.window.facets.experiences.social.error = no se pudo conectar con tu cuenta de Atmosphere. vuelve a intentarlo en un momento.

journal.window.facets.experiences.tab.people = personas y grupos

journal.window.facets.experiences.tab.received = compartidas contigo

journal.window.facets.experiences.tab.yours = tuyas

journal.window.facets.experiences.unshare.body = se quita de tu espacio y la app de la otra persona la quita la próxima vez que revisa. si esa persona ya tiene una copia, puede quedársela.

journal.window.facets.experiences.unshare.confirm = dejar de compartir

journal.window.facets.experiences.unshare.keep = seguir compartiendo

journal.window.facets.experiences.unshare.title = ¿dejar de compartir con { $name }?

journal.window.facets.experiences.where.activity = una actividad

journal.window.facets.experiences.where.moment = un momento

journal.window.facets.experiences.where.summary = el resumen

journal.window.facets.experiences.where.title = el título

journal.window.entities.faces.from.photo.day = de una foto del { $day }

journal.window.entities.faces.photo.alt = foto de perfil tomada de una foto del { $day } que podría ser de { $entity_name }

journal.window.entities.faces.meeting.alt.photos = foto de perfil tomada de una reunión del { $day } que podría ser de { $entity_name }

journal.window.entities.faces.possible.lede.photos = estas fotos de perfil de tus reuniones o fotos podrían ser de { $entity_name }. no se usa ninguna hasta que elijas una.

journal.window.entities.copy.faces.suggested.lede.photos = tu diario eligió esta foto de perfil de tus reuniones. es solo una sugerencia hasta que la aceptes.

journal.window.entities.faces.unconfirmed.alt.photos = foto de perfil de una reunión o foto que podría ser de { $entity_name }, sin confirmar

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
    [one] 1 de estos nombres sirve de pista para colocar momentos en { $facet_name }.
    [many] { $count } de estos nombres sirven de pistas para colocar momentos en { $facet_name }.
   *[other] { $count } de estos nombres sirven de pistas para colocar momentos en { $facet_name }.
}

journal.window.entities.curation.browse.bridge.review = revisar pistas

journal.window.entities.curation.browse.bridge.shared = todavía no se usa ningún nombre de { $facet_name } como pista.

journal.window.entities.curation.browse.bridge.why = ver por qué

journal.window.entities.curation.browse.bridge.empty = todavía no hay nombres en { $facet_name }.

journal.window.entities.curation.browse.bridge.add = agregar pistas

journal.window.entities.curation.facets.subtitle = en qué parte de tu diario está { $entity_name }. si una faceta usa { $entity_name } entre sus 20 pistas principales, aparece marcada abajo.

journal.window.entities.curation.facets.clue.pill = pista para { $facet_name }

journal.window.entities.curation.facets.clues.link = lista de pistas

journal.window.entities.curation.facets.edit.context = editar contexto

journal.window.entities.curation.facets.add.context = agregar contexto

journal.window.entities.curation.facets.move = mover a…

journal.window.entities.curation.facets.keep.out = dejar fuera

journal.window.entities.curation.facets.add.trigger = + agregar a una faceta

journal.window.entities.curation.facets.context.placeholder = nota opcional sobre cómo se relaciona { $entity_name } con esta faceta

journal.window.entities.curation.facets.add.submit = agregar

journal.window.entities.curation.facets.kept.out.label = fuera de:

journal.window.entities.curation.facets.add.back = volver a agregar

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
    [one] restaura 1 nota guardada de { $facet_name }
    [many] restaura { $count } notas guardadas de { $facet_name }
   *[other] restaura { $count } notas guardadas de { $facet_name }
}

journal.window.entities.curation.facets.add.back.tip.none = vuelve a agregar { $entity_name } a { $facet_name }

journal.window.entities.curation.facets.none.active = por ahora no está en ninguna faceta.

journal.window.entities.curation.notes.filter.all = todas ({ $count })

journal.window.entities.curation.notes.add.trigger = + agregar nota

journal.window.entities.curation.notes.add.facet.label = en

journal.window.entities.curation.notes.add.placeholder = escribe una nota sobre { $entity_name } para que tu diario la recuerde

journal.window.entities.curation.notes.add.submit = guardar nota

journal.window.entities.curation.notes.menu.label = acciones de la nota

journal.window.entities.curation.notes.menu.edit = editar

journal.window.entities.curation.notes.menu.move = mover a…

journal.window.entities.curation.notes.menu.hide = ocultar nota

journal.window.entities.curation.notes.edited.tag = editada

journal.window.entities.curation.notes.edit.save = guardar

journal.window.entities.curation.notes.edit.cancel = cancelar

journal.window.entities.curation.notes.edit.helper = las actualizaciones diarias no sobrescriben una nota que editaste. si el diario vuelve a leer días anteriores, no recuperará la redacción anterior.

journal.window.entities.curation.notes.move.heading = mover esta nota a

journal.window.entities.curation.notes.move.effect = mueve esta nota a { $to_facet }. si { $entity_name } todavía no está en { $to_facet }, el nombre también se agrega ahí.

journal.window.entities.curation.notes.hide.toast = la nota se ocultó de las notas, la búsqueda y las pistas.

journal.window.entities.curation.notes.hide.undo = deshacer

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
    [one] 1 nota oculta
    [many] { $count } notas ocultas
   *[other] { $count } notas ocultas
}

journal.window.entities.curation.notes.hidden.restore = restaurar

journal.window.entities.curation.notes.error.save = no se pudo guardar la nota. vuelve a intentarlo.

journal.window.entities.curation.notes.error.move = no se pudo mover la nota. vuelve a intentarlo.

journal.window.entities.curation.notes.error.hide = no se pudo ocultar la nota. vuelve a intentarlo.

journal.window.entities.curation.notes.error.restore = no se pudo restaurar la nota. vuelve a intentarlo.

journal.window.entities.curation.lifecycle.heading = ocultar o eliminar

journal.window.entities.curation.lifecycle.hide.title = ocultar de tu diario

journal.window.entities.curation.lifecycle.hide.desc = quita la entidad { $entity_name } de todas las facetas y pistas. las notas guardadas sobre { $entity_name } y las detecciones del nombre en facetas salen de la búsqueda y los agentes conectados no pueden acceder a ellas. tu diario no volverá a agregar el nombre ni a mostrarlo en esas facetas. puedes volver a mostrar la entidad { $entity_name } cuando quieras, en la sección de ocultas.

journal.window.entities.curation.lifecycle.hide.button = ocultar

journal.window.entities.curation.lifecycle.hidden.banner = la entidad { $entity_name } está oculta. las notas guardadas sobre { $entity_name } y las detecciones del nombre en facetas quedan fuera de la búsqueda, las pistas y los agentes conectados hasta que vuelvas a mostrar la entidad { $entity_name }.

journal.window.entities.curation.lifecycle.unhide.button = volver a mostrar

journal.window.entities.curation.lifecycle.delete.title = mover a la papelera

journal.window.entities.curation.lifecycle.delete.desc = mueve { $entity_name } y las notas guardadas a la papelera, donde puedes recuperar todo hasta que se borre. si el nombre aparece en días futuros, tu diario puede volver a detectarlo. para evitarlo, usa ocultar.

journal.window.entities.curation.lifecycle.delete.button = eliminar

journal.window.entities.curation.lifecycle.delete.hide.instead = ocultar

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
    [one] se compartió con { $name } sin una de las fotos que elegiste.
    [many] se compartió con { $name } sin { $count } de las fotos que elegiste.
   *[other] se compartió con { $name } sin { $count } de las fotos que elegiste.
}

journal.window.facets.experiences.error.invalid.experience.time.range = período de la experiencia no válido.

journal.window.facets.experiences.error.invalid.experience.time = hora de la experiencia no válida.

journal.window.facets.experiences.error.another.sharing.change.still.progress = todavía hay otro cambio de contenido compartido en curso.

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = elige un nombre de grupo de hasta 120 caracteres.

journal.window.facets.experiences.error.choose.between.one.people = elige entre una y 100 personas.

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = elige una persona o dale un nombre al grupo.

journal.window.facets.experiences.error.choose.someone.other.than.own.account = elige a alguien con una cuenta distinta de la tuya.

journal.window.facets.experiences.error.choose.someone.remove = elige a quién quitar.

journal.window.facets.experiences.error.only.person.started.group.change.members = solo quien creó el grupo puede cambiar sus integrantes.

journal.window.facets.experiences.error.space.exists.confirm.group.name = el espacio existe. tu diario no pudo confirmar el nombre del grupo. vuelve a intentarlo con el mismo nombre y las mismas personas para terminar de configurar el grupo.

journal.window.facets.experiences.error.space.exists.confirm.access = el espacio existe. tu diario no pudo confirmar quién tiene acceso. vuelve a intentarlo con las mismas personas para terminar de vincularlas.

journal.window.facets.experiences.error.space.host.different.access.settings = el espacio en tu servidor tiene una configuración de acceso distinta.

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = se quitó el acceso de esa persona. tu diario no pudo confirmar que sus recuerdos compartidos salieran del grupo. elige quitar de nuevo para terminar.

journal.window.facets.experiences.error.account.cant.make.change.space = esta cuenta no puede hacer ese cambio en este espacio.

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = tu diario no pudo confirmar que se quitaran tus recuerdos compartidos. el vínculo sigue aquí.

journal.window.facets.experiences.error.confirm.change.account.host = tu diario no pudo confirmar el cambio con el servidor de tu cuenta.

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = tu diario no pudo confirmar si se creó el espacio. vuelve a intentarlo para terminar la vinculación.

journal.window.facets.experiences.error.confirm.access.space = tu diario no pudo confirmar quién tiene acceso a este espacio.

journal.window.facets.experiences.error.find.account = tu diario no pudo encontrar esa cuenta.

journal.window.facets.experiences.error.find.group.member = tu diario no pudo encontrar a esa persona en el grupo.

journal.window.facets.experiences.error.find.link = tu diario no pudo encontrar ese vínculo.

journal.window.facets.experiences.error.open.connection = tu diario no pudo abrir su conexión.

journal.window.facets.experiences.error.open.sharing.settings = tu diario no pudo abrir la configuración de contenido compartido.

journal.window.facets.experiences.error.read.or.save.sharing.settings = tu diario no pudo leer o guardar tu configuración de contenido compartido.

journal.window.facets.experiences.error.verify.account = tu diario no pudo verificar esa cuenta.

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = cambió un elemento de esta experiencia. vuelve a abrir el panel para compartir.

journal.window.facets.experiences.error.choose.much.experience.share = elige cuánto compartir de la experiencia.

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = inicia sesión en la cuenta de Atmosphere que usaste para este vínculo para que tu diario termine de quitar la copia compartida.

journal.window.facets.experiences.error.sign.account.you.used.link = inicia sesión en la cuenta que usaste para este vínculo.

journal.window.facets.experiences.error.experience.changed.being.shared = la experiencia cambió mientras se compartía.

journal.window.facets.experiences.error.experience.no.visible.activities.share = esta experiencia no tiene actividades visibles para compartir.

journal.window.facets.experiences.error.link.sharing.access = este vínculo no tiene permiso para compartir.

journal.window.facets.experiences.error.check.experience.being.updated = tu diario no pudo revisar si la experiencia se está actualizando.

journal.window.facets.experiences.error.find.experience = tu diario no pudo encontrar esa experiencia.

journal.window.facets.experiences.error.read.experience = tu diario no pudo leer esa experiencia.

journal.window.facets.experiences.error.read.share.date = tu diario no pudo leer la fecha en que se compartió.

journal.window.facets.experiences.error.read.share.settings = tu diario no pudo leer la configuración para compartir.

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = tu diario no pudo confirmar que se haya quitado. volverá a intentarlo.

journal.window.facets.experiences.error.received.photo.match.shared.memory = una foto recibida no coincide con el recuerdo compartido.

journal.window.facets.experiences.error.invite.valid.space.address = esta invitación no tiene una dirección de espacio válida.

journal.window.facets.experiences.error.invite.name.shared.memory.space = esta invitación no indica un espacio de recuerdos compartidos.

journal.window.facets.experiences.error.space.publish.access.settings = este espacio no publica su configuración de acceso.

journal.window.facets.experiences.error.account.member.space = tu cuenta no forma parte de este espacio.

journal.window.facets.experiences.error.read.received.memories = tu diario no pudo leer los recuerdos que recibió.

journal.window.facets.experiences.error.remove.received.copy = tu diario no pudo quitar la copia que recibió.

journal.window.facets.experiences.error.save.received.memory = tu diario no pudo guardar un recuerdo que recibió.

journal.window.facets.experiences.error.save.received.photo = tu diario no pudo guardar una foto que recibió.

journal.window.facets.experiences.error.verify.member.space = tu diario no pudo verificar a una de las personas de este espacio.

journal.window.facets.experiences.error.verify.person.started.space = tu diario no pudo verificar a quien creó este espacio.

journal.window.facets.experiences.error.verify.senders.account.name = tu diario no pudo verificar el nombre de la cuenta que lo envió.

journal.window.facets.experiences.error.verify.read.space = tu diario no pudo verificar quién puede leer este espacio.

journal.window.facets.experiences.error.verify.shared.memory = tu diario no pudo verificar quién compartió este recuerdo.

journal.window.facets.experiences.error.account.host.returned.different.photo = tu diario no pudo verificar la foto con el servidor de tu cuenta de Atmosphere.

journal.window.facets.experiences.error.confirm.photo.reached.account.host = tu diario no pudo confirmar que la foto llegara al servidor de tu cuenta.

journal.window.facets.experiences.error.prepare.photo.sharing = tu diario no pudo preparar esta foto para compartirla.

journal.window.facets.experiences.error.read.selected.photo = tu diario no pudo leer la foto seleccionada.

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = inicia sesión en tu cuenta de Atmosphere para hacer este cambio.

journal.window.facets.experiences.error.finish.signing.out = tu diario no pudo terminar de cerrar sesión.

journal.window.facets.experiences.error.forget.sign = tu diario no pudo borrar tu acceso guardado.

journal.window.facets.experiences.error.open.sign.callback = no se pudo iniciar la sesión. vuelve a intentar iniciar sesión.

journal.window.facets.experiences.error.read.sign = tu diario no pudo leer tu acceso guardado.

journal.window.facets.experiences.error.renew.sign.account.host = tu diario no pudo renovar tu acceso con el servidor de tu cuenta.

journal.window.facets.experiences.error.start.sign.account.host = tu diario no pudo iniciar sesión con ese servidor de cuentas.

journal.window.facets.experiences.error.start.sign = tu diario no pudo iniciar sesión.

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = esta página de recuerdos compartidos ya no está disponible.

journal.window.facets.experiences.error.photo.available = esta foto no está disponible en tu diario.

journal.window.facets.experiences.error.find.shared.memory = tu diario no pudo encontrar ese recuerdo compartido.

journal.window.facets.experiences.error.finish.request = tu diario no pudo completar la solicitud.

journal.window.facets.experiences.join.action = unirse

journal.window.facets.experiences.join.body = verás lo que comparta { $name } en compartidas contigo. al unirte no se comparte ninguna de tus experiencias.

journal.window.facets.experiences.join.body.someone = verás lo que comparta la otra persona en compartidas contigo. al unirte no se comparte ninguna de tus experiencias.

journal.window.facets.experiences.join.done = ya te uniste. lo que comparta { $name } aparece en compartidas contigo.

journal.window.facets.experiences.join.from = esta invitación es de { $account }.

journal.window.facets.experiences.join.later = ahora no

journal.window.facets.experiences.join.open = abrir compartidas contigo

journal.window.facets.experiences.join.paste.help = pega lo que te enviaron: un enlace de invitación que empiece con { $invite_prefix }, una dirección de espacio que empiece con { $space_prefix }, o el identificador de un grupo o su DID.

journal.window.facets.experiences.join.paste.invalid = eso no es un enlace de invitación, una dirección de espacio, ni el identificador de un grupo o su DID. revisa lo que te enviaron.

journal.window.facets.experiences.join.paste.label = enlace de invitación, dirección del espacio o identificador del grupo

journal.window.facets.experiences.join.paste.open = abrir la invitación

journal.window.facets.experiences.join.shareback = también puedes compartir aquí tus experiencias con { $name } cuando quieras.

journal.window.facets.experiences.join.signin = para unirte, inicia sesión primero con tu cuenta de Atmosphere.

journal.window.facets.experiences.join.title = { $name } quiere compartir experiencias contigo

journal.window.facets.experiences.join.title.someone = alguien quiere compartir experiencias contigo

journal.window.facets.experiences.join.who = en este espacio

journal.window.facets.experiences.people.join.invite = unirse con una invitación

journal.window.facets.experiences.signin.failed = no se terminó de iniciar sesión. vuelve a intentarlo o revisa tu identificador o servidor.

journal.window.facets.experiences.signin.open = volver a abrir la página de inicio de sesión

journal.window.facets.experiences.signin.paste.body = si tu navegador está en otra computadora, copia la dirección a la que llegó después de iniciar sesión, aunque esa página no cargue, y pégala aquí.

journal.window.facets.experiences.signin.paste.label = dirección a la que te redirigieron

journal.window.facets.experiences.signin.paste.more = ¿tu navegador está en otra computadora?

journal.window.facets.experiences.signin.paste.submit = terminar de iniciar sesión

journal.window.facets.experiences.signin.waiting = termina de iniciar sesión en la página que se abrió. esta pantalla continúa por sí sola cuando termines.

journal.window.facets.experiences.signin.where.help = opcional. déjalo en blanco para iniciar sesión en { $default_host }, o ingresa tu identificador o la dirección de tu servidor personal.

journal.window.facets.experiences.signin.where.label = tu identificador o servidor

journal.window.facets.experiences.review.activities = { $quantity ->
    [one] 1 actividad
    [many] { $count } actividades
   *[other] { $count } actividades
}

journal.window.facets.experiences.shared.action.review = revisar

journal.window.facets.experiences.shared.state.review = en espera de tu revisión

journal.window.facets.experiences.shared.state.review.body = parte de esta experiencia está en espera: { $parts }. nada de esa parte se comparte con { $name } hasta que la revises.

journal.window.facets.experiences.sheet.review.heading = en espera de tu revisión

journal.window.facets.experiences.sheet.review.help = elige qué compartir con { $name }. lo que dejes sin marcar queda fuera.

journal.window.facets.experiences.create.fold.summary = { $quantity ->
    [one] { $count } actividad de { $source }, de { $start } a { $end }
    [many] { $count } de actividades de { $source }, de { $start } a { $end }
   *[other] { $count } actividades de { $source }, de { $start } a { $end }
}

journal.window.facets.experiences.error.group.sign.in = vuelve a iniciar sesión en Atmosphere para que tu diario pueda revisar quién puede leer los recuerdos de este grupo.

journal.window.facets.experiences.error.group.no.listing = este grupo todavía no incluyó un espacio de recuerdos compartidos en su lista.

journal.window.facets.experiences.error.group.choose.space = este grupo muestra más de un espacio de recuerdos compartidos. usa el enlace del espacio que quieres.

journal.window.entities.detail.tabs.label = secciones de la entidad

journal.window.entities.detail.tab.voice = voz

journal.window.entities.detail.tab.manage = administrar

journal.window.entities.detail.hero.clue.badge = pista de faceta

journal.window.entities.detail.hero.hidden.title = la entidad { $entity_name } está oculta

journal.window.entities.detail.hero.hidden.body = las notas guardadas y las detecciones del nombre en facetas quedan fuera de la búsqueda, y los agentes conectados no pueden acceder a ellas. volver a mostrar la entidad las devuelve.

journal.window.entities.detail.hero.id.title = este nombre parece un ID

journal.window.entities.detail.hero.id.body = todavía no hay notas aquí. puedes ocultar el nombre o

journal.window.entities.detail.hero.duplicate.title = posible duplicado: { $other_name }

journal.window.entities.detail.hero.duplicate.review = revisar fusión

journal.window.entities.detail.loading.named = cargando { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = las notas permanecen ocultas mientras la entidad { $entity_name } esté oculta. vuelve a mostrarla arriba para recuperarlas.

journal.window.entities.connections.direct.heading = evidencia directa ({ $count })

journal.window.entities.connections.calendar.heading = solo de tu calendario ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
    [one] { $events } solo por eventos compartidos
    [many] { $events } solo por eventos compartidos
   *[other] { $events } solo por eventos compartidos
}

journal.window.entities.voice.subtitle = el audio se carga cuando reproduces una muestra. quita cualquier muestra que no sea de { $name }.

journal.window.entities.voice.subtitle.unnamed = el audio se carga cuando reproduces una muestra. quita cualquier muestra que no corresponda.

journal.window.entities.voice.play = reproducir muestra

journal.window.entities.voice.stop = detener muestra

journal.window.entities.voice.playing = reproduciendo muestra…

journal.window.entities.voice.recording.removed = grabación eliminada de tu diario

journal.window.entities.voice.audio.unavailable = muestra de audio no disponible

journal.window.entities.voice.removed.done = muestra de voz quitada.

journal.window.entities.curation.notes.edit.helper.multi = actualiza esta nota en { $facets }. las actualizaciones diarias no sobrescriben una nota que editaste. si el diario vuelve a leer días anteriores, no recuperará la redacción anterior.

journal.window.entities.curation.notes.hide.toast.multi = la nota se ocultó de { $facets }.

journal.window.entities.curation.notes.keep.effect = conserva esta nota en { $keep_facet } y la oculta de { $other_facets }.

journal.window.entities.curation.notes.keep.heading = conservar esta nota en una faceta

journal.window.entities.curation.notes.keep.submit = conservar en { $keep_facet }

journal.window.entities.curation.notes.keep.toast = se conservó en { $keep_facet }; se ocultó de { $other_facets }.

journal.window.entities.curation.notes.menu.keep = conservar en una faceta…

journal.window.facets.activities.media.action.move = mover a…

journal.window.facets.activities.media.action.move.label.photo = mover a otra actividad: foto, { $time }

journal.window.facets.activities.media.action.move.label.screenshot = mover a otra actividad: captura de pantalla, { $time }

journal.window.facets.activities.media.action.remove = quitar

journal.window.facets.activities.media.action.remove.label.photo = quitar foto, { $time }, de esta actividad

journal.window.facets.activities.media.action.remove.label.screenshot = quitar captura de pantalla, { $time }, de esta actividad

journal.window.facets.activities.media.action.restore = restaurar

journal.window.facets.activities.media.action.restore.label.photo = restaurar foto, { $time }, en esta actividad

journal.window.facets.activities.media.action.restore.label.screenshot = restaurar captura de pantalla, { $time }, en esta actividad

journal.window.facets.activities.media.action.undo = deshacer

journal.window.facets.activities.media.heading = imágenes

journal.window.facets.activities.media.kind.photo = foto

journal.window.facets.activities.media.kind.screenshot = captura de pantalla

journal.window.facets.activities.media.load.failed = no se pudo cargar la imagen

journal.window.facets.activities.media.move.cancel = dejar aquí

journal.window.facets.activities.media.move.current = actual

journal.window.facets.activities.media.move.empty = no hay otras actividades cerca de esa hora a las que puedas mover esta imagen.

journal.window.facets.activities.media.move.error = no se pudo mover esa imagen. vuelve a intentarlo.

journal.window.facets.activities.media.move.filter.empty = ninguna actividad coincide con esa búsqueda.

journal.window.facets.activities.media.move.filter.label = filtrar actividades

journal.window.facets.activities.media.move.filter.placeholder = buscar por título, faceta u hora

journal.window.facets.activities.media.move.group.nearby = cercanas en el tiempo

journal.window.facets.activities.media.move.group.other = otras actividades

journal.window.facets.activities.media.move.heading.photo = mover foto ({ $time }) a otra actividad

journal.window.facets.activities.media.move.heading.screenshot = mover captura de pantalla ({ $time }) a otra actividad

journal.window.facets.activities.media.move.receipt = se movió a "{ $activity_title }".

journal.window.facets.activities.media.open.image = mostrar a tamaño completo

journal.window.facets.activities.media.open.label.photo = abrir foto, { $time }

journal.window.facets.activities.media.open.label.photo.described = abrir foto, { $time }: { $description }

journal.window.facets.activities.media.open.label.screenshot = abrir captura de pantalla, { $time }

journal.window.facets.activities.media.open.label.screenshot.described = abrir captura de pantalla, { $time }: { $description }

journal.window.facets.activities.media.relation.earlier = de antes

journal.window.facets.activities.media.relation.justafter = justo después

journal.window.facets.activities.media.relation.justbefore = justo antes

journal.window.facets.activities.media.relation.nearby = cerca de la hora de la actividad

journal.window.facets.activities.media.relation.ownerpinned = agregada por ti

journal.window.facets.activities.media.remove.error = no se pudo quitar esa imagen. vuelve a intentarlo.

journal.window.facets.activities.media.remove.receipt.photo = se quitó de esta actividad. la foto sigue en tu diario.

journal.window.facets.activities.media.remove.receipt.screenshot = se quitó de esta actividad. la captura de pantalla sigue en tu diario.

journal.window.facets.activities.media.removed.moved.to = movida a "{ $activity_title }"

journal.window.facets.activities.media.removed.note = las imágenes quitadas siguen en tu diario y no volverán a asociarse aquí a menos que las restaures.

journal.window.facets.activities.media.removed.summary = { $quantity ->
    [one] 1 quitada
    [many] { $count } de imágenes quitadas
   *[other] { $count } quitadas
    }

journal.window.facets.activities.media.restore.error = no se pudo restaurar esa imagen. vuelve a intentarlo.

journal.window.facets.activities.media.restore.receipt = se restauró en esta actividad.

journal.window.facets.activities.media.show.all = { $quantity ->
    [one] mostrar { $count } imagen
    [many] mostrar todas las imágenes ({ $count })
   *[other] mostrar todas las { $count } imágenes
    }

journal.window.facets.activities.media.show.fewer = mostrar menos

journal.window.facets.activities.media.time.unknown = sin fecha

journal.window.facets.activities.media.viewer.label.photo = visor de fotos

journal.window.facets.activities.media.viewer.label.screenshot = visor de capturas de pantalla

journal.window.entities.merge.keep.progress = { $total_quantity ->
        [one] manteniendo { $total } par por separado…
        [many] manteniendo { $total } pares por separado…
       *[other] manteniendo { $total } pares por separado…
    }
journal.window.entities.observation.none.with.entity.shared = todavía no hay notas sobre { $entity_name } aquí. las conexiones de arriba provienen de eventos compartidos.
journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
    [one] se guardó 1 opción como { $candidate_name }; { $remaining_quantity ->
        [one] queda 1 en este grupo.
        [many] quedan { $remaining } en este grupo.
       *[other] quedan { $remaining } en este grupo.
    }
    [many] se guardaron { $resolved } de opciones como { $candidate_name }; { $remaining_quantity ->
        [one] queda 1 en este grupo.
        [many] quedan { $remaining } en este grupo.
       *[other] quedan { $remaining } en este grupo.
    }
   *[other] se guardaron { $resolved } opciones como { $candidate_name }; { $remaining_quantity ->
        [one] queda 1 en este grupo.
        [many] quedan { $remaining } en este grupo.
       *[other] quedan { $remaining } en este grupo.
    }
}
journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
    [one] se guardó 1 opción como { $candidate_name }.
    [many] se guardaron { $resolved } de opciones como { $candidate_name }.
   *[other] se guardaron { $resolved } opciones como { $candidate_name }.
}
journal.window.facets.curation.set.aside.subtitle = se atendieron o apartaron automáticamente. aquí nada espera respuesta.

journal.window.entities.connections.showing.count = { $shown_quantity ->
    [one] mostrando { $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] mostrando { $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] mostrando { $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
}
journal.window.entities.list.select.page.count = { $total_quantity ->
    [one] seleccionar { $total } en esta página
    [many] seleccionar { $total } en esta página
   *[other] seleccionar { $total } en esta página
}
journal.window.facets.experiences.people.signin.required = inicia sesión con Atmosphere arriba para vincular a alguien o crear un grupo.

journal.window.entities.linkedin.connected = se conectaron en LinkedIn el { $day }

journal.window.entities.linkedin.failed = no se pudo cambiar. vuelve a intentarlo.

journal.window.entities.linkedin.heading = de tu importación de LinkedIn

journal.window.entities.linkedin.listed.both = LinkedIn indicaba { $title } en { $company } ({ $day })

journal.window.entities.linkedin.listed.one = LinkedIn indicaba { $value } ({ $day })

journal.window.entities.linkedin.not.them = no es esta persona

journal.window.entities.linkedin.open = abrir el día en que se conectaron

journal.window.entities.linkedin.removed = dijiste que el contacto de LinkedIn con este nombre es otra persona.

journal.window.entities.linkedin.undo = deshacer

journal.window.entities.detail.aliases.more = { $more_quantity ->
        [one] y { $more } más
        [many] y { $more } más
       *[other] y { $more } más
    }

journal.window.entities.detail.aliases.show.fewer = mostrar menos

journal.window.entities.merge.suggestion.facets = en { $facets }

journal.window.facets.activities.hide.failed = no se pudo ocultar esto. sigue mostrándose. vuelve a intentarlo.

journal.window.facets.activities.title.show.all = mostrar título completo

journal.window.facets.activities.title.show.less = mostrar menos

journal.window.facets.activities.unhide.failed = no se pudo volver a mostrar esto. sigue oculto. vuelve a intentarlo.

journal.window.facets.curation.pair.more = más grabaciones y detalles

journal.window.facets.experiences.empty.day.today = los episodios notables de hoy aparecen cuando termina el día, o puedes iniciar uno tú.

journal.window.facets.experiences.empty.day.today.heading = todavía no hay experiencias de hoy

journal.window.map.disclosure.label.how.nights.are.counted = cómo se cuentan las noches

journal.window.map.place.recorded.range = { $first } a { $last }

journal.window.map.place.recorded.range.today = { $first } a hoy

journal.window.map.visible.text.a.night.counts = una noche cuenta cuando una visita o estancia en un lugar dura al menos dos horas entre { $from } y { $to }.

journal.window.map.visible.text.one.stop.one.row = cuando más de uno de tus dispositivos estuvo en una parada, aparece como una sola fila. las lecturas tomadas ahí en ese momento se cuentan junto con ella.

journal.window.entities.delete.erases.when = { $when ->
        [today] se borra hoy a menos que se recupere.
        [tomorrow] se borra mañana a menos que se recupere.
        *[date] se borra el { $erase_day } a menos que se recupere.
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] se borran hoy a menos que las recuperes.
    [tomorrow] se borran mañana a menos que las recuperes.
   *[date] se borran el { $erase_day } a menos que las recuperes.
    }

journal.window.entities.faces.self.chosen.alt = tu foto de perfil

journal.window.entities.faces.self.confirmed.lede = elegiste esta como tu foto de perfil.

journal.window.entities.faces.self.dismissed.lede = elegiste no usar foto de perfil para ti. si aparecen otras fotos de perfil en las que podrías estar tú, pueden mostrarse aquí.

journal.window.entities.faces.self.done.chosen = se guardó tu foto de perfil.

journal.window.entities.faces.self.done.dismissed = no se guardó ninguna foto de perfil para ti.

journal.window.entities.faces.self.done.rejected = ok, esa no eres tú.

journal.window.entities.faces.self.facet.hint = elige tu foto de perfil

journal.window.entities.faces.self.meeting.alt = una foto de perfil en la que podrías aparecer tú, de una reunión ({ $day })

journal.window.entities.faces.self.not.them = no soy yo

journal.window.entities.faces.self.photo.alt = una foto de perfil en la que podrías aparecer tú, sacada de una foto ({ $day })

journal.window.entities.faces.self.possible.lede = estas fotos de perfil de tus reuniones podrían ser tú. no se usa ninguna hasta que elijas una.

journal.window.entities.faces.self.possible.lede.photos = estas fotos de perfil de tus reuniones o fotos podrían ser tú. no se usa ninguna hasta que elijas una.

journal.window.entities.faces.self.possible.lede.photos.only = estas fotos de perfil de tus fotos podrían ser tú. no se usa ninguna hasta que elijas una.

journal.window.entities.faces.self.possible.title = elige tu foto de perfil

journal.window.entities.faces.self.source.anchored = junto a tu nombre

journal.window.entities.faces.self.source.box = en tu recuadro de video

journal.window.entities.faces.self.suggested.title = ¿eres tú?

journal.window.facets.activities.place.device.then = { $device_name } estuvo en ese momento: { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
    [one] ver la actividad
    [many] ver las actividades
   *[other] ver las actividades
    }

journal.window.facets.experiences.hide.activities.none = esta experiencia está oculta.

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
    [one] esta experiencia está oculta. 1 actividad dentro de ella todavía aparece en la búsqueda y para los agentes conectados. también puedes ocultarla.
    [many] esta experiencia está oculta. { $count } de actividades dentro de ella todavía aparecen en la búsqueda y para los agentes conectados. también puedes ocultarlas.
    *[other] esta experiencia está oculta. { $count } actividades dentro de ella todavía aparecen en la búsqueda y para los agentes conectados. también puedes ocultarlas.
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
    [one] { $sent } compartida · { $got_quantity ->
        [one] { $got } de esta persona
        [many] { $got } de esta persona
       *[other] { $got } de esta persona
    }
    [many] { $sent } compartidas · { $got_quantity ->
        [one] { $got } de esta persona
        [many] { $got } de esta persona
       *[other] { $got } de esta persona
    }
   *[other] { $sent } compartidas · { $got_quantity ->
        [one] { $got } de esta persona
        [many] { $got } de esta persona
       *[other] { $got } de esta persona
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
    [one] { $people } persona · { $sent_quantity ->
        [one] { $sent } compartida
        [many] { $sent } compartidas
       *[other] { $sent } compartidas
    }
    [many] { $people } de personas · { $sent_quantity ->
        [one] { $sent } compartida
        [many] { $sent } compartidas
       *[other] { $sent } compartidas
    }
   *[other] { $people } personas · { $sent_quantity ->
        [one] { $sent } compartida
        [many] { $sent } compartidas
       *[other] { $sent } compartidas
    }
    }

journal.window.facets.experiences.story.none = no hay ninguna historia aquí.

journal.window.facets.experiences.story.waiting = tu diario todavía no escribió esta historia.

journal.window.map.month.choice.trip.dates = en el viaje ({ $date })

journal.window.map.month.live.zoomed.in = acercado

journal.window.map.month.live.zoomed.out = alejado

journal.window.map.time.since.day = desde { $start }

journal.window.map.time.until.day = hasta { $end }

journal.window.facets.curation.ambiguity.apply = guardar

journal.window.facets.curation.ambiguity.no = no

journal.window.facets.curation.ambiguity.origins = dónde aparecieron

journal.window.facets.curation.ambiguity.origins.one = dónde apareció este nombre

journal.window.facets.curation.ambiguity.same = ¿"{ $ambiguous_name }" es lo mismo que { $candidate_name }?

journal.window.facets.curation.ambiguity.same.person = ¿"{ $ambiguous_name }" es la misma persona que { $candidate_name }?

journal.window.facets.curation.ambiguity.unticked = si marcas algunos, los demás se quedan aquí para después.

journal.window.facets.curation.ambiguity.which.names = ¿cuáles de estos son { $candidate_name }?

journal.window.facets.curation.ambiguity.which.ticked = ¿cuál coincide con los nombres que marcas?

journal.window.facets.curation.ambiguity.yes = sí

journal.window.facets.curation.review.lead = primero aparecen las sugerencias más sólidas de tu diario. las demás pueden esperar, y no se rompe nada si nunca las respondes.

journal.window.facets.activities.media.fit = ajustar a la ventana
journal.window.facets.curation.answered.choice = elegiste: { $choice }
journal.window.facets.curation.answered.merged = se fusionaron en { $name }.
journal.window.map.count.photo = { $quantity ->
    [one] { $count } foto
    [many] { $count } de fotos
   *[other] { $count } fotos
}
journal.window.map.count.photo.over = { $quantity ->
    [one] { $count } foto en un lapso de { $duration }
    [many] { $count } de fotos en un lapso de { $duration }
   *[other] { $count } fotos en un lapso de { $duration }
}

journal.window.entities.connections.you.entries = { $entries_quantity ->
        [one] 1 entrada · lo más reciente: { $day }
        [many] { $entries } de entradas · lo más reciente: { $day }
        *[other] { $entries } entradas · lo más reciente: { $day }
    }

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        [one] estos nombres son las coincidencias más cercanas. 1 más viene después.
        [many] estos nombres son las coincidencias más cercanas. { $waiting } más vienen después.
        *[other] estos nombres son las coincidencias más cercanas. { $waiting } más vienen después.
    }

journal.window.facets.experiences.edit.save.changed = esta experiencia cambió mientras editabas, así que tus cambios no se guardaron. lo que escribiste sigue aquí. copia lo que quieras conservar, luego cancela y vuelve a editar.

journal.window.facets.experiences.review.headings = { $quantity ->
        [one] 1 encabezado de actividad
        [many] { $count } de encabezados de actividad
        *[other] { $count } encabezados de actividad
    }

journal.window.facets.experiences.review.summary = el resumen

journal.window.facets.experiences.review.title = el título

journal.window.facets.experiences.shared.state.review.sent = es posible que una versión anterior de tu diario ya haya enviado parte de esto a { $name }.

journal.window.facets.experiences.sheet.named.fix.photo = para que el nombre no aparezca en la descripción de una foto, deja fuera esa foto.

journal.window.facets.experiences.sheet.photo.text = cada foto se comparte con la descripción que tiene al lado. si tu diario cambia una descripción más adelante, la foto se comparte sin ella hasta que vuelvas a guardar aquí.

journal.window.facets.experiences.sheet.review.headings = el encabezado de una actividad se comparte con { $name } cuando guardas. para cambiarlo primero, edita el título de la actividad. para que no se comparta, deja fuera la actividad.

journal.window.facets.experiences.sheet.review.words = este texto se comparte con { $name } cuando guardas. para cambiarlo primero, edita la experiencia.

journal.window.facets.experiences.where.photo = la descripción de una foto

journal.window.entities.folder.filter = filtro: { $folder }

journal.window.entities.folder.filter.count = filtro: { $folder } ({ $count })

journal.window.facets.activities.journal.now = el diario ahora dice: { $text }

journal.window.facets.activities.left.words = lo que escribiste

journal.window.facets.activities.linked.day = ver el día

journal.window.facets.activities.linked.missing = no se pudo encontrar esta actividad en este día. es posible que haya cambiado.

journal.window.facets.activities.linked.reason.facet = está en { $facet }, no en la faceta que estás viendo

journal.window.facets.activities.linked.reason.muted = está en { $facet }, una faceta que silenciaste

journal.window.facets.activities.look.empty = no hay nada más escrito sobre esta actividad.

journal.window.facets.curation.gone = esto se respondió o ya no se sugiere.

journal.window.facets.curation.gone.typed = lo que habías escrito aquí: { $text }

journal.window.facets.curation.look.person = sobre { $person_name }

journal.window.facets.experiences.error.share.changed.review = esta experiencia compartida cambió. vuelve a abrir el panel para compartir y revísala.

journal.window.facets.experiences.error.share.updated.page = tu diario se actualizó. recarga la página y elige qué quieres compartir.

journal.window.facets.experiences.shared.state.review.body.more = parte de esta experiencia está en espera: { $parts }. nada más de esta parte se comparte con { $name } hasta que la revises.

journal.window.facets.experiences.shared.state.review.deleted = parte de esta experiencia podría provenir de algo que se eliminó: { $parts }. ahora tu diario deja eso fuera de lo que recibe { $name }, hasta que vuelva a escribir la experiencia sin lo eliminado o revises esto.

journal.window.facets.experiences.shared.state.review.deleted.unsent = parte de esta experiencia podría provenir de algo que se eliminó: { $parts }. es posible que la copia que tiene { $name } todavía incluya eso, hasta que tu diario pueda volver a enviar.

journal.window.facets.experiences.sheet.changed.meanwhile = esta experiencia cambió mientras vinculabas a alguien. todo lo nuevo o reformulado empieza sin marcar. el título y el resumen siempre se envían, así que vuelve a leerlos.

journal.window.facets.experiences.sheet.deleted.heading = podría provenir de algo que se eliminó

journal.window.facets.experiences.sheet.deleted.title = el título siempre se envía a { $name } cuando guardas. para retener este, edita primero el título de la experiencia o cierra sin guardar.

journal.window.facets.experiences.sheet.deleted.why = se eliminó algo a partir de lo cual se creó esta experiencia.

journal.window.facets.experiences.sheet.scope.deleted = el título podría provenir de algo que se eliminó.

journal.window.entities.field.label.label = etiqueta

journal.window.entities.folder.labels.common = etiquetas comunes

journal.window.entities.folder.labels.show.all = mostrar todas ({ $count })

journal.window.entities.folder.labels.show.fewer = mostrar menos

journal.window.entities.response.label.too.long = mantén la etiqueta en { $maximum } caracteres o menos.

journal.window.entities.visible.text.label.hint = una o dos palabras para indicar quién o qué es, como amigo, gato o banco. si está vacía, tu diario puede completarla, incluso con una palabra que borraste. tu diario nunca cambia una que escribiste.

journal.window.map.place.reload = recargar este lugar

journal.window.map.place.saved.unavailable = se guardó. tu diario no pudo volver a abrir este lugar.

journal.window.map.response.places.unavailable = tu diario no pudo leer tu lista de lugares, así que el mapa no puede saber cuáles ocultaste.

journal.window.entities.delete.rest.unanswered = tu diario no respondió sobre el resto, así que algunas podrían estar también en la papelera. recarga para revisar.

journal.window.entities.delete.rest.unanswered.erase = tu diario no respondió sobre el resto, así que algunas también podrían estar borradas. recarga para revisar.

journal.window.entities.merge.preview.direction.same.name = dos entidades llamadas { $target_name } se convierten en una

journal.window.entities.merge.preview.direction.same.name.linked = { $source_name } y { $target_name } se convierten en una. la segunda conserva sus detalles.

journal.window.entities.response.candidate.facet.candidate.restore.accepted = ya aceptaste esta sugerencia, así que no se puede restaurar.

journal.window.entities.response.candidate.facet.candidate.restore.failed = no se pudo restaurar esta sugerencia. vuelve a intentarlo.

journal.window.entities.response.detail.your.own.entity.is.a.person = esta entidad eres tú, y tu propia entidad siempre es una persona.

journal.window.entities.response.merge.refusal.name.missing = no se encontró { $name }. si te refieres a { $other }, usa el id { $id }.

journal.window.entities.response.merge.refusal.no.type = una de estas no tiene tipo, así que cuenta como persona. establece su tipo primero.

journal.window.entities.response.name.shared = más de una entidad tiene el nombre { $name }. abre la que buscas o usa su id: { $ids }

journal.window.entities.trust.merge.action.same.name = fusionar en una

journal.window.entities.trust.merge.confirm.same.name = ¿fusionar las dos entidades llamadas "{ $target_name }" en una? esto no se puede deshacer. la que tienes abierta conserva sus detalles. sus otros nombres, correos electrónicos, notas, asociaciones con facetas, muestras de voz y fotos se unen.

journal.window.entities.trust.merge.confirm.same.name.picked = ¿fusionar las dos entidades llamadas "{ $target_name }" en una? esto no se puede deshacer. la que elegiste conserva sus detalles. sus otros nombres, correos electrónicos, notas, asociaciones con facetas, muestras de voz y fotos se unen.

journal.window.entities.trust.merge.preview.also.joins.same.name = sus notas, asociaciones con facetas, muestras de voz y fotos se unen.

journal.window.entities.trust.merge.preview.photo.conflict.same.name = ambas tienen una foto de perfil elegida, así que se conserva la de la que tienes abierta.

journal.window.entities.trust.merge.preview.photo.conflict.same.name.picked = ambas tienen una foto de perfil elegida, así que se conserva la de la que elegiste.

journal.window.entities.trust.merge.swap.same.name = mejor conservar los detalles de esta

journal.window.entities.trust.merge.swap.same.name.picked = mejor conservar los detalles de la que elegiste

journal.window.facets.activities.unnamed.voices = { $count_quantity ->
    [one] { $count } voz sin nombre
    [many] { $count } de voces sin nombre
   *[other] { $count } voces sin nombre
}

journal.window.map.search.unmatched = tu diario no pudo hacer coincidir ese resultado de búsqueda con un solo punto en el mapa. aquí tienes el día completo.
