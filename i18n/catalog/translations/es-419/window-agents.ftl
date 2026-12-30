journal.window.agents.activity.entry.paused = { $agent_name } intentó { $tool_name } mientras estaba en pausa

journal.window.agents.activity.entry.paused.with.key = { $agent_name }{ $agent_key } intentó { $tool_name } mientras estaba en pausa

journal.window.agents.activity.entry.used = { $agent_name } usó { $tool_name }

journal.window.agents.activity.entry.used.with.key = { $agent_name }{ $agent_key } usó { $tool_name }

journal.window.agents.activity.reason.read.home = esta conexión no puede leer momentos del hogar.

journal.window.agents.activity.summary.count.partial = { $quantity ->
    [one] al menos { $count }
    [many] al menos { $count }
   *[other] al menos { $count }
    }

journal.window.agents.activity.tool.edit.tile = sugerencia de mosaico

journal.window.agents.activity.tool.fetch = lectura de elemento del diario

journal.window.agents.activity.tool.get.activity.sources = lectura de fuentes de actividad

journal.window.agents.activity.tool.get.entity = lectura de persona o tema

journal.window.agents.activity.tool.get.transcript = lectura de transcripción

journal.window.agents.activity.tool.get.week = vista general de la semana

journal.window.agents.activity.tool.list.activities = lista de actividades

journal.window.agents.activity.tool.list.entities = lista de personas y temas

journal.window.agents.activity.tool.list.facets = lista de facetas

journal.window.agents.activity.tool.list.transcripts = lista de transcripciones

journal.window.agents.activity.tool.read.resource = lectura de contenido multimedia

journal.window.agents.activity.tool.read.tiles = lectura de archivos de mosaicos

journal.window.agents.activity.tool.recall.memory = consulta de nota del agente

journal.window.agents.activity.tool.save.memory = guardado de nota del agente

journal.window.agents.activity.tool.search = búsqueda en el diario

journal.window.agents.activity.tool.suggest.correction = sugerencia de corrección

journal.window.agents.byo.dns.address.mismatch.detail = este nombre apunta a{ $slot1 }{ $resolved_addresses }. debe tener un registro A, para tu servidor en{ $slot2 }{ $relay_address }, y ningún otro registro A o AAAA. si tu host de DNS ofrece un proxy o CDN para este nombre, desactívalo.

journal.window.agents.byo.dns.address.nonpublic.also = este nombre también apunta a { $addresses }, que no está en internet. quita ese registro. Claude no se conectará con un nombre que tenga uno.

journal.window.agents.byo.dns.address.nonpublic.also.unknown = este nombre también apunta a una dirección, que no está en internet. quita ese registro. Claude no se conectará con un nombre que tenga uno.

journal.window.agents.byo.dns.address.nonpublic.only = este nombre apunta a { $addresses }, que no está en internet. quita ese registro. Claude no se conectará con un nombre que tenga uno.

journal.window.agents.byo.dns.address.nonpublic.only.unknown = este nombre apunta a una dirección, que no está en internet. quita ese registro. Claude no se conectará con un nombre que tenga uno.

journal.window.agents.byo.dns.caa.applies.to.domain = el registro CAA que aplica a{ $slot1 }{ $domain }{ $slot2 }no coincide con el que se muestra aquí. agrega el registro que se muestra aquí en{ $slot3 }{ $domain }{ $slot4 }mismo, no en el dominio de arriba, y quita cualquier otro registro CAA en{ $slot5 }{ $domain }. si ya está ahí, cópialo de nuevo.

journal.window.agents.byo.host.agent.address = los agentes en cualquier lugar pueden conectar con tu diario en { $agent_endpoint }.

journal.window.agents.byo.host.enabling = activando { $domain }

journal.window.agents.byo.host.ready = { $domain } está listo.

journal.window.agents.byo.off.action = desactivar dominio

journal.window.agents.byo.off.receipt = tu dominio está desactivado. se conservan las vinculaciones de agentes y la configuración.

journal.window.agents.byo.off.receipt.undo = volver a activar

journal.window.agents.byo.off.scope.note = al desactivar el dominio, los agentes que lo usan dejan de funcionar hasta que lo vuelvas a activar. se conservan sus vinculaciones, la configuración de tu dominio y los recuerdos guardados de los agentes.

journal.window.agents.byo.relay.unreachable.address = tu diario no puede conectar con tu servidor en { $server_address }. revisa la dirección, y que tu servidor acepte SSH.

journal.window.agents.byo.relay.unreachable.unknown = tu diario no puede conectar con tu servidor en esa dirección. revisa la dirección, y que tu servidor acepte SSH.

journal.window.agents.connection.activity.detail.complete = { $quantity ->
    [one] { $count } solicitud esta semana.
    [many] { $count } solicitudes esta semana.
   *[other] { $count } solicitudes esta semana.
    }

journal.window.agents.connection.activity.detail.complete.last = { $quantity ->
    [one] { $count } solicitud esta semana; última { $last_request }.
    [many] { $count } solicitudes esta semana; última { $last_request }.
   *[other] { $count } solicitudes esta semana; última { $last_request }.
    }

journal.window.agents.connection.activity.detail.partial = { $quantity ->
    [one] al menos { $count } solicitud esta semana.
    [many] al menos { $count } solicitudes esta semana.
   *[other] al menos { $count } solicitudes esta semana.
    }

journal.window.agents.connection.activity.detail.partial.last = { $quantity ->
    [one] al menos { $count } solicitud esta semana; última encontrada { $last_request }.
    [many] al menos { $count } solicitudes esta semana; última encontrada { $last_request }.
   *[other] al menos { $count } solicitudes esta semana; última encontrada { $last_request }.
    }

journal.window.agents.connection.activity.key.complete = { $quantity ->
    [one] una clave que creaste · { $count } solicitud esta semana
    [many] una clave que creaste · { $count } solicitudes esta semana
   *[other] una clave que creaste · { $count } solicitudes esta semana
    }

journal.window.agents.connection.activity.key.complete.last = { $quantity ->
    [one] una clave que creaste · { $count } solicitud esta semana · última { $last_request }
    [many] una clave que creaste · { $count } solicitudes esta semana · última { $last_request }
   *[other] una clave que creaste · { $count } solicitudes esta semana · última { $last_request }
    }

journal.window.agents.connection.activity.key.partial = { $quantity ->
    [one] una clave que creaste · al menos { $count } solicitud esta semana
    [many] una clave que creaste · al menos { $count } solicitudes esta semana
   *[other] una clave que creaste · al menos { $count } solicitudes esta semana
    }

journal.window.agents.connection.activity.key.partial.last = { $quantity ->
    [one] una clave que creaste · al menos { $count } solicitud esta semana · última encontrada { $last_request }
    [many] una clave que creaste · al menos { $count } solicitudes esta semana · última encontrada { $last_request }
   *[other] una clave que creaste · al menos { $count } solicitudes esta semana · última encontrada { $last_request }
    }

journal.window.agents.connection.activity.row.complete = { $quantity ->
    [one] { $count } solicitud esta semana
    [many] { $count } solicitudes esta semana
   *[other] { $count } solicitudes esta semana
    }

journal.window.agents.connection.activity.row.complete.last = { $quantity ->
    [one] { $count } solicitud esta semana · última { $last_request }
    [many] { $count } solicitudes esta semana · última { $last_request }
   *[other] { $count } solicitudes esta semana · última { $last_request }
    }

journal.window.agents.connection.activity.row.partial = { $quantity ->
    [one] al menos { $count } solicitud esta semana
    [many] al menos { $count } solicitudes esta semana
   *[other] al menos { $count } solicitudes esta semana
    }

journal.window.agents.connection.activity.row.partial.last = { $quantity ->
    [one] al menos { $count } solicitud esta semana · última encontrada { $last_request }
    [many] al menos { $count } solicitudes esta semana · última encontrada { $last_request }
   *[other] al menos { $count } solicitudes esta semana · última encontrada { $last_request }
    }

journal.window.agents.connection.again.action = conectar { $agent_name } de nuevo

journal.window.agents.connection.again.instructions = ¿volviste a configurar { $agent_name } o lo moviste a otro dispositivo? vuelve a conectarlo aquí para conservar el mismo agente, sus recuerdos y lo que puede ver. el que está conectado ahora deja de funcionar cuando se conecta el nuevo.

journal.window.agents.connection.agents.on.this.device.and.through = los agentes en la computadora de tu diario y los que se conectan por solstone.me siguen funcionando.

journal.window.agents.connection.agents.on.this.device.keep.working = los agentes en la computadora de tu diario siguen funcionando.

journal.window.agents.connection.agents.through.solstone.me.keep.working = los agentes a través de solstone.me siguen funcionando.

journal.window.agents.connection.disconnect.agent.confirmation = ¿desconectar este agente? lo que ya leyó se queda con él. su actividad y sus recuerdos se quedan en tu diario.

journal.window.agents.connection.former.heading = se desconectó a { $agent_name }.

journal.window.agents.connection.memory.again.instructions = conecta { $agent_name } de nuevo desde aquí y puede recordar estos recuerdos. elige lo que puede ver cuando lo conectes.

journal.window.agents.connection.pause.attempts.detail = { $quantity ->
    [one] ha intentado una vez desde entonces, más recientemente { $attempted_at }.
    [many] ha intentado { $count } veces desde entonces, más recientemente { $attempted_at }.
   *[other] ha intentado { $count } veces desde entonces, más recientemente { $attempted_at }.
    }

journal.window.agents.connection.pause.attempts.summary = { $quantity ->
    [one] intentó una vez desde entonces, última { $attempted_at }
    [many] intentó { $count } veces desde entonces, última { $attempted_at }
   *[other] intentó { $count } veces desde entonces, última { $attempted_at }
    }

journal.window.agents.connection.pause.description = { $agent_name } sigue conectado, con sus recuerdos y lo que puede ver, pero no puede leer tu diario ni usar sus recuerdos hasta que lo reanudes.

journal.window.agents.connection.pause.named = pausar { $agent_name }

journal.window.agents.connection.paused.disconnect.instead = si no has estado usando { $agent_name }, desconéctalo en lugar de reanudarlo.

journal.window.agents.connection.permissions.heading = lo que { $agent_name } puede ver

journal.window.agents.connection.permissions.revoked = { $agent_name } pierde el acceso en su siguiente solicitud. lo que ya leyó se queda con él. su actividad y sus recuerdos se quedan en tu diario.

journal.window.agents.connection.request.more.count = { $quantity ->
    [one] y { $count } más.
    [many] y { $count } más.
   *[other] y { $count } más.
    }

journal.window.agents.connection.request.tool = usó { $tool_name }

journal.window.agents.connection.request.waiting = todavía no hay nada. pídele a { $agent_name } algo que pueda encontrar en tu diario, y cada solicitud aparece aquí a medida que llega.

journal.window.agents.connection.resume.named = reanudar { $agent_name }

journal.window.agents.connection.revoke.key.confirmation = ¿revocar esta clave? el agente conserva lo que ya leyó. su actividad y sus recuerdos se quedan en tu diario.

journal.window.agents.connection.route = { $route ->
    [local] se conecta en el dispositivo que ejecuta tu diario.
    [lan] se conecta en tu red.
    [relay] se conecta a través de solstone.me.
    [byo] se conecta a través de tu propio dominio.
   *[other] se conecta.
}

journal.window.agents.connection.solstone.me.address.returned = tu dirección de solstone.me { $address } volvió a este diario ({ $returned_at }). si no fuiste tú, avisa a soporte en el portal de servicios. si un agente no puede conectar con tu diario, conéctalo de nuevo con un código de vinculación nuevo.

journal.window.agents.connection.status.accessible.name = { $agent_name } está conectado

journal.window.agents.connection.status.again.heading = { $agent_name } está conectado de nuevo.

journal.window.agents.connection.status.again.heading.with.key = { $agent_name }{ $agent_key } está conectado de nuevo.

journal.window.agents.connection.status.heading = { $agent_name } está conectado.

journal.window.agents.connection.the.ones.you.connected.this.way = los que conectaste de esta forma se conservan, con lo que cada uno puede ver, para cuando vuelvas a activar esto.

journal.window.agents.connection.to.bring.it.back.with.its = para traerlo de vuelta con sus recuerdos, conéctalo de nuevo desde agentes anteriores.

journal.window.agents.connection.unreadable.support = tu diario no puede leer su configuración de agentes, así que ningún agente puede usar tu diario hasta que pueda. tus agentes conectados y lo que cada uno puede ver no cambian. vuelve a intentarlo en un momento y, si sigue pasando, { $support_link }.

journal.window.agents.lan.on.confirm.action = abrir en mi red wifi o VPN

journal.window.agents.lan.on.confirm.body = al activar esta opción también se abre el acceso a la red local en la configuración de red, de modo que tus dispositivos vinculados puedan conectarse por wifi o VPN. los agentes siguen necesitando un código de vinculación para conectarse.

journal.window.agents.lan.on.confirm.cancel = mantener desactivado

journal.window.agents.lan.on.confirm.title = ¿permitir que los agentes se conecten por tu red wifi o VPN?

journal.window.agents.lane.local.addresses.closed = las direcciones de tu diario en tu red no están abiertas ahora mismo.

journal.window.agents.lane.local.also.reachable = los agentes en tu red también pueden conectar con tu diario.

journal.window.agents.lane.local.reaches.directly = los agentes en la computadora de tu diario conectan directamente con tu diario.

journal.window.agents.lane.local.reaches.directly.default = lo predeterminado.

journal.window.agents.local.address.taken = activado, pero otra cosa tiene la dirección

journal.window.agents.local.addresses.one.taken = activado, pero otra cosa tiene una de las direcciones de tu diario

journal.window.agents.local.taken.address.warning = otra cosa en la computadora de tu diario está usando { $address }. un agente que usa esa dirección conecta con lo que haya ahí, no con tu diario. puede ser un diario de otra cuenta en esa computadora, o un programa que se hace pasar por tu diario. hasta que esto se aclare, no ingreses un código de vinculación en una página abierta a través de { $address }, y cierra cualquiera que esté abierta.

journal.window.agents.local.taken.addresses.warning = { $quantity ->
    [one] otra cosa en la computadora de tu diario está usando esta dirección. un agente que la usa conecta con lo que haya ahí, no con tu diario. puede ser un diario de otra cuenta en esa computadora, o un programa que se hace pasar por tu diario. hasta que esto se aclare, no ingreses un código de vinculación en una página abierta a través de { $addresses }. si hay una abierta, ciérrala.
    [many] otra cosa en la computadora de tu diario está usando estas direcciones. un agente que usa una conecta con lo que haya ahí, no con tu diario. puede ser un diario de otra cuenta en esa computadora, o un programa que se hace pasar por tu diario. hasta que esto se aclare, no ingreses un código de vinculación en una página abierta a través de { $addresses }. si hay una abierta, ciérrala.
   *[other] otra cosa en la computadora de tu diario está usando estas direcciones. un agente que usa una conecta con lo que haya ahí, no con tu diario. puede ser un diario de otra cuenta en esa computadora, o un programa que se hace pasar por tu diario. hasta que esto se aclare, no ingreses un código de vinculación en una página abierta a través de { $addresses }. si hay una abierta, ciérrala.
}

journal.window.agents.me.off.confirm.action = desactivar solstone.me

journal.window.agents.me.off.confirm.body = los agentes en la computadora de tu diario, en tu red wifi o VPN, o en tu propio dominio siguen funcionando. los que se conectan por solstone.me dejan de hacerlo y tu diario queda intacto. desactivar esto aquí no cambia nada en el portal de servicios.

journal.window.agents.me.off.receipt = solstone.me está desactivado. se conservan tu dirección y las vinculaciones de agentes.

journal.window.agents.memories.agent.heading = recuerdos de { $agent_name }

journal.window.agents.memories.empty.key = no hay recuerdos en tu diario de esta clave.

journal.window.agents.memories.empty.pairing = no hay recuerdos en tu diario de esta vinculación.

journal.window.agents.memory.agent.disconnected.lead = { $agent_name } ya no está conectado. sus recuerdos se quedan en tu diario hasta que los elimines. tu diario no los revisa.

journal.window.agents.memory.agent.disconnected.lead.marked = { $agent_name }{ $agent_key } ya no está conectado. sus recuerdos se quedan en tu diario hasta que los elimines. tu diario no los revisa.

journal.window.agents.memory.agent.saved.lead = lo que guardó { $agent_name }, en sus propias palabras. tu diario conserva estos recuerdos tal como se escribieron y no los revisa.

journal.window.agents.memory.disconnected.count = { $quantity ->
    [one] ya no está conectado · { $count } recuerdo
    [many] ya no está conectado · { $count } recuerdos
   *[other] ya no está conectado · { $count } recuerdos
    }

journal.window.agents.memory.disconnected.count.latest = { $quantity ->
    [one] ya no está conectado · { $count } recuerdo · último { $day }
    [many] ya no está conectado · { $count } recuerdos · último { $day }
   *[other] ya no está conectado · { $count } recuerdos · último { $day }
    }

journal.window.agents.memory.label.count = { $quantity ->
    [one] 1 recuerdo
    [many] { $count } recuerdos
   *[other] { $count } recuerdos
    }

journal.window.agents.memory.recall.count = { $quantity ->
    [one] puede recordar su 1 recuerdo.
    [many] puede recordar sus { $count } recuerdos.
   *[other] puede recordar sus { $count } recuerdos.
    }

journal.window.agents.memory.receipt.erase.failed = no se pudo borrar ese recuerdo

journal.window.agents.memory.receipt.erased = recuerdo borrado de tu diario

journal.window.agents.memory.receipt.recovered = recuerdo recuperado

journal.window.agents.memory.receipt.recovery.failed = no se pudo recuperar ese recuerdo

journal.window.agents.memory.see.all.count = { $quantity ->
    [one] ver todos los { $count }
    [many] ver todos los { $count }
   *[other] ver todos los { $count }
    }

journal.window.agents.move.byo.connect.named = conectar { $agent_name } en tu dominio

journal.window.agents.move.byo.relay.agents.count = { $quantity ->
    [one] también tienes solstone.me activado. { $agents } agente se conecta a través de él: { $agent_names }.
    [many] también tienes solstone.me activado. { $agents } agentes se conectan a través de él: { $agent_names }.
   *[other] también tienes solstone.me activado. { $agents } agentes se conectan a través de él: { $agent_names }.
    }

journal.window.agents.network.certificate.agent.variables = al iniciar Claude Code, asigna ese archivo a { $claude_variable }. para Codex CLI, asígnaselo a { $codex_variable }. mantén activada la verificación TLS. usa esta configuración solo para el agente que necesita esta dirección: confiará en cualquier certificado que firme la CA de tu diario. esta configuración no hace que tu navegador confíe en la CA. si la dirección de red de la computadora de tu diario cambia, usa la nueva; la misma CA firma el certificado nuevo de esa dirección.

journal.window.agents.pair.again.check.agent = ingresa el código en esa página, revisa que aparezca { $agent_name } y conecta el agente.

journal.window.agents.pair.again.check.agent.mark = ingresa el código en esa página, revisa que aparezca { $agent_name }{ $agent_key } y conecta el agente.

journal.window.agents.pair.again.heading = conectar { $agent_name } de nuevo

journal.window.agents.pair.again.heading.marked = conectar { $agent_name }{ $agent_key } de nuevo

journal.window.agents.pair.again.keeps.memories = conserva sus recuerdos.

journal.window.agents.pair.again.replaces.current = conserva sus recuerdos y lo que puede ver. el que está conectado ahora deja de funcionar una vez que este se conecta.

journal.window.agents.pair.chatgpt.add.server = en chatgpt.com, abre { $plugins_start }Plugins{ $plugins_end }, elige { $add_start }Add{ $add_end } › { $custom_server_start }Add custom MCP server{ $custom_server_end }, pega la dirección, elige { $authorization_start }OAuth{ $authorization_end }, luego { $create_plugin_start }Create as a plugin{ $create_plugin_end }.

journal.window.agents.pair.chatgpt.availability = un servidor MCP agregado en la configuración de la app de escritorio de ChatGPT solo funciona en Codex.

journal.window.agents.pair.chatgpt.plugin.setup = en chatgpt.com, abre { $plugins_start }Plugins{ $plugins_end }, busca { $solstone_start }solstone{ $solstone_end } y elige { $setup_start }Set up solstone{ $setup_end }. ingresa cualquier nombre y descripción (ambos son obligatorios). cuando te pida una URL de servidor, pega tu dirección de solstone.me en el campo { $address_start }address{ $address_end }, continúa y conecta.
journal.window.agents.pair.claude.code.configure = ejecuta { $command } { $copy_button } y luego, en Claude Code, escribe { $menu_command }, elige { $server } y autentícate.

journal.window.agents.pair.code.expiry.clock = funciona una vez. vence a las { $expiry_time }.

journal.window.agents.pair.code.scope.private.link = este código solo funciona a través de solstone.me.

journal.window.agents.pair.code.scope.this.device = este código solo funciona para un agente en el dispositivo que ejecuta tu diario.

journal.window.agents.pair.code.scope.your.domain = este código solo funciona en tu propio dominio.

journal.window.agents.pair.code.scope.your.network = este código solo funciona para un agente en tu red.

journal.window.agents.pair.codex.configure = ejecuta { $command } { $copy_button } y luego { $login_command } { $copy_login_button }

journal.window.agents.pair.gemini.cli.configure = ejecuta { $command } { $copy_button } y luego, en Gemini CLI, escribe { $login_command }.

journal.window.agents.pair.grok.build.configure = ejecuta { $command } { $copy_button } y luego, en Grok Build, escribe { $menu_command }, elige { $server } y presiona { $login_key } para autenticarte.

journal.window.agents.pair.open.code.for.route = { $route ->
        [local] el código activo es para el dispositivo que ejecuta tu diario. crea uno nuevo para este agente. reemplaza al activo.
        [relay] el código activo es para solstone.me. crea uno nuevo para este agente. reemplaza al activo.
        [lan] el código activo es para tu red. crea uno nuevo para este agente. reemplaza al activo.
        [byo] el código activo es para tu dominio. crea uno nuevo para este agente. reemplaza al activo.
       *[other] el código activo es para otra dirección. crea uno nuevo para este agente. reemplaza al activo.
    }

journal.window.agents.pair.tiles.authenticate = con el plugin de solstone instalado, Tiles ya tiene la dirección. en el chat de Tiles, escribe { $command } { $copy_button }

journal.window.agents.paused.by.idle.details = { $agent_name }{ $slot1 }entró en pausa el{ $slot2 }{ $pause_day }{ $slot3 }porque pasó 30 días sin usar tu diario.

journal.window.agents.paused.by.owner.details = pausaste{ $slot1 }{ $agent_name }{ $slot2 }el{ $slot3 }{ $pause_day }.

journal.window.agents.permission.kind.glows.description = palabras dichas en voz alta, pensamientos escritos y descripciones de fotogramas de cámara de tus glows. no se incluyen el audio original ni los fotogramas de cámara originales. los resúmenes y las entidades que se basan en tus glows siguen sus propios permisos, incluso cuando glows está desactivado.
journal.window.agents.permission.kind.glows.label = glows

journal.window.agents.permission.kind.home.description = llegadas, salidas, zonas con nombre, puertas, cerraduras, timbres, alarmas y cambios de energía de Home Assistant.

journal.window.agents.permission.kind.home.label = hogar
journal.window.agents.permission.whole.journal.categories = { $categories }{ $slot1 }en tu diario completo

journal.window.agents.status.next.check.at = próxima revisión: { $check_time }.

journal.window.agents.suggestions.agent.disabled = { $agent_name }{ $slot1 }recibe el aviso de que las sugerencias están desactivadas. las que ya están en espera se quedan para que las revises.

journal.window.agents.suggestions.agent.enabled = { $agent_name }{ $slot1 }puede sugerir una corrección cuando algo en tu diario está mal. nada cambia hasta que la aceptes.

journal.window.agents.suggestions.waiting.count = { $quantity ->
        [one] 1 sugerencia de { $agent_name } está en espera
        [many] { $count } sugerencias de { $agent_name } están en espera
       *[other] { $count } sugerencias de { $agent_name } están en espera
    }

journal.window.agents.access.disconnect = desconectar

journal.window.agents.access.revoke = revocar

journal.window.agents.access.this.device = agentes en el mismo dispositivo que tu diario

journal.window.agents.access.your.network = agentes en tu red

journal.window.agents.accessible.name.can.suggest.corrections = puede sugerir correcciones

journal.window.agents.accessible.name.connect.an.agent = conectar un agente

journal.window.agents.accessible.name.how.your.agents.reach.your.journal = cómo tus agentes conectan con tu diario

journal.window.agents.accessible.name.one.request = una solicitud

journal.window.agents.accessible.name.turn.off.agents.on.your.network = desactivar los agentes en tu red

journal.window.agents.accessible.name.what.kinds.of.material = qué tipos de material

journal.window.agents.accessible.name.where.is.this.agent = dónde está este agente

journal.window.agents.accessible.name.which.agent = qué agente

journal.window.agents.button.label.apply = aplicar

journal.window.agents.button.label.bring.my.address.back = recuperar mi dirección

journal.window.agents.button.label.change.what.it.may.see = cambiar lo que puede ver

journal.window.agents.button.label.check = revisar

journal.window.agents.button.label.check.again = revisar de nuevo

journal.window.agents.button.label.close = cerrar

journal.window.agents.button.label.connect.an.agent = conectar un agente

journal.window.agents.button.label.copy = copiar

journal.window.agents.button.label.delete = eliminar

journal.window.agents.button.label.dismiss = descartar

journal.window.agents.button.label.done = listo

journal.window.agents.button.label.keep.it.on = mantenerlo activado

journal.window.agents.button.label.make.a.new.code = crear un código nuevo

journal.window.agents.button.label.make.a.pairing.code = crear un código de vinculación

journal.window.agents.button.label.next = siguiente

journal.window.agents.button.label.not.now = ahora no

journal.window.agents.button.label.remove = quitar

journal.window.agents.button.label.rename = renombrar

journal.window.agents.button.label.replace.certificate.registration = reemplazar el registro del certificado

journal.window.agents.button.label.save = guardar

journal.window.agents.button.label.see.all = ver todo

journal.window.agents.button.label.see.all.its.activity = ver toda su actividad

journal.window.agents.button.label.see.recent.requests = ver solicitudes recientes

journal.window.agents.button.label.set.it.up = configurarlo

journal.window.agents.button.label.set.up.solstone.me = configurar solstone.me →

journal.window.agents.button.label.show.all = mostrar todo

journal.window.agents.button.label.show.older = mostrar anteriores

journal.window.agents.button.label.trust.it.again = confiar de nuevo

journal.window.agents.button.label.try.again = reintentar

journal.window.agents.button.label.turn.it.on = activarlo

journal.window.agents.button.label.turn.off = desactivar

journal.window.agents.button.label.turn.off.solstone.me = desactivar solstone.me

journal.window.agents.byo.dns.copy.caa.missing.caa.record.not.found.yet.dns = el registro CAA todavía no se encuentra. los cambios de DNS pueden tardar unos minutos.

journal.window.agents.byo.dns.copy.cname.this.name.is.a.cname.replace = este nombre es un CNAME. reemplázalo con un registro A para tu servidor.

journal.window.agents.byo.dns.copy.lookup.error.your.journal.couldn.t.check.dns = tu diario no pudo revisar el DNS justo ahora. lo volverá a intentar.

journal.window.agents.byo.dns.copy.lookup.timeout.the.dns.check.took.too.long = la revisión de DNS tardó demasiado. lo intenta de nuevo.

journal.window.agents.byo.dns.copy.no.address.no.a.record.found.yet.dns = el registro A todavía no se encuentra. los cambios de DNS pueden tardar unos minutos.

journal.window.agents.byo.dns.copy.unchecked.not.checked.yet = todavía sin revisar

journal.window.agents.byo.outside.copy.outside.not.ready.your.journal.doesn.t.have.its = tu diario todavía no tiene su certificado.

journal.window.agents.byo.outside.copy.outside.ok.your.address.reaches.your.journal.through = tu dirección conecta con tu diario por tu servidor. esta revisión se hace desde la computadora de tu diario, así que si un agente todavía no conecta, revisa el firewall del servidor.

journal.window.agents.byo.outside.copy.outside.unreachable.your.address.doesn.t.reach.your = tu dirección todavía no conecta con tu diario. revisa que el puerto 443 esté abierto en tu servidor y en el firewall de tu proveedor.

journal.window.agents.byo.outside.copy.outside.wrong.certificate.something.else.answered.at.your.address = otra cosa respondió en tu dirección, no tu diario. revisa que el registro A apunte a tu servidor y que no haya un proxy o CDN delante de él.

journal.window.agents.byo.relay.copy.relay.auth.refused.your.server.didn.t.accept.your = tu servidor no aceptó el inicio de sesión de tu diario. vuelve a pegar el comando en él.

journal.window.agents.byo.relay.copy.relay.connecting.connecting.to.your.server = conectando con tu servidor…

journal.window.agents.byo.relay.copy.relay.forward.refused.your.server.didn.t.let.your = tu servidor no dejó que tu diario usara el puerto 443. puede que otra cosa en él esté usando ese puerto, o el comando no terminó.

journal.window.agents.byo.relay.copy.relay.host.key.your.server.s.identity.changed.since = la identidad de tu servidor cambió desde que tu diario se conectó por última vez. si lo reconstruiste, elige "confiar de nuevo". si no, revisa que la dirección siga siendo la de tu servidor.

journal.window.agents.byo.relay.copy.relay.not.configured.save.your.server.s.address.first = guarda primero la dirección de tu servidor.

journal.window.agents.byo.relay.copy.relay.ok.connected.to.your.server = conectado con tu servidor.

journal.window.agents.byo.unconnected = un agente no lee nada hasta que lo conectas y eliges lo que puede ver.

journal.window.agents.column.heading.type = tipo

journal.window.agents.column.heading.value = valor

journal.window.agents.connection.domain = tu dominio

journal.window.agents.connection.network = tu red

journal.window.agents.connection.this.device = este dispositivo

journal.window.agents.disclosure.label.about.these.addresses = acerca de estas direcciones

journal.window.agents.disclosure.label.about.this.address = acerca de esta dirección

journal.window.agents.disclosure.label.certificate.fingerprint = huella del certificado

journal.window.agents.disclosure.label.forward.port.yourself.instead = reenviar el puerto 443 por tu cuenta, en su lugar

journal.window.agents.disclosure.label.how.this.is.protected = cómo se protege esto

journal.window.agents.disclosure.label.let.an.agent.on.your.network = dejar que un agente en tu red verifique estas direcciones

journal.window.agents.disclosure.label.your.server.and.dns.records = tu servidor y los registros DNS

journal.window.agents.disclosure.label.your.server.uses.another.ssh.port = tu servidor usa otro puerto SSH

journal.window.agents.field.label.agent = agente

journal.window.agents.field.label.from = de

journal.window.agents.field.label.how.it.ended = cómo terminó

journal.window.agents.field.label.ssh.port = puerto SSH

journal.window.agents.field.label.to = a

journal.window.agents.field.label.what.it.did = qué hizo

journal.window.agents.field.label.which.part.of.your.journal = qué parte de tu diario

journal.window.agents.field.label.your.journal.s.address = dirección de tu diario

journal.window.agents.field.label.your.server.s.ipv4.address = la dirección IPv4 de tu servidor

journal.window.agents.lane.byo = tu propio dominio

journal.window.agents.lane.own = el tuyo

journal.window.agents.link.label.continue.to.approve = continuar para aprobar →

journal.window.agents.link.label.download.the.public.ca.certificate = descargar el certificado público de la CA →

journal.window.agents.link.label.manage.solstone.me.in.the.services = administrar solstone.me en el portal de servicios →

journal.window.agents.link.label.open.the.services.portal = abrir el portal de servicios

journal.window.agents.link.label.recent.activity = actividad reciente →

journal.window.agents.link.label.see.what.it.tried = ver qué intentó

journal.window.agents.link.label.tell.support = avisar a soporte ↗

journal.window.agents.message.changing.your.journal.s.address.disconnects = cambiar la dirección de tu diario desconecta a los agentes vinculados en la dirección anterior. ¿continuar?

journal.window.agents.message.it.may.already.be.back.in = puede que ya haya vuelto a tu diario. recarga para revisar.

journal.window.agents.message.it.may.already.be.erased.reload = puede que ya se haya borrado. recarga para revisar.

journal.window.agents.message.it.may.already.be.in.the = puede que ya esté en la papelera. recarga para revisar.

journal.window.agents.message.it.s.back.in.your.journal = volvió a tu diario.

journal.window.agents.message.it.s.in.the.trash.you = está en la papelera. puedes volver a intentarlo desde ahí.

journal.window.agents.message.it.s.still.in.the.trash = sigue en la papelera. puedes volver a intentarlo desde ahí.

journal.window.agents.message.it.s.still.in.your.journal = sigue en tu diario.

journal.window.agents.message.name.this.key = nombrar esta clave

journal.window.agents.message.remove.your.journal.s.address.agents = ¿quitar la dirección de tu diario? los agentes vinculados a través de ella pierden el acceso, aunque vuelvas a agregar la misma dirección.

journal.window.agents.message.replace.this.journal.s.certificate.registration = ¿reemplazar el registro del certificado de este diario? la ruta pública se desactivará y debes publicar un registro CAA nuevo antes de volver a activarla.

journal.window.agents.move.byo.detail = conecta cada uno en tu dominio y quita su conector anterior, luego desactiva solstone.me. mientras está activado, { $slot1 } y Cloudflare, que controlan el nombre solstone.me hoy, podrían en principio hacer las veces de tu diario en esa dirección. { $slot2 } no lo hace.

journal.window.agents.offered.busy = una solicitud para activar solstone.me ya está abierta. termínala o espera a que termine, luego vuelve a intentarlo.

journal.window.agents.operation.busy = la operación ya está en curso

journal.window.agents.option.label.all.agents = todos los agentes

journal.window.agents.option.label.any.tool = cualquier herramienta

journal.window.agents.option.label.any.way = cualquier resultado

journal.window.agents.option.label.only.facets.you.choose = solo las facetas que eliges

journal.window.agents.option.label.your.whole.journal = tu diario completo

journal.window.agents.page.heading.agents = agentes

journal.window.agents.permission.facet.many = { $categories }{ $slot1 }en{ $slot2 }{ $count }{ $slot3 }facetas elegidas

journal.window.agents.permission.facet.one = { $categories }{ $slot1 }en{ $slot2 }{ $count }{ $slot3 }faceta elegida

journal.window.agents.permission.kind.body.description = mediciones, sueño, entrenamientos, sesiones de atención plena y lo que registraste, como comida o síntomas, importados desde apps y dispositivos como Apple Health, Oura o Strava, con sus valores y las notas que escribiste en ellos.

journal.window.agents.permission.kind.body.label = cuerpo

journal.window.agents.permission.kind.calendar.description = eventos de calendarios que conectaste o importaste.

journal.window.agents.permission.kind.calendar.label = calendario

journal.window.agents.permission.kind.documents.description = texto de documentos importados, como PDF y archivos de Word.

journal.window.agents.permission.kind.documents.label = documentos

journal.window.agents.permission.kind.entities.description = personas, lugares y proyectos en tu diario, y lo que tu diario anotó sobre ellos.

journal.window.agents.permission.kind.entities.label = entidades

journal.window.agents.permission.kind.facets.description = descripciones de facetas, actividades, eventos de facetas y resúmenes hechos a partir de otros tipos de tu diario. leer los detalles originales requiere sus propios permisos.

journal.window.agents.permission.kind.facets.label = resúmenes

journal.window.agents.permission.kind.messages.description = texto escrito y enviado en chats y chats de IA importados y en correos que elegiste conservar, y detalles extraídos de ese texto. solo se incluyen los nombres de los adjuntos de correo, sin su contenido. si tu diario no distingue si una conversación fue hablada o escrita, el agente necesita acceso a las transcripciones y a los mensajes para leerla.

journal.window.agents.permission.kind.messages.label = mensajes

journal.window.agents.permission.kind.notes.description = notas que importas, resaltados y notas que guardaron otros agentes.

journal.window.agents.permission.kind.notes.label = notas

journal.window.agents.permission.kind.photos.description = fotos que importas, tanto las imágenes como lo que tu diario describió en ellas.

journal.window.agents.permission.kind.photos.label = fotos

journal.window.agents.permission.kind.places.description = lugares y horas del historial de ubicación de tu diario, con el nivel de detalle que eliges. los lugares que ocultaste quedan afuera.

journal.window.agents.permission.kind.places.label = lugares

journal.window.agents.permission.places.precision.approx.description = nombres de lugares, horas y celdas de una cuadrícula de cerca de 1 km, en lugar de coordenadas exactas.

journal.window.agents.permission.places.precision.approx.label = áreas de ~1 km

journal.window.agents.permission.places.precision.full.description = nombres de lugares, horas y coordenadas exactas de tus lugares, visitas y lecturas de ubicación.

journal.window.agents.permission.places.precision.full.label = ubicaciones exactas

journal.window.agents.permission.places.precision.heading = detalle de ubicación cuando la opción "lugares" está activada

journal.window.agents.permission.places.precision.names.description = nombres de lugares, nombres de áreas y horas, sin coordenadas ni celdas de cuadrícula.

journal.window.agents.permission.places.precision.names.label = solo nombres

journal.window.agents.permission.places.summary = { $label } ({ $precision })

journal.window.agents.permission.kind.profile.pics.description = la imagen que tu diario muestra de una persona. necesita entidades.

journal.window.agents.permission.kind.profile.pics.label = fotos de perfil

journal.window.agents.permission.kind.screenshots.description = este agente puede ver tus capturas de pantalla y pedir una imagen de lo que había en tu pantalla en un momento dado, si tu diario todavía tiene la grabación.

journal.window.agents.permission.kind.screenshots.label = incluir capturas de pantalla

journal.window.agents.permission.kind.screen.text.description = texto y resúmenes de tus pantallas y de la terminal, con horas cuando están disponibles. el texto visible puede incluir contraseñas u otros secretos. lo que dejas fuera de las descripciones de pantalla no se quita de ese texto.

journal.window.agents.permission.kind.screen.text.label = texto de pantalla

journal.window.agents.permission.kind.transcripts.description = palabras dichas en voz alta, detalles sacados de esas palabras y las notas que una app de reuniones guarda con ellas.

journal.window.agents.permission.kind.transcripts.label = transcripciones

journal.window.agents.section.heading.connect.an.agent = conectar un agente

journal.window.agents.section.heading.connect.it.again = conectarlo de nuevo

journal.window.agents.section.heading.earlier.agents = agentes anteriores

journal.window.agents.section.heading.its.activity = su actividad

journal.window.agents.section.heading.its.memories = sus recuerdos

journal.window.agents.section.heading.no.agents.connected.yet = todavía no hay agentes conectados

journal.window.agents.section.heading.nothing.matches.these.filters = nada coincide con estos filtros.

journal.window.agents.section.heading.pause = pausar

journal.window.agents.section.heading.paused = en pausa

journal.window.agents.section.heading.suggestions = sugerencias

journal.window.agents.section.heading.turn.off.agents.on.this.device = ¿desactivar los agentes en la computadora de tu diario?

journal.window.agents.section.heading.turn.off.agents.on.your.network = ¿desactivar los agentes en tu red?

journal.window.agents.section.heading.turn.off.solstone.me = ¿desactivar solstone.me?

journal.window.agents.section.heading.what = qué

journal.window.agents.section.heading.what.happened = qué pasó

journal.window.agents.section.heading.what.it.asked = qué pidió

journal.window.agents.section.heading.what.it.has.asked.for = qué ha pedido

journal.window.agents.section.heading.what.was.released = qué se entregó

journal.window.agents.section.heading.your.agents = tus agentes

journal.window.agents.status.coming.later = más adelante

journal.window.agents.status.couldnt.open = no se pudo abrir

journal.window.agents.status.needs.attention = necesita atención

journal.window.agents.status.needs.setup = necesita configuración

journal.window.agents.status.not.available = no disponible

journal.window.agents.status.not.on = todavía no activado

journal.window.agents.status.not.on.variant2 = no activado

journal.window.agents.status.not.running = no está en ejecución

journal.window.agents.status.not.set.up = sin configurar

journal.window.agents.status.off = desactivado

journal.window.agents.status.offline = sin conexión

journal.window.agents.status.on = activado

journal.window.agents.status.opening = abriendo

journal.window.agents.status.ready.here = listo aquí

journal.window.agents.status.reopening = reabriendo

journal.window.agents.status.setting.up = configurando

journal.window.agents.status.text.activity = actividad

journal.window.agents.status.text.activity.could.not.be.read = no se pudo leer la actividad

journal.window.agents.status.text.agents.could.not.open = no se pudieron abrir los agentes.

journal.window.agents.status.text.an.earlier.agent = un agente anterior

journal.window.agents.status.text.checking = revisando…

journal.window.agents.status.text.couldn.t.finish.turning.on.solstone = no se pudo terminar de activar solstone.me. vuelve a intentarlo.

journal.window.agents.status.text.couldn.t.start.turning.on.solstone = no se pudo empezar a activar solstone.me. vuelve a intentarlo.

journal.window.agents.status.text.enter.your.journal.s.address.first = ingresa primero la dirección de tu diario

journal.window.agents.status.text.nothing.was.released.the.request.was = no se entregó nada. la solicitud estaba permitida, pero no hubo coincidencias en el alcance autorizado.

journal.window.agents.status.text.off = desactivado

journal.window.agents.status.text.off.until.your.journal.s.settings = desactivado hasta que se corrija la configuración de tu diario

journal.window.agents.status.text.on = activado

journal.window.agents.status.text.on.but.it.isn.t.working = activado, pero no funciona

journal.window.agents.status.text.on.but.solstone.me.didn.t = activado, pero solstone.me no aceptó este diario

journal.window.agents.status.text.on.but.something.else.has.the = activado, pero otra cosa tiene la dirección

journal.window.agents.status.text.on.but.this.device.isn.t = activado, pero la computadora de tu diario no está en una red que tu diario pueda usar

journal.window.agents.status.text.on.but.your.journal.can.t = activado, pero tu diario no puede leer las direcciones de su computadora

journal.window.agents.status.text.on.but.your.journal.couldn.t = activado, pero tu diario no pudo abrir sus direcciones

journal.window.agents.status.text.on.but.your.journal.s.certificate = activado, pero el certificado de tu diario no está listo

journal.window.agents.status.text.on.certificate.renewal.overdue = activado, renovación del certificado vencida

journal.window.agents.status.text.on.here.but.solstone.me.isn = activado aquí, pero solstone.me no está activado

journal.window.agents.status.text.on.not.reachable.right.now = activado, no se puede conectar ahora mismo

journal.window.agents.status.text.on.not.reaching.it.right.now = activado, no conecta con él ahora mismo

journal.window.agents.status.text.on.not.running.right.now = activado, no está en ejecución ahora mismo

journal.window.agents.status.text.on.reachable.from.anywhere = activado, se puede conectar desde cualquier lugar

journal.window.agents.status.text.on.reopening.your.journal.s.addresses = activado, reabriendo las direcciones de tu diario

journal.window.agents.status.text.setting.up = configurando

journal.window.agents.status.text.solstone.me.isn.t.on.yet = solstone.me todavía no está activado. termina de activarlo en el portal de servicios y luego actívalo aquí de nuevo.

journal.window.agents.status.text.solstone.me.isn.t.reachable.right = no se puede conectar con solstone.me ahora mismo. tu diario sigue intentándolo por sí solo.

journal.window.agents.status.text.solstone.me.isn.t.working.on = solstone.me no funciona en este diario.

journal.window.agents.status.text.solstone.me.ties.your.address.to = solstone.me vincula tu dirección a otra copia de este diario, así que la dirección sigue desactivada aquí.

journal.window.agents.status.text.that.change.did.not.finish = ese cambio no terminó

journal.window.agents.status.text.the.journal.did.not.return.its = el diario no devolvió el estado de sus agentes.

journal.window.agents.status.text.the.request.was.recorded.but.its = la solicitud se registró, pero su resultado no se confirmó.

journal.window.agents.status.text.the.request.was.recorded.but.its.variant2 = la solicitud se registró, pero su resultado no se confirmó. es posible que el recuerdo ya se haya guardado.

journal.window.agents.status.text.turning.on = activando

journal.window.agents.status.text.what.your.agents.asked.and.how = qué pidieron tus agentes y cómo terminó cada solicitud. registrado en tu diario. el contenido que se entregó no se copia aquí; cada entrada apunta a él.

journal.window.agents.status.text.your.journal.can.t.read.its = tu diario no puede leer su configuración

journal.window.agents.status.turning.on = activando

journal.window.agents.title.couldn.t.move.that.to.the = no se pudo mover eso a la papelera

journal.window.agents.title.delete.this.memory = ¿eliminar este recuerdo?

journal.window.agents.title.erase.this.memory.now = ¿borrar este recuerdo ahora?

journal.window.agents.title.moved.to.the.trash = se movió a la papelera

journal.window.agents.title.your.journal.didn.t.answer = tu diario no respondió

journal.window.agents.trash.copy.agent.read.anything.an.agent.already.read.stays = cualquier cosa que un agente ya leyó se queda con él.

journal.window.agents.trash.copy.back.back = atrás

journal.window.agents.trash.copy.cancel.cancel = cancelar

journal.window.agents.trash.copy.erase.now.erase.now = borrar ahora

journal.window.agents.trash.copy.move.to.trash.move.to.trash = mover a la papelera

journal.window.agents.trash.copy.open.trash.open.trash = abrir la papelera

journal.window.agents.trash.copy.reach.it.leaves.your.journal.now.and = sale de tu diario ahora y no se puede recuperar.

journal.window.agents.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = sale de tu diario ahora y se queda en la papelera. después se borra. puedes recuperarlo hasta entonces.

journal.window.agents.trash.copy.recover.recover = recuperar

journal.window.agents.trash.copy.stays.summaries.made.from.it.elsewhere.in = los resúmenes hechos a partir de esto en otra parte de tu diario no se borran y pueden seguir mencionándolo.

journal.window.agents.trash.copy.stays.summaries.made.from.it.elsewhere.in.variant2 = los resúmenes hechos a partir de esto en otra parte de tu diario se quedan donde están y pueden seguir mencionando esto.

journal.window.agents.visible.text.a.code.is.already.open.but = ya hay un código activo, pero los códigos se muestran una sola vez. crea uno nuevo y luego conecta de nuevo desde tu agente.

journal.window.agents.visible.text.a.domain.or.subdomain.whose.dns = un dominio o subdominio cuyo DNS te deja agregar un registro A y un registro CAA

journal.window.agents.visible.text.a.key.you.created.doesn.t = una clave que creaste no funciona en estas direcciones, así que no le des una a un agente en tu red.

journal.window.agents.visible.text.a.linux.server.on.the.internet = un servidor Linux en internet con una dirección IPv4 pública, un inicio de sesión SSH con permisos de administrador y el puerto 443 abierto. cualquier proveedor sirve.

journal.window.agents.visible.text.a.record.points.at.your.server = El registro A apunta a tu servidor

journal.window.agents.visible.text.a.tunnel.that.ends.https.can = un túnel que termina HTTPS puede leer el tráfico de tu agente y reutilizar su credencial para conectar con tu diario.

journal.window.agents.visible.text.add = Agregar

journal.window.agents.visible.text.add.these.two.records.for = agrega estos dos registros para

journal.window.agents.visible.text.address = dirección

journal.window.agents.visible.text.agents.connected.through.solstone.me.can = los agentes conectados a través de solstone.me no pueden conectar con tu diario mientras solstone.me está desactivado. la dirección y tus agentes se conservan: al volver a activarlo se usa la misma dirección, sin un certificado nuevo mientras el que tienes siga vigente.

journal.window.agents.visible.text.agents.connected.through.solstone.me.stop = los agentes conectados a través de solstone.me dejan de conectar con tu diario en su próxima solicitud.

journal.window.agents.visible.text.agents.on.other.devices.on.your = los agentes en otros dispositivos en tu wifi o VPN pueden usar estas direcciones. usa la que está en la misma red que ese dispositivo. un agente no lee nada hasta que lo conectes con un código de vinculación y elijas lo que puede ver.

journal.window.agents.visible.text.agents.on.the.same.device.as = agentes en el mismo dispositivo que tu diario

journal.window.agents.visible.text.agents.on.this.device.can.t = los agentes en la computadora de tu diario no conectan con tu diario. los que conectaste se conservan, con lo que cada uno puede ver, para cuando reactives esto.

journal.window.agents.visible.text.agents.on.this.device.stop.reaching = los agentes en la computadora de tu diario dejan de conectar con tu diario en unos segundos.

journal.window.agents.visible.text.agents.on.your.network = agentes en tu red

journal.window.agents.visible.text.agents.you.connected.on.your.network = los agentes que conectaste en tu red dejan de conectar con tu diario en unos segundos.

journal.window.agents.visible.text.an.agent.anywhere.test.this.route = un agente en cualquier lugar · prueba esta ruta desde la red del agente

journal.window.agents.visible.text.an.agent.anywhere.through.solstone.me = un agente en cualquier lugar, a través de solstone.me

journal.window.agents.visible.text.an.agent.on.another.device.on = un agente en otro dispositivo en tu wifi o VPN · usa la dirección que está en la misma red que ese dispositivo

journal.window.agents.visible.text.an.agent.that.uses.it.reaches = un agente que la usa conecta con lo que haya ahí, no con tu diario. puede ser un diario de otra cuenta en la computadora de tu diario, o un programa que se hace pasar por tu diario.

journal.window.agents.visible.text.and = y

journal.window.agents.visible.text.any.device.on.a.network.this = cualquier dispositivo en la misma red que la computadora de tu diario puede conectar con ellas, incluso otras personas en el wifi de un café o de un hotel, u otros clientes de un servicio de VPN, pero no el resto de internet.

journal.window.agents.visible.text.both.records.found = se encontraron ambos registros

journal.window.agents.visible.text.can.suggest.corrections = puede sugerir correcciones

journal.window.agents.visible.text.certificates.are.rationed.each.week.and = hay un límite semanal de certificados y ya se alcanzó el de esta semana. tu diario lo vuelve a intentar por sí solo.

journal.window.agents.visible.text.check.the.address.starts.with = revisa que la dirección empiece con

journal.window.agents.visible.text.connect.one.to.let.it.search = conecta un agente para que pueda buscar y leer lo que le permitas de tu diario.

journal.window.agents.visible.text.copied = copiado

journal.window.agents.visible.text.didn.t.expect.that.page.close = ¿no esperabas esa página? ciérrala. no se conecta nada hasta que ingreses el código.

journal.window.agents.visible.text.download.your.journal.s.public.lan = descarga aquí el certificado público de la CA de LAN de tu diario, luego mueve ese archivo a la computadora que ejecuta tu agente. antes de confiar en él ahí, compara su huella SHA-256 con esta:

journal.window.agents.visible.text.eight.random.characters.with.nothing.of = ocho caracteres al azar, sin nada tuyo en ellos. como la dirección obtiene un certificado real, queda escrita en los registros públicos de certificados. ese registro es permanente: permanece aunque desactives solstone.me, y muestra que existió una dirección, no de quién.

journal.window.agents.visible.text.every.connected.agent.can.save.and = cada agente puede guardar y recuperar sus propias notas, sin importar lo que elijas aquí.

journal.window.agents.visible.text.facets = facetas

journal.window.agents.visible.text.finish.turning.it.on.in.the = termina de activarlo en el portal de servicios y tu diario lo detectará por sí solo.

journal.window.agents.visible.text.from.the.device.running.your.journal = desde el dispositivo que ejecuta tu diario

journal.window.agents.visible.text.how.your.agents.reach.your.journal = cómo tus agentes conectan con tu diario

journal.window.agents.visible.text.if.another.device.can.t.reach = si otro dispositivo no conecta con ellas, revisa si el firewall de la computadora de tu diario bloquea las conexiones entrantes.

journal.window.agents.visible.text.if.the.device.running.your.journal = si el dispositivo que ejecuta tu diario puede ejecutar OpenSSH junto con él, reenvía el puerto TCP 443 desde un servidor público que controles a esta dirección, manteniendo intactos los bytes cifrados.

journal.window.agents.visible.text.if.you.haven.t.allowed.solstone = si todavía no has permitido solstone.me para este diario, desactiva solstone.me y vuelve a activarlo para hacerlo. tu diario sigue intentándolo por sí solo, aproximadamente cada cinco minutos.

journal.window.agents.visible.text.if.your.dns.host.s.form = si el formulario de tu host de DNS tiene campos separados, usa flags 0, tag issue y el texto entre las comillas como valor. si ofrece un proxy o una CDN para este nombre, desactívalo. el registro CAA permite que solo tu diario obtenga un certificado para este nombre exacto, aunque quien pueda cambiar el DNS de tu dominio todavía puede obtener uno que lo cubra.

journal.window.agents.visible.text.in.your.agent.add.your.journal = en tu agente, agrega la dirección de tu diario y empieza a conectar.

journal.window.agents.visible.text.it.can.t.read.your.journal = ya no puede leer tu diario. su actividad se queda en tu diario.

journal.window.agents.visible.text.it.hasn.t.tried.to.reach = no ha intentado conectar con tu diario desde entonces.

journal.window.agents.visible.text.it.may.see = puede ver

journal.window.agents.visible.text.it.prints.ready.when.it.s = imprime "ready" cuando termina.

journal.window.agents.visible.text.it.stays.connected.with.its.memories = sigue conectado, con sus recuerdos y lo que puede ver, pero no puede leer tu diario ni usar sus recuerdos hasta que lo reanudes.

journal.window.agents.visible.text.it.works.once.and.expires.after = funciona una vez y vence después de 10 minutos.

journal.window.agents.visible.text.loading.agents = cargando agentes…

journal.window.agents.visible.text.local.address = dirección local

journal.window.agents.visible.text.local.socket = socket local

journal.window.agents.visible.text.make.a.pairing.code.first.your = crea primero un código de vinculación. tu diario deja que un agente empiece a conectar solo mientras hay un código activo.

journal.window.agents.visible.text.none.of.the.ways.an.agent = ninguna de las formas en que un agente puede conectar con tu diario está lista ahora mismo.

journal.window.agents.visible.text.on.a.public.server.you.control = en un servidor público que controles, reenvía el puerto TCP 443 por OpenSSH a este socket en el dispositivo que ejecuta tu diario, manteniendo intactos los bytes cifrados. el proceso SSH debe ejecutarse con la misma cuenta que tu diario.

journal.window.agents.visible.text.on.your.server.paste.this.as = en tu servidor, pega esto como administrador para deshacer la configuración:

journal.window.agents.visible.text.on.your.server.paste.this.as.variant2 = en tu servidor, pega esto como administrador. agrega una cuenta que solo puede hacer pasar las conexiones de tu diario, y permite que los programas del servidor usen el puerto 443 y superiores sin permisos de administrador.

journal.window.agents.visible.text.only.an.agent.on.the.device = solo un agente en el dispositivo que ejecuta tu diario puede usar esta dirección. no lee nada hasta que lo conectes con un código de vinculación y elijas lo que puede ver.

journal.window.agents.visible.text.only.on.the.device.running.your = solo en el dispositivo que ejecuta tu diario

journal.window.agents.visible.text.only.the.first.matching.requests.are = se muestran hasta las primeras 100 solicitudes coincidentes ya halladas. los totales reflejan solo esas.

journal.window.agents.visible.text.paused = en pausa

journal.window.agents.visible.text.pick.where.the.agent.is.first = elige primero dónde está el agente. el código de vinculación solo funciona para el que eliges.

journal.window.agents.visible.text.ready = listo

journal.window.agents.visible.text.socket = socket

journal.window.agents.visible.text.something.else.is.using.this.address = otra cosa está usando esta dirección.

journal.window.agents.visible.text.that.memory.isn.t.in.your = ese recuerdo ya no está en tu diario.

journal.window.agents.visible.text.the.address.and.your.agents.are = la dirección y tus agentes se conservan: al volver a activarlo se usa la misma dirección, sin un certificado nuevo mientras el que tienes siga vigente. su registro público de certificado permanece de todas formas.

journal.window.agents.visible.text.the.address.is.eight.random.characters = la dirección es de ocho caracteres al azar, sin nada tuyo en ellos. como obtiene un certificado real, queda escrita en los registros públicos de certificados. ese registro es permanente, y muestra que existió una dirección, no de quién.

journal.window.agents.visible.text.the.address.s.certificate.is.past = ya pasó el plazo de renovación del certificado de la dirección y todavía no se ha renovado. tu diario sigue intentándolo por sí solo. si el certificado vence antes de que se renueve, los agentes mostrarán una advertencia.

journal.window.agents.visible.text.the.browser.on.that.device.opens = el navegador de ese dispositivo abre la página de tu diario. puede advertir sobre el certificado, a menos que hayas confiado en la CA de LAN de tu diario ahí.

journal.window.agents.visible.text.the.device.running.your.journal.on = tu diario en funcionamiento y en línea cuando tus agentes se conectan

journal.window.agents.visible.text.the.last.code.was.entered.wrong = el último código se ingresó mal demasiadas veces, así que ya no funciona.

journal.window.agents.visible.text.the.ones.you.connected.are.kept = los que conectaste se conservan, con lo que cada uno puede ver, para cuando vuelvas a activar esto. su actividad se queda en tu diario.

journal.window.agents.visible.text.the.open.code.no.longer.works = el código activo ya no funciona. crea uno nuevo para este agente.

journal.window.agents.visible.text.the.part.of.your.journal.that = la parte de tu diario que atiende a los agentes no se ejecuta, así que estas direcciones están cerradas.

journal.window.agents.visible.text.the.part.of.your.journal.that.variant2 = la parte de tu diario que atiende a los agentes no se está ejecutando, así que los agentes en la computadora de tu diario no pueden conectarse con ella.

journal.window.agents.visible.text.the.relay.sol.pbc.runs.sees = el servidor de retransmisión que { $slot1 } ejecuta ve las direcciones de red de cada extremo, cuando se conectan y cuánto pasa. una regla publicada para tu dirección permite que solo tu diario obtenga su certificado, no el servidor de retransmisión. quien controle el nombre solstone.me (hoy, { $slot2 } y Cloudflare) podría cambiar esa regla, obtener un certificado propio y leer lo que leen tus agentes. { $slot3 } no lo hace. un certificado nuevo normalmente aparecería en los registros públicos de certificados. una credencial vista así permitiría que alguien conecte con tu diario hasta que desconectes el agente; una clave que creaste, hasta que la revoques.

journal.window.agents.visible.text.the.server.s.openssh.must.let = el OpenSSH del servidor debe dejar que este reenvío escuche en público en el puerto 443: pon GatewayPorts en yes y usa una cuenta que pueda escuchar en ese puerto.

journal.window.agents.visible.text.these.addresses.can.change.when.this = estas direcciones pueden cambiar si la computadora de tu diario vuelve a conectarse a una red. si una cambia, dale la nueva a tu agente. quizá debas reconectarlo con otro código de vinculación.

journal.window.agents.visible.text.this.address.goes.into.public.certificate = esta dirección queda en los registros públicos de certificados para siempre.

journal.window.agents.visible.text.this.code.is.no.longer.open = este código ya no está activo. si lo ingresaste, termina en la página de tu diario en tu navegador.

journal.window.agents.visible.text.this.device.has.no.local.network = la computadora de tu diario no tiene ahora una dirección de red local o VPN que tu diario pueda usar. tu diario solo usa esas direcciones, no las públicas ni un cable directo entre dos dispositivos. abre sus direcciones por sí solo cuando esa computadora se conecta a una red compatible.

journal.window.agents.visible.text.this.device.isn.t.reaching.solstone = la computadora de tu diario no conecta con solstone.me ahora, así que los agentes no pueden conectar con tu diario por esa vía. tu diario sigue intentándolo solo.

journal.window.agents.visible.text.this.isn.t.available.in.this = esto todavía no está disponible en esta versión de tu diario.

journal.window.agents.visible.text.this.isn.t.available.on.windows = esto todavía no está disponible en windows.

journal.window.agents.visible.text.turn.it.on = activarlo

journal.window.agents.visible.text.turn.this.on.for.agents.on = actívalo para agentes en otros dispositivos de tu wifi o VPN, como Tailscale. mientras esté activo, cualquier dispositivo en la misma red que la computadora de tu diario puede conectarse a sus direcciones, incluso en el wifi de un café u hotel. un agente solo puede leer lo que le permitas después de vincularlo con un código.

journal.window.agents.visible.text.two.records.at.your.dns.host = dos registros en tu host de DNS

journal.window.agents.visible.text.until.it.can.these.addresses.stay = hasta que pueda, estas direcciones siguen cerradas. tus agentes conectados y lo que cada uno puede ver no cambian.

journal.window.agents.visible.text.until.it.can.this.stays.as = hasta que pueda, esto sigue igual y ahora los agentes en la computadora de tu diario no pueden conectar con tu diario. tus agentes conectados y lo que cada uno puede ver no cambian.

journal.window.agents.visible.text.until.this.clears.don.t.enter = hasta que se resuelva, no ingreses códigos de vinculación en páginas que abras desde esta dirección. cierra las que ya estén abiertas.

journal.window.agents.visible.text.waiting.for.you.to.approve.solstone = esperando a que apruebes solstone.me en el portal de servicios. la solicitud sigue abierta unos quince minutos.

journal.window.agents.visible.text.waiting.for.your.agent.this.updates = esperando a tu agente. esto se actualiza cuando se conecta.

journal.window.agents.visible.text.what.you.need = lo que necesitas

journal.window.agents.visible.text.what.your.agents.asked.and.what = qué pidieron tus agentes y qué recibieron. queda registrado en tu diario.

journal.window.agents.visible.text.when.it.s.on.agents.use = cuando está activado, los agentes usan una de estas direcciones:

journal.window.agents.visible.text.where.is.this.agent = ¿dónde está este agente?

journal.window.agents.visible.text.whichever.way.an.agent.uses.it = sea cual sea la forma que use un agente, lee solo lo que le dejas ver.

journal.window.agents.visible.text.you.approve.it.in.the.services = lo apruebas en el portal de servicios y luego se activa aquí.

journal.window.agents.visible.text.you.can.leave.this.page.while = puedes salir de esta página mientras tu diario sigue funcionando. tu diario se vuelve a conectar a tu servidor después de un cambio de red.

journal.window.agents.visible.text.your.browser.opens.your.journal.s = tu navegador abre la página de tu diario.

journal.window.agents.visible.text.your.browser.shows.it.in.the = tu navegador lo muestra en los detalles del certificado.

journal.window.agents.visible.text.your.journal.can.t.read.or = tu diario no puede leer ni crear el certificado de estas direcciones, así que no las ha abierto. sigue intentándolo por su cuenta.

journal.window.agents.visible.text.your.journal.can.t.read.this = tu diario no puede leer las direcciones de red de su computadora ahora, así que no abrió ninguna. sigue intentándolo por su cuenta.

journal.window.agents.visible.text.your.journal.couldn.t.open.its = tu diario no pudo abrir sus direcciones en tu red. sigue intentándolo por su cuenta.

journal.window.agents.visible.text.your.journal.couldn.t.read.its = tu diario no pudo leer sus recuerdos.

journal.window.agents.visible.text.your.journal.couldn.t.read.these = tu diario no pudo leer estos recuerdos.

journal.window.agents.visible.text.your.journal.does.this.itself.you = tu diario hace esto por sí mismo. puedes salir de esta página.

journal.window.agents.visible.text.your.journal.is.always.private.only = tu diario es siempre privado, solo tuyo.

journal.window.agents.visible.text.your.journal.is.asking.solstone.me = tu diario le está pidiendo a solstone.me tu dirección ahora.

journal.window.agents.visible.text.your.journal.is.reopening.its.addresses = tu diario está reabriendo sus direcciones en tu red.

journal.window.agents.visible.text.your.journal.lost.its.certificate.registration = tu diario perdió el registro de su certificado. reemplázalo y luego actualiza el registro CAA con la línea nueva de abajo.

journal.window.agents.visible.text.your.journal.records.each.request.you = tu diario registra cada solicitud. puedes cambiar lo que puede ver el agente o desconectarlo en cualquier momento.

journal.window.agents.visible.text.your.journal.s.address = dirección de tu diario

journal.window.agents.visible.text.your.journal.s.certificate.for.these = el certificado de tu diario para estas direcciones tiene esta huella SHA-256:

journal.window.agents.visible.text.your.journal.s.settings.file.has = el archivo de configuración de tu diario tiene un valor para esto que no entiende, así que lo mantiene desactivado. activar esto reemplaza ese valor.

journal.window.agents.visible.text.your.journal.s.settings.file.has.variant2 = el archivo de configuración de tu diario tiene un valor para esto que tu diario no entiende, así que mantiene fuera a los agentes en la computadora de tu diario. activar esto reemplaza ese valor.

journal.window.agents.visible.text.your.server = tu servidor

journal.window.agents.visible.text.your.solstone.me.address.stays.yours = tu dirección de solstone.me sigue siendo tuya en ambos casos. desactivar el acceso aquí no cambia nada en el portal de servicios. adminístralo ahí. si vuelves, tendrás la misma dirección.

journal.window.agents.visible.text.your.whole.journal.includes.everything.now = tu diario completo incluye lo que hay ahora y lo que se agregue después, incluso las facetas que crees. las facetas elegidas incluyen su contenido nuevo. las facetas que crees después quedan fuera.

journal.window.agents.window.explanation.a.key.you.created.anyone.holding = una clave que creaste. cualquiera que la tenga puede leer lo que la clave permite ver hasta que la pauses o la revoques.

journal.window.agents.window.explanation.a.newer.code.was.made.so = se creó un código más nuevo, así que este ya no funciona. crea uno nuevo aquí y luego conecta de nuevo desde tu agente.

journal.window.agents.window.explanation.add.the.address.where.your.agent = agrega la dirección donde tu agente pide un servidor MCP, luego pídele que se conecte. si ya tiene la dirección, pídele que se conecte de nuevo.

journal.window.agents.window.explanation.agents.anywhere.like.claude.on.the = agentes en todas partes, como ChatGPT y Claude, llegan a tu diario en su dirección por un servidor de retransmisión que { $slot1 } opera para ti.

journal.window.agents.window.explanation.agents.anywhere.reach.your.journal.at = agentes en cualquier lugar conectan con tu diario en una dirección de un dominio que es tuyo.

journal.window.agents.window.explanation.agents.can.reach.your.journal.through = los agentes pueden conectar con tu diario a través de solstone.me.

journal.window.agents.window.explanation.agents.on.this.device.and.anywhere = los agentes en la computadora de tu diario, y en cualquier lugar a través de solstone.me, pueden conectar con tu diario.

journal.window.agents.window.explanation.agents.on.this.device.can.reach = los agentes en la computadora de tu diario pueden conectar con tu diario.

journal.window.agents.window.explanation.agents.on.this.device.can.reach.variant2 = los agentes en la computadora de tu diario pueden conectar con tu diario. solstone.me no funciona en esa computadora.

journal.window.agents.window.explanation.agents.on.this.device.can.reach.variant3 = los agentes en la computadora de tu diario pueden conectar con tu diario. solstone.me no conecta con tu diario ahora mismo.

journal.window.agents.window.explanation.agents.on.this.device.can.t = los agentes en la computadora de tu diario no pueden conectar con tu diario ahora mismo.

journal.window.agents.window.explanation.agents.on.your.network.can.reach = los agentes en tu red pueden conectar con tu diario.

journal.window.agents.window.explanation.anywhere.at.your.own.domain = en cualquier lugar, en tu propio dominio

journal.window.agents.window.explanation.by.default.agents.on.this.device = de forma predeterminada, los agentes en la computadora de tu diario se conectan directo a tu diario. los de tu wifi o VPN también pueden si activas esa opción.

journal.window.agents.window.explanation.checking.your.address.from.the.outside = revisando tu dirección desde fuera

journal.window.agents.window.explanation.choose.what.the.agent.may.see = elige lo que el agente puede ver, ingresa el código en esa página y conecta.

journal.window.agents.window.explanation.clear.the.socket.problem = resolver el problema del socket

journal.window.agents.window.explanation.connect.an.agent.again = conectar un agente de nuevo

journal.window.agents.window.explanation.connected.to.your.server = conectado con tu servidor

journal.window.agents.window.explanation.connecting.to.the.relay = conectando con el servidor de retransmisión

journal.window.agents.window.explanation.delete.the.a.record.at.your = elimina primero el registro A en tu host de DNS, luego el registro CAA, o los dos juntos. no dejes el registro A apuntando a un servidor que ya no tienes.

journal.window.agents.window.explanation.getting.a.certificate.for.it.its = obteniendo un certificado para la dirección (menos de un minuto)

journal.window.agents.window.explanation.getting.the.certificate.its.key.never = obteniendo el certificado

journal.window.agents.window.explanation.getting.your.journal.its.address = obteniendo la dirección de tu diario

journal.window.agents.window.explanation.in.claude.add.the.address.as = en Claude, agrega la dirección como un conector personalizado y luego conéctalo.

journal.window.agents.window.explanation.in.claude.if.solstone.is.in = en Claude, elige solstone en el directorio de conectores y conéctalo. si no lo ves ahí, agrega la dirección como un conector personalizado y luego conéctalo.

journal.window.agents.window.explanation.neither.way.is.on.right.now = ninguna de las dos está activada ahora mismo.

journal.window.agents.window.explanation.none.of.its.memories.are.left = no queda ninguno de sus recuerdos en tu diario.

journal.window.agents.window.explanation.nothing.until.you.choose = nada hasta que elijas

journal.window.agents.window.explanation.on.another.device.on.your.wifi = en otro dispositivo en tu wifi o VPN

journal.window.agents.window.explanation.on.bringing.your.address.back = activado, recuperando tu dirección

journal.window.agents.window.explanation.on.the.device.running.your.journal = en el dispositivo que ejecuta tu diario

journal.window.agents.window.explanation.on.waiting.for.you = activado, esperándote

journal.window.agents.window.explanation.operated.by.sol.pbc = operado por { $slot1 }

journal.window.agents.window.explanation.paired.in.your.browser.it.can = vinculado en tu navegador. puede leer lo que puede ver hasta que lo pauses o lo desconectes. si pasa 30 días sin usar tu diario, queda en pausa hasta que lo reanudes.

journal.window.agents.window.explanation.paused.after.days.unused = en pausa después de 30 días sin uso

journal.window.agents.window.explanation.sol.pbc.is.never.in.the = { $slot1 } nunca está en la ruta

journal.window.agents.window.explanation.something.else.is.using.it = otra cosa la está usando

journal.window.agents.window.explanation.something.else.on.this.device.is = otra cosa en la computadora de tu diario está usando la dirección de tu diario para agentes.

journal.window.agents.window.explanation.something.else.on.this.device.is.variant2 = otra cosa en la computadora de tu diario está usando una de las direcciones de tu diario para agentes en tu red.

journal.window.agents.window.explanation.the.device.running.your.journal = el dispositivo que ejecuta tu diario

journal.window.agents.window.explanation.the.local.address.is.in.use = la dirección local está en uso o reservada. libérala antes de volver a intentarlo.

journal.window.agents.window.explanation.this.code.expired.before.an.agent = este código venció antes de que un agente lo usara. crea uno nuevo y luego conecta de nuevo desde tu agente.

journal.window.agents.window.explanation.this.code.was.entered.wrong.too = este código se ingresó mal demasiadas veces, así que ya no funciona. crea uno nuevo y luego conecta de nuevo desde tu agente.

journal.window.agents.window.explanation.this.isn.t.available.in.this = esto todavía no está disponible en esta versión de tu diario.

journal.window.agents.window.explanation.this.isn.t.available.on.windows = esto todavía no está disponible en windows.

journal.window.agents.window.explanation.this.memory.couldn.t.be.read = no se pudo leer este recuerdo.

journal.window.agents.window.explanation.turn.off.agents.on.this.device = desactivar los agentes en la computadora de tu diario

journal.window.agents.window.explanation.use.this.address.only.for.an = usa esta dirección solo para un agente en el dispositivo que ejecuta tu diario. para un agente en otro dispositivo, activa los agentes en tu red y usa una dirección de red.

journal.window.agents.window.explanation.your.journal.couldn.t.read.all = tu diario no pudo leer todos estos. los otros están abajo.

journal.window.agents.window.explanation.your.journal.couldn.t.read.these = tu diario no pudo leer estos recuerdos.

journal.window.agents.window.explanation.your.journal.holds.its.own.private = tu diario tiene su propia clave privada. el servidor de retransmisión pasa bytes cifrados que no puede leer. { $slot1 } ve que hubo una conexión cifrada.

journal.window.agents.window.explanation.your.journal.s.addresses.on.your = las direcciones de tu diario en tu red no están abiertas ahora mismo.

journal.window.agents.window.explanation.your.server.s.public.ipv4.address = la dirección IPv4 pública de tu servidor

journal.window.agents.window.state.text.already.stored = ya guardado

journal.window.agents.window.state.text.an.earlier.agent = un agente anterior

journal.window.agents.window.state.text.another.address = otra dirección

journal.window.agents.window.state.text.another.agent = otro agente

journal.window.agents.window.state.text.anywhere.through.solstone.me = en cualquier lugar a través de solstone.me

journal.window.agents.window.state.text.both.records.found = se encontraron ambos registros

journal.window.agents.window.state.text.change.address = cambiar dirección

journal.window.agents.window.state.text.closed.here = cerrado aquí

journal.window.agents.window.state.text.couldn.t.complete = no se pudo completar

journal.window.agents.window.state.text.disconnect.agent = desconectar agente

journal.window.agents.window.state.text.listening.here = aceptando conexiones aquí

journal.window.agents.window.state.text.no.address.yet = todavía no hay dirección

journal.window.agents.window.state.text.not.checked.yet = todavía sin revisar

journal.window.agents.window.state.text.not.ready.yet = todavía no está listo

journal.window.agents.window.state.text.nothing.matched = nada coincidió

journal.window.agents.window.state.text.original.deleted = original eliminado

journal.window.agents.window.state.text.paused.by.you = pausado por ti

journal.window.agents.window.state.text.remove.address = quitar dirección

journal.window.agents.window.state.text.replace.registration = reemplazar registro

journal.window.agents.window.state.text.revoke.key = revocar clave

journal.window.agents.window.state.text.save.name = guardar nombre

journal.window.agents.window.state.text.unknown.ending = final desconocido

journal.window.agents.window.state.text.your.server = tu servidor

journal.window.stats.backlog.action.contrast = "procesar ahora" termina el trabajo pendiente. "rehacer los textos" vuelve a escribir los resúmenes del día.

journal.window.stats.backlog.older.audio.count = { $quantity ->
    [one] { $count } segmento de audio anterior a los últimos 30 días todavía está en espera de transcripción.
    [many] { $count } segmentos de audio anteriores a los últimos 30 días todavía están en espera de transcripción.
   *[other] { $count } segmentos de audio anteriores a los últimos 30 días todavía están en espera de transcripción.
    }

journal.window.stats.backlog.redo.cancel = dejar como está

journal.window.stats.backlog.redo.confirm.day = ¿rehacer los textos de este día ({ $day })? tus grabaciones, transcripciones, etiquetas de hablantes y ediciones guardadas quedan intactas. esto reescribe las actividades, experiencias, resúmenes y el resumen diario de ese día con el modelo que elegiste.

journal.window.stats.backlog.redo.confirm.day.own.key = ¿rehacer los textos de este día ({ $day })? tus grabaciones, transcripciones, etiquetas de hablantes y ediciones guardadas quedan intactas. esto reescribe las actividades, experiencias, resúmenes y el resumen diario de ese día con el modelo que elegiste, lo que puede generar cargos de tu proveedor.

journal.window.stats.backlog.remaining.count = { $quantity ->
    [one] { $count } paso restante
    [many] { $count } pasos restantes
   *[other] { $count } pasos restantes
    }

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
    [one] { $count } actividad no pudo terminar el procesamiento. más antiguo: { $oldest_day } →
    [many] { $count } actividades no pudieron terminar el procesamiento. más antiguo: { $oldest_day } →
   *[other] { $count } actividades no pudieron terminar el procesamiento. más antiguo: { $oldest_day } →
    }

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
    [one] una actividad de { $oldest_day } no pudo terminar el procesamiento →
    [many] { $count } actividades de { $oldest_day } no pudieron terminar el procesamiento →
   *[other] { $count } actividades de { $oldest_day } no pudieron terminar el procesamiento →
    }

journal.window.stats.chart.categories.caption = { $day }: { $total } ({ $categories })

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.hours.caption = { $day }: { $total }h (audio: { $audio }h, pantalla: { $screen }h)

journal.window.stats.chart.hours.caption.disk = { $day }: { $total }h (audio: { $audio }h, pantalla: { $screen }h), disco: { $storage }

journal.window.stats.chart.hours.tip = { $day } - Audio: { $audio }h, Pantalla: { $screen }h

journal.window.stats.chart.hours.tip.disk = { $day } - Audio: { $audio }h, Pantalla: { $screen }h, Disco: { $storage }

journal.window.stats.chart.hours.value = { $hours } h

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.other = otras

journal.window.stats.empty.processing.link = { $heading_start }todavía no hay estadísticas. { $heading_end }revisa el estado del procesamiento en { $health_start }estado{ $health_end }.

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · sin actividad

journal.window.stats.heatmap.narrow.peak.both = tu hora más ocupada es alrededor de { $weekday_hour } entre semana y alrededor de { $weekend_hour } los fines de semana. la cuadrícula hora por hora necesita una pantalla más ancha.

journal.window.stats.heatmap.narrow.peak.weekday = tu hora más ocupada es alrededor de { $weekday_hour } entre semana. la cuadrícula hora por hora necesita una pantalla más ancha.

journal.window.stats.heatmap.narrow.peak.weekend = tu hora más ocupada es alrededor de { $weekend_hour } los fines de semana. la cuadrícula hora por hora necesita una pantalla más ancha.

journal.window.stats.progress.count.pending = { $quantity ->
    [one] { $count } pendiente
    [many] { $count } pendientes
   *[other] { $count } pendientes
    }

journal.window.stats.progress.count.processed = { $quantity ->
    [one] { $count } procesado
    [many] { $count } procesados
   *[other] { $count } procesados
    }

journal.window.stats.read.failure.retry = no se pudieron cargar las estadísticas. vuelve a intentarlo para actualizar esta vista. { $retry_start }reintentar{ $retry_end }

journal.window.stats.refresh.checked = se revisó justo ahora

journal.window.stats.schema.regeneration.admin = estas estadísticas se generaron con un formato anterior. abre la terminal de administración desde el menú journal de la app del diario, en la mac donde se ejecuta tu diario, y ejecuta { $command } para regenerarlas.

journal.window.stats.schema.regeneration.terminal = estas estadísticas se generaron con un formato anterior. ejecuta { $command } para regenerar.

journal.window.stats.tokens.cached.count = { $quantity ->
    [one] { $count } en caché
    [many] { $count } en caché
   *[other] { $count } en caché
    }

journal.window.stats.tokens.request.count = { $quantity ->
    [one] { $count } solicitud
    [many] { $count } solicitudes
   *[other] { $count } solicitudes
    }

journal.window.stats.tokens.rollup.count = { $quantity ->
    [one] { $day }: { $count } token
    [many] { $day }: { $count } tokens
   *[other] { $day }: { $count } tokens
    }

journal.window.stats.tokens.token.count = { $quantity ->
    [one] { $count } token
    [many] { $count } tokens
   *[other] { $count } tokens
    }

journal.window.thinking.accessible.name.provider = proveedor

journal.window.thinking.accessible.name.provider.choices = opciones de proveedor

journal.window.thinking.accessible.name.show.the.last = intervalo de tiempo

journal.window.thinking.accessible.name.thinking.options = opciones de razonamiento

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = gráfico de pensamientos por hora. usa las teclas de flecha para leer cada barra.

journal.window.thinking.brain.action.local.setup = abrir la configuración local

journal.window.thinking.brain.action.open.thinking = abrir el razonamiento

journal.window.thinking.brain.age.d = { $age } d

journal.window.thinking.brain.age.h = { $age } h

journal.window.thinking.brain.age.m = { $age } min

journal.window.thinking.brain.age.s = { $age } s

journal.window.thinking.brain.cant.run.local = la computadora donde está tu diario no puede ejecutar el razonamiento local

journal.window.thinking.brain.register.mismatch = la medición del servicio{ $slot1 }{ $register }{ $slot2 }no coincide con su valor publicado

journal.window.thinking.brain.unsupported = el procesamiento confidencial todavía no está en windows

journal.window.thinking.budget.choice.tokens = { $token_budget } tokens

journal.window.thinking.budget.endpoint.current = espacio de razonamiento { $token_budget }

journal.window.thinking.budget.key.current = presupuesto de razonamiento { $token_budget }

journal.window.thinking.button.label.cancel = cancelar

journal.window.thinking.button.label.check.again = revisar de nuevo

journal.window.thinking.button.label.check.setup = revisar la configuración →

journal.window.thinking.button.label.check.this.key = revisar esta clave →

journal.window.thinking.button.label.choose.claude = elegir Claude

journal.window.thinking.button.label.choose.gemini = elegir Gemini

journal.window.thinking.button.label.choose.gpt = elegir GPT

journal.window.thinking.button.label.clear.endpoint = borrar endpoint

journal.window.thinking.button.label.clear.key = borrar clave

journal.window.thinking.button.label.close = cerrar

journal.window.thinking.button.label.days = 7 días

journal.window.thinking.button.label.days.variant2 = 30 días

journal.window.thinking.button.label.hours = 24 horas

journal.window.thinking.button.label.instructions = instrucciones

journal.window.thinking.button.label.output = salida

journal.window.thinking.button.label.run.log = registro de la ejecución

journal.window.thinking.button.label.runs = ejecuciones

journal.window.thinking.button.label.save.endpoint = guardar endpoint

journal.window.thinking.button.label.setup = configuración

journal.window.thinking.button.label.thinking = ‹ razonamiento

journal.window.thinking.button.label.thoughts.per.hour = pensamientos por hora

journal.window.thinking.button.label.try.again = vuelve a intentarlo

journal.window.thinking.button.label.try.starting.local.again = volver a iniciar el razonamiento local

journal.window.thinking.button.label.turn.on.local = activar el razonamiento local

journal.window.thinking.byo.clear.key.confirm.action = borrar clave

journal.window.thinking.byo.clear.key.confirm.body = borra de tu diario la clave guardada de { $provider } y pausa el razonamiento nuevo hasta que agregues una clave o elijas otra configuración. todo lo que ya está en tu diario queda intacto. esto no revoca la clave en { $provider }.

journal.window.thinking.byo.clear.key.confirm.cancel = conservar clave

journal.window.thinking.byo.clear.key.confirm.title = ¿borrar tu clave de { $provider }?

journal.window.thinking.chatgpt.account.signed.in = sesión iniciada en ChatGPT como { $account_email }

journal.window.thinking.chatgpt.signout.confirm.action = cerrar sesión

journal.window.thinking.chatgpt.signout.confirm.body = pausa el razonamiento hasta que vuelvas a iniciar sesión o elijas otra configuración. tu vínculo con ChatGPT queda listo para volver a iniciar sesión y todo lo que ya está en tu diario queda intacto.

journal.window.thinking.chatgpt.signout.confirm.cancel = mantener la sesión abierta

journal.window.thinking.chatgpt.signout.confirm.title = ¿cerrar sesión en ChatGPT?

journal.window.thinking.chatgpt.unlink.confirm.action = desvincular cuenta

journal.window.thinking.chatgpt.unlink.confirm.body = pausa el razonamiento y desvincula tu cuenta de ChatGPT de inmediato, aunque te detengas antes de volver a iniciar sesión. usa "cerrar sesión" para conservar el vínculo y poder volver a iniciar sesión.

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = desvincula tu cuenta de ChatGPT de inmediato, aunque te detengas antes de volver a iniciar sesión. usa "cerrar sesión" para conservar el vínculo y poder volver a iniciar sesión.

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = desvincula tu cuenta de ChatGPT de inmediato, aunque te detengas antes de volver a iniciar sesión.

journal.window.thinking.chatgpt.unlink.confirm.cancel = mantener la vinculación

journal.window.thinking.chatgpt.unlink.confirm.title = ¿desvincular esta cuenta de ChatGPT?

journal.window.thinking.column.heading.hour = hora

journal.window.thinking.column.heading.older.days = días anteriores

journal.window.thinking.column.heading.recent.days = días recientes

journal.window.thinking.column.heading.thoughts = pensamientos

journal.window.thinking.confidential.attestation.checked = procesamiento confidencial listo · accesible (última revisión: { $checked_at })

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = el razonamiento nuevo vuelve a tu cuenta de ChatGPT y la transcripción de audio vuelve a la computadora de tu diario cuando esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.chatgpt.no.speech = el razonamiento nuevo vuelve a tu cuenta de ChatGPT. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = el razonamiento nuevo vuelve a tu cuenta de ChatGPT y la transcripción de audio se pausa hasta que el procesamiento confidencial vuelva a estar activado o esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.endpoint.local.speech = el razonamiento nuevo vuelve a tu endpoint personalizado y la transcripción de audio vuelve a la computadora de tu diario cuando esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.endpoint.no.speech = el razonamiento nuevo vuelve a tu endpoint personalizado. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.endpoint.pause.speech = el razonamiento nuevo vuelve a tu endpoint personalizado y la transcripción de audio se pausa hasta que el procesamiento confidencial vuelva a estar activado o esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.key.local.speech = el razonamiento nuevo vuelve a usar tu clave de { $provider } y la transcripción de audio vuelve a la computadora de tu diario cuando esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.key.no.speech = el razonamiento nuevo vuelve a usar tu clave de { $provider }. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.key.pause.speech = el razonamiento nuevo vuelve a usar tu clave de { $provider } y la transcripción de audio se pausa hasta que el procesamiento confidencial vuelva a estar activado o esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.local.local.speech = el razonamiento nuevo vuelve a tu modelo local y la transcripción de audio vuelve a la computadora de tu diario cuando esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.local.no.speech = el razonamiento nuevo vuelve a tu modelo local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.local.pause.speech = el razonamiento nuevo vuelve a tu modelo local y la transcripción de audio se pausa hasta que el procesamiento confidencial vuelva a estar activado o esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.pause.local.speech = el razonamiento nuevo se pausa hasta que elijas otra forma de razonar y la transcripción de audio vuelve a la computadora de tu diario cuando esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.pause.no.speech = el razonamiento nuevo se pausa hasta que elijas otra forma de razonar. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.pause.pause.speech = el razonamiento nuevo se pausa hasta que elijas un modelo o vuelvas a activar el procesamiento confidencial. la transcripción de audio se pausa hasta que el procesamiento confidencial vuelva a estar activado o esté disponible el reconocimiento de voz local. todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.confirm.action.endpoint = desactivar y usar endpoint personalizado

journal.window.thinking.confidential.off.confirm.action.local = desactivar y usar modelo local

journal.window.thinking.confidential.off.confirm.action.pause = desactivar y pausar el razonamiento

journal.window.thinking.confidential.off.confirm.action.provider = desactivar y usar { $provider }

journal.window.thinking.confidential.off.confirm.keep = mantenerlo activado

journal.window.thinking.confidential.off.confirm.title = ¿desactivar el procesamiento confidencial?

journal.window.thinking.confidential.off.receipt.chatgpt = el procesamiento confidencial está desactivado. el razonamiento nuevo usa tu cuenta de ChatGPT.

journal.window.thinking.confidential.off.receipt.endpoint = el procesamiento confidencial está desactivado. el razonamiento nuevo usa tu endpoint personalizado.

journal.window.thinking.confidential.off.receipt.key = el procesamiento confidencial está desactivado. el razonamiento nuevo usa tu clave de { $provider }.

journal.window.thinking.confidential.off.receipt.local = el procesamiento confidencial está desactivado. el razonamiento nuevo usa tu modelo local.

journal.window.thinking.confidential.off.receipt.pause = el procesamiento confidencial está desactivado. el razonamiento queda en pausa hasta que elijas un modelo.

journal.window.thinking.confidential.open.portal = abrir el portal de servicios

journal.window.thinking.confidential.setup.status.heading = estado

journal.window.thinking.confidential.setup.trust.heading = cómo se manejan tus datos

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = se alcanzó un límite de uso de ChatGPT. revisa el uso y los límites de la app en la configuración de ChatGPT.

journal.window.thinking.copy.a.model.is.running.on.your = hay un modelo en ejecución en la computadora de tu diario.

journal.window.thinking.copy.a.model.on.your.device = un modelo en tu dispositivo

journal.window.thinking.copy.a.provider = un proveedor

journal.window.thinking.copy.a.saved.key = una clave guardada

journal.window.thinking.copy.active = activo

journal.window.thinking.copy.another.sign.in.finished.first = otro acceso terminó primero.

journal.window.thinking.copy.any.openai.compatible.url.your.server = cualquier URL compatible con OpenAI. tu servidor, tus reglas.

journal.window.thinking.copy.available = disponible

journal.window.thinking.copy.bring.your.own.model.sol.pbc = usa tu propio modelo. { $slot1 } nunca interviene en la conexión. tu clave o tu acceso se queda en tu diario.

journal.window.thinking.copy.can.t.reach.confidential.processing.right = no se puede conectar con el procesamiento confidencial ahora mismo. no se está enviando nada.

journal.window.thinking.copy.can.t.verify = no se puede verificar

journal.window.thinking.copy.cancel = cancelar

journal.window.thinking.copy.changing = cambiando

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = ChatGPT ya no acepta el acceso de este diario. empieza de nuevo con ChatGPT.

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = inicia sesión con ChatGPT. esta página sigue por su cuenta en cuanto inicies sesión.

journal.window.thinking.copy.check = Revisar

journal.window.thinking.copy.check.again = revisar de nuevo

journal.window.thinking.copy.check.again.before.changing.local.setup = revisa de nuevo antes de cambiar la configuración local.

journal.window.thinking.copy.check.this.key = revisar esta clave →

journal.window.thinking.copy.checking = revisando

journal.window.thinking.copy.checking.local.setup = revisando la configuración local

journal.window.thinking.copy.checking.the.hardware = revisando el hardware…

journal.window.thinking.copy.checking.the.model.before.using.it = revisando el modelo antes de usarlo.

journal.window.thinking.copy.checking.the.selected.model.and.your = revisando el modelo seleccionado y la computadora de tu diario.

journal.window.thinking.copy.claude.key = Clave de Claude

journal.window.thinking.copy.clear.key = Borrar clave

journal.window.thinking.copy.confidential.processing = procesamiento confidencial

journal.window.thinking.copy.confidential.processing.is.available = el procesamiento confidencial está disponible.

journal.window.thinking.copy.confidential.processing.isn.t.active.for = el procesamiento confidencial ya no está activo para tu acceso, así que tu diario no está enviando tu razonamiento ahí. el portal de servicios muestra cómo recuperarlo, y tu diario lo retoma solo.

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = el procesamiento confidencial todavía no está activado. termina de activarlo en el portal de servicios, y tu diario lo completa por su cuenta mientras sigue en espera.

journal.window.thinking.copy.continue.with.chatgpt = Continuar con ChatGPT

journal.window.thinking.copy.correct.the.local.file.access.problem = corrige el problema de acceso a archivos locales y luego revisa de nuevo.

journal.window.thinking.copy.couldn.t.check = no se pudo revisar

journal.window.thinking.copy.couldn.t.check.gpu.memory = no se pudo revisar la memoria de la GPU

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = no se pudo revisar la memoria de la GPU en la computadora de tu diario.

journal.window.thinking.copy.couldn.t.check.local.setup = no se pudo revisar la configuración local

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = no se pudo revisar tu acceso de ChatGPT. recarga esta página para revisar de nuevo.

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = no se pudo confirmar que el procesamiento local se detuvo. va a seguir revisando de forma segura.

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = no se pudo encontrar una GPU admitida para el razonamiento local.

journal.window.thinking.copy.couldn.t.finish = no se pudo terminar

journal.window.thinking.copy.couldn.t.finish.the.download.for = no se pudo terminar la descarga para el razonamiento local. vuelve a intentarlo.

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = no se pudieron cargar tus modelos de ChatGPT. recarga esta página para intentarlo de nuevo.

journal.window.thinking.copy.couldn.t.reach.the.endpoint = no se pudo conectar con el endpoint

journal.window.thinking.copy.couldn.t.reach.your.journal.just = no se pudo conectar con tu diario ahora mismo. se sigue revisando…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = no se pudo leer la memoria de la GPU en la computadora de tu diario. intenta revisar de nuevo en un momento.

journal.window.thinking.copy.couldn.t.refresh.the.local.status = no se pudo actualizar el estado local. no se iniciará otro proceso hasta que haya un resultado de la revisión.

journal.window.thinking.copy.couldn.t.save.that.choice.try = no se pudo guardar esa elección. vuelve a intentarlo en un momento.

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = no se pudo cerrar sesión en ChatGPT. vuelve a intentarlo en un momento.

journal.window.thinking.copy.couldn.t.start.signing.in.try = no se pudo empezar a iniciar sesión. vuelve a intentarlo en un momento.

journal.window.thinking.copy.couldn.t.tell.why.local.setup = no se pudo saber por qué se detuvo la configuración local. revisa la consola de diagnóstico para ver los detalles.

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = no se pudo verificar el servicio. no se está enviando nada.

journal.window.thinking.copy.default = predeterminado

journal.window.thinking.copy.downloading = descargando

journal.window.thinking.copy.finish.signing.in = terminar de iniciar sesión

journal.window.thinking.copy.finish.signing.in.with.chatgpt = terminar de iniciar sesión con ChatGPT

journal.window.thinking.copy.finish.turning.it.on.in.your = termina de activarlo en tu navegador

journal.window.thinking.copy.finishing.the.local.change = terminando el cambio local

journal.window.thinking.copy.gemini.key = Clave de Gemini

journal.window.thinking.copy.get.a.key = obtener una clave ↗

journal.window.thinking.copy.gpt.key = Clave de GPT

journal.window.thinking.copy.holding = reteniendo

journal.window.thinking.copy.how.it.works = cómo funciona

journal.window.thinking.copy.if.it.keeps.failing.start.over = si sigue fallando, empieza de nuevo con ChatGPT.

journal.window.thinking.copy.install = Instalar

journal.window.thinking.copy.install.local.model = instalar el modelo local

journal.window.thinking.copy.installation.cancelled = instalación cancelada

journal.window.thinking.copy.installation.stopped = instalación detenida

journal.window.thinking.copy.installing = instalando

journal.window.thinking.copy.it.didn.t.accept.the.key = no aceptó la clave

journal.window.thinking.copy.it.didn.t.answer.in.time = no respondió a tiempo

journal.window.thinking.copy.it.rejected.the.request = rechazó la solicitud

journal.window.thinking.copy.it.sent.back.nothing.usable = no devolvió nada utilizable

journal.window.thinking.copy.it.will.start.when.your.journal = va a iniciar cuando la computadora de tu diario esté lista.

journal.window.thinking.copy.leave.room.for.the.model.to = deja espacio para que el modelo razone

journal.window.thinking.copy.let.the.model.think.longer.before = deja que el modelo razone más tiempo antes de responder

journal.window.thinking.copy.loading = cargando...

journal.window.thinking.copy.local = local

journal.window.thinking.copy.local.couldn.t.finish.changing.state = no se completó el cambio de estado del razonamiento local

journal.window.thinking.copy.local.setup.didn.t.finish = la configuración local no terminó

journal.window.thinking.copy.local.setup.stopped.before.it.finished = la configuración local se detuvo antes de terminar.

journal.window.thinking.copy.local.status.can.t.be.confirmed = no se puede confirmar el estado local

journal.window.thinking.copy.local.status.can.t.be.read = no se puede leer el estado local

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = no se pudo actualizar el estado local

journal.window.thinking.copy.local.thinking.couldn.t.start = el razonamiento local no pudo iniciar

journal.window.thinking.copy.local.thinking.is.ready = el razonamiento local está listo

journal.window.thinking.copy.local.thinking.is.recovering = el razonamiento local se está recuperando

journal.window.thinking.copy.local.thinking.is.still.running = el razonamiento local sigue en ejecución

journal.window.thinking.copy.local.thinking.is.waiting = el razonamiento local está en espera

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = el razonamiento local necesita una GPU compatible con al menos 6 GB de memoria de GPU.

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = el razonamiento local necesita hardware admitido donde vive tu diario.

journal.window.thinking.copy.local.thinking.ran.out.of.memory = el razonamiento local se quedó sin memoria

journal.window.thinking.copy.local.thinking.will.stay.in.your = el razonamiento local se quedará en tu diario una vez que termine la configuración.

journal.window.thinking.copy.local.variant2 = Local

journal.window.thinking.copy.manage.chatgpt = administrar ChatGPT

journal.window.thinking.copy.manage.usage = Administrar el uso

journal.window.thinking.copy.manage.usage.variant2 = Administrar el uso ↗

journal.window.thinking.copy.model.id = id del modelo

journal.window.thinking.copy.needs.attention = necesita atención

journal.window.thinking.copy.no.content.is.retained.no.human = no se retiene contenido · ninguna persona lo revisa · nada se usa para entrenar

journal.window.thinking.copy.not.on.your.journal.s.computer = ¿no estás en la computadora de tu diario?

journal.window.thinking.copy.not.ready = no está listo

journal.window.thinking.copy.not.thinking.yet = todavía no razona

journal.window.thinking.copy.now = ahora

journal.window.thinking.copy.on = activado

journal.window.thinking.copy.on.needs.a.check = activado, necesita una revisión

journal.window.thinking.copy.open.the.chatgpt.tab.again = volver a abrir ChatGPT

journal.window.thinking.copy.open.the.services.portal = abrir el portal de servicios

journal.window.thinking.copy.openai.will.see.the.parts.of = OpenAI verá las partes de tu diario que se usen para el procesamiento.

journal.window.thinking.copy.opening.your.browser.to.confirm = abriendo tu navegador para confirmar…

journal.window.thinking.copy.operated.by.sol.pbc = operado por { $slot1 }

journal.window.thinking.copy.pair.a.device = vincular un dispositivo

journal.window.thinking.copy.pick.a.model.first = elige un modelo primero.

journal.window.thinking.copy.pick.another.provider = elegir otro proveedor

journal.window.thinking.copy.pick.your.provider = elegir tu proveedor

journal.window.thinking.copy.point.processing.at.your.own.endpoint = usar tu propio endpoint para el procesamiento

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = primero se revisa que el endpoint funcione. si no responde, lo verás. nunca se recurre a otro proveedor sin avisarte.

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = el procesamiento se hace en el endpoint que configuraste. tu servidor, tus reglas

journal.window.thinking.copy.processing.with = procesando con

journal.window.thinking.copy.recovering = recuperando

journal.window.thinking.copy.refresh = Actualizar

journal.window.thinking.copy.remember.this.model = recordar este modelo

journal.window.thinking.copy.resolving = resolviendo

journal.window.thinking.copy.retrying = reintentando

journal.window.thinking.copy.runs.right.on.your.journal.s = se ejecuta en la computadora de tu diario. nada sale de ahí para procesarse

journal.window.thinking.copy.save.key = Guardar clave

journal.window.thinking.copy.saved = guardado

journal.window.thinking.copy.setting.up = configurando

journal.window.thinking.copy.sign.in.didn.t.finish.continue = el inicio de sesión quedó incompleto. continúa con ChatGPT para reintentar.

journal.window.thinking.copy.sign.in.didn.t.finish.in = se agotó el tiempo para iniciar sesión. continúa con ChatGPT para reintentar.

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = iniciaste sesión, pero falta el permiso para que solstone use ChatGPT. continúa con ChatGPT otra vez y acepta cuando te lo pida.

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = el inicio de sesión se interrumpió en ChatGPT. continúa con ChatGPT para reintentar.

journal.window.thinking.copy.sign.out = cerrar sesión

journal.window.thinking.copy.signed.in = sesión iniciada

journal.window.thinking.copy.signed.in.to.chatgpt = sesión iniciada en ChatGPT

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = sesión cerrada en ChatGPT. continúa con ChatGPT para iniciar sesión de nuevo.

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = sesión cerrada en ChatGPT · iniciar sesión →

journal.window.thinking.copy.signed.out.on.this.journal.to = se cerró la sesión en este diario. para terminar, desconecta solstone en tu configuración de ChatGPT.

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 } ejecuta por su cuenta el modelo en GPU confidenciales de Microsoft Azure. el hardware aísla lo que se procesa del host de la nube. ningún proveedor externo de IA interviene.

journal.window.thinking.copy.some.files.needed.for.local.thinking = faltan archivos para el razonamiento local. actualiza el diario y vuelve a intentar la configuración.

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = no se verificaron algunos archivos del razonamiento local. actualiza el diario y vuelve a intentar la configuración.

journal.window.thinking.copy.something.went.wrong = algo salió mal

journal.window.thinking.copy.speech.becomes.text.on.your.device = el habla se convierte en texto en tu dispositivo. tu audio no sale de él.

journal.window.thinking.copy.start.over.with.chatgpt = empezar de nuevo con ChatGPT

journal.window.thinking.copy.starting = iniciando

journal.window.thinking.copy.starting.a.new.recovery.attempt = iniciando un nuevo intento de recuperación.

journal.window.thinking.copy.starting.it.again.shortly = se reiniciará en un momento.

journal.window.thinking.copy.starting.local.thinking = iniciando el razonamiento local

journal.window.thinking.copy.switch = cambiar

journal.window.thinking.copy.switch.how.processing.runs = ¿cambiar cómo se hace el procesamiento?

journal.window.thinking.copy.switch.to = cambiar a

journal.window.thinking.copy.terms = términos ↗

journal.window.thinking.copy.that.address.isn.t.from.this = esa dirección no corresponde a este inicio de sesión o está incompleta. pega la dirección completa de la última página.

journal.window.thinking.copy.that.page.s.address = la dirección de esa página

journal.window.thinking.copy.that.s.a.different.chatgpt.account = antes iniciaste sesión con otra cuenta de ChatGPT. para cambiar de cuenta, empieza de nuevo con ChatGPT.

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = no se pudieron verificar los archivos descargados. vuelve a intentar la configuración.

journal.window.thinking.copy.the.gpu.didn.t.have.enough = la GPU no tenía suficiente memoria disponible para iniciar el modelo local.

journal.window.thinking.copy.the.key.stays.in.your.journal = la clave se queda en tu diario. { $slot1 } nunca la configura ni la ve. pégala una vez; el procesamiento la usa desde aquí.

journal.window.thinking.copy.the.local.model.stopped.before.it = el modelo local se detuvo antes de estar listo.

journal.window.thinking.copy.the.selected.gpu.has.less.than = la GPU elegida tiene menos de 6 GB de memoria, el mínimo para el razonamiento local.

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = la GPU elegida necesita más memoria

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = el portal de servicios ya no reconoce este diario para el procesamiento confidencial. desactívalo y vuelve a activarlo.

journal.window.thinking.copy.there.isn.t.enough.free.disk = no hay suficiente espacio libre en el disco para el razonamiento local. libera algo de espacio y vuelve a intentarlo.

journal.window.thinking.copy.these.are.the.models.your.chatgpt = estos son los modelos que ofrece tu cuenta de ChatGPT. puedes cambiar tu elección cuando quieras.

journal.window.thinking.copy.they.all.work.the.same.in = todos funcionan igual en solstone. elige uno para el que tengas una clave, o inicia sesión con ChatGPT.

journal.window.thinking.copy.thinking = razonamiento

journal.window.thinking.copy.thinking.budget = presupuesto de razonamiento

journal.window.thinking.copy.thinking.may.improve.results.and.it = el razonamiento puede mejorar los resultados, pero también agotar antes tu cuota de ChatGPT. el procesamiento funciona bien sin él.

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = el razonamiento puede mejorar los resultados, pero cuesta más con tu proveedor. el procesamiento está optimizado para funcionar bien sin él.

journal.window.thinking.copy.thinking.room = espacio de razonamiento

journal.window.thinking.copy.thinking.works.on.what.goes.into = el razonamiento usa lo que entra en tu diario. todavía no hay un dispositivo vinculado que aporte contenido.

journal.window.thinking.copy.this.chatgpt.account.can.t.be = esta cuenta de ChatGPT no se puede usar para el procesamiento. empieza de nuevo con ChatGPT para usar otra cuenta, o elige otro proveedor.

journal.window.thinking.copy.this.local.model.isn.t.supported = este modelo local no se admite en la computadora de tu diario.

journal.window.thinking.copy.transcribe.audio.on.the.service = transcribir el audio en el servicio

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = la transcripción está en espera. no se envía nada hasta que tu diario verifique el servicio. tu audio se queda en tu dispositivo y se transcribe después, una vez superada la verificación.

journal.window.thinking.copy.try.checking.again.in.a.moment = vuelve a revisar en un momento.

journal.window.thinking.copy.try.setup.again = volver a intentar la configuración

journal.window.thinking.copy.try.starting.local.again = volver a iniciar el razonamiento local

journal.window.thinking.copy.trying.local.thinking.again = volviendo a intentar el razonamiento local

journal.window.thinking.copy.tuning = ajuste

journal.window.thinking.copy.turn.it.off.any.time.it = desactívalo cuando quieras. el cambio se aplica a lo próximo que digas.

journal.window.thinking.copy.turn.off = desactivar

journal.window.thinking.copy.turn.on.confidential.processing = activar el procesamiento confidencial →

journal.window.thinking.copy.turning.it.on.didn.t.finish = la activación quedó incompleta y el procesamiento confidencial sigue desactivado. actívalo de nuevo para volver a empezar.

journal.window.thinking.copy.unavailable = no disponible

journal.window.thinking.copy.usage.limit.reached = se llegó al límite de uso

journal.window.thinking.copy.use.a.different.key = usar una clave distinta

journal.window.thinking.copy.use.this.lane = Usar esta vía

journal.window.thinking.copy.use.this.model = usar este modelo

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = usa tu plan de ChatGPT. inicia sesión con ChatGPT y no tendrás que pegar ninguna clave.

journal.window.thinking.copy.using.chatgpt.manage = usando ChatGPT · administrar →

journal.window.thinking.copy.using.chatgpt.plan = En uso: plan de ChatGPT

journal.window.thinking.copy.validating = validando...

journal.window.thinking.copy.verifying = verificando

journal.window.thinking.copy.waiting = en espera

journal.window.thinking.copy.waiting.for.chatgpt = esperando a ChatGPT…

journal.window.thinking.copy.waiting.for.current.local.work.to = esperando a que termine el trabajo local en curso.

journal.window.thinking.copy.waiting.on = esperando a

journal.window.thinking.copy.what.leaves.your.device.the.text = lo que sale de la computadora de tu diario: el texto y las imágenes que un modelo necesita para trabajar, y tu audio para la transcripción. tu diario en sí nunca sale.

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = lo que sale de la computadora de tu diario: el texto y las imágenes que un modelo necesita para trabajar. tu audio se queda en la computadora de tu diario; el habla se vuelve texto ahí.

journal.window.thinking.copy.when.you.finish.there.the.last = cuando termines, la última página mostrará que no se puede conectar. es normal. copia la dirección completa de esa página y pégala aquí.

journal.window.thinking.copy.which.model.should.processing.use = ¿qué modelo debe usar el procesamiento?

journal.window.thinking.copy.which.model.should.your.key.use = ¿qué modelo debe usar tu clave?

journal.window.thinking.copy.while.this.is.off.processing.asks = mientras esté desactivado, el procesamiento pide a tu modelo que no razone, aunque algunos modelos razonan igual. actívalo para que tu modelo razone, con margen para terminar. el procesamiento está optimizado para funcionar bien sin razonamiento.

journal.window.thinking.copy.you.can.try.setup.again.when = puedes volver a intentar la configuración cuando quieras.

journal.window.thinking.copy.your.audio.is.transcribed.on.the = tu audio se transcribe en el servicio: se envía por el canal verificado, se procesa y no se conserva. activado mientras se usa el procesamiento confidencial.

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = tu navegador bloqueó la página de inicio de sesión de ChatGPT. permite ventanas emergentes aquí y reintenta.

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = tu cuenta de ChatGPT ya no ofrece el modelo que elegiste. elige otro.

journal.window.thinking.copy.your.endpoint = tu endpoint

journal.window.thinking.copy.your.journal.can.t.read.its = tu diario no puede leer el inicio de sesión de ChatGPT. empieza de nuevo con ChatGPT.

journal.window.thinking.copy.your.journal.is.here.choose.how = tu diario está aquí. elige abajo cómo se hace el procesamiento.

journal.window.thinking.copy.your.journal.must.verify.the.service = tu diario debe verificar el servicio antes de enviar nada. si no puede verificarlo, no envía nada.

journal.window.thinking.copy.your.journal.needs.to.re.check = tu diario tiene que volver a revisar el servicio antes de enviar.

journal.window.thinking.copy.your.journal.s.computer.can.t = la computadora de tu diario no puede ejecutar este modelo local

journal.window.thinking.copy.your.journal.s.computer.doesn.t = la computadora de tu diario no tiene suficiente memoria para el razonamiento local.

journal.window.thinking.copy.your.journal.was.busy.try.again = tu diario estaba ocupado. vuelve a intentarlo en un momento.

journal.window.thinking.copy.your.journal.was.busy.with.other = tu diario estaba ocupado con otro trabajo

journal.window.thinking.copy.your.own.endpoint = tu propio endpoint

journal.window.thinking.copy.your.own.model = tu propio modelo

journal.window.thinking.copy.your.sign.in.doesn.t.have = tu acceso no tiene procesamiento confidencial. el portal de servicios muestra cómo obtenerlo.

journal.window.thinking.copy.your.sign.in.s.confidential.processing = el procesamiento confidencial de tu acceso ya cubre otro diario y solo admite uno. para usarlo aquí, libera el otro diario en el portal de servicios y vuelve a activarlo aquí.

journal.window.thinking.disclosure.label.current.template = plantilla actual

journal.window.thinking.disclosure.label.exact.ids = ID exactos

journal.window.thinking.disclosure.label.processing.details = detalles del procesamiento

journal.window.thinking.disclosure.label.show.the.numbers = mostrar los números

journal.window.thinking.endpoint.clear.confirm.action = borrar endpoint

journal.window.thinking.endpoint.clear.confirm.body = quita la configuración de tu endpoint y devuelve el razonamiento a tu modelo local, o lo pone en pausa si todavía no configuraste el modelo local. todo lo que ya está en tu diario queda intacto.

journal.window.thinking.endpoint.clear.confirm.cancel = conservar endpoint

journal.window.thinking.endpoint.clear.confirm.title = ¿borrar tu endpoint personalizado?

journal.window.thinking.endpoint.model.image.checking = revisando si { $model_name } lee imágenes…

journal.window.thinking.endpoint.model.image.not.read = endpoint guardado, pero { $model_name } no identificó el color de la imagen de prueba. las descripciones de pantallas y fotos pueden fallar o ser incorrectas. si debería leer imágenes, prueba otro modelo y vuelve a guardar.

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
    [unreachable] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: no se pudo conectar con el endpoint.
    [timeout] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: no respondió a tiempo.
    [busy] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: tu diario estaba ocupado con otro trabajo.
    [key] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: no aceptó la clave.
    [rejected] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: rechazó la solicitud.
    [unusable] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: no devolvió nada utilizable.
   *[other] endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: algo salió mal.
    }

journal.window.thinking.endpoint.model.image.unchecked.legacy = endpoint guardado. no se pudo revisar si { $model_name } lee imágenes: { $failure_reason }.

journal.window.thinking.endpoint.model.schema.not.followed = endpoint guardado, pero { $model_name } no respondió en el formato estructurado requerido. la mayor parte del procesamiento fallará. algunos servidores solo admiten ese formato con ciertos modelos. prueba otro modelo o servidor y vuelve a guardar.

journal.window.thinking.error.confidential.platform = el procesamiento confidencial todavía no está disponible donde vive tu diario.

journal.window.thinking.error.generic = algo salió mal. vuelve a intentarlo y, si sigue pasando, revisa el estado de tu diario.

journal.window.thinking.error.save = no se pudo guardar esa configuración. vuelve a intentarlo y, si sigue pasando, revisa el estado de tu diario.

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = la consulta del ritmo se interrumpió antes de terminar

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = no se pudieron leer los pensamientos por hora.

journal.window.thinking.field.label.credential = credencial

journal.window.thinking.field.label.endpoint.url = URL del endpoint

journal.window.thinking.field.label.facet = faceta

journal.window.thinking.field.label.journal.day = día del diario

journal.window.thinking.field.label.key = clave

journal.window.thinking.field.label.model = modelo

journal.window.thinking.field.label.provider = proveedor

journal.window.thinking.field.label.served.model = modelo que ofrece el servidor

journal.window.thinking.glance.byo.model = usando { $model_name }. la clave que agregaste se queda en tu diario y nunca se comparte

journal.window.thinking.glance.byo.provider = tu propia clave · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · disponibilidad revisada hace { $elapsed }

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = No se pudo cargar la configuración de razonamiento

journal.window.thinking.keys.checking.provider = revisando tu clave con { $provider_name }…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
    [rejected] esta clave no funcionó: { $provider_name } no la aceptó. pega una clave distinta, o corrígela con { $provider_name } y revisa de nuevo.
    [quota] esta clave no funcionó: { $provider_name } indica que por ahora se agotó el cupo. pega una clave distinta, o corrígela con { $provider_name } y revisa de nuevo.
    [network] esta clave no funcionó: no se pudo conectar con { $provider_name }. revisa tu conexión. pega una clave distinta, o corrígela con { $provider_name } y revisa de nuevo.
   *[other] esta clave no funcionó: no se pudo revisar { $provider_name }. pega una clave distinta, o corrígela con { $provider_name } y revisa de nuevo.
    }

journal.window.thinking.keys.failed.legacy = esta clave no funcionó: { $failure_reason }. pega una clave distinta, o corrígela con { $provider_name } y revisa de nuevo.

journal.window.thinking.keys.in.use.manage = usando la clave de { $provider_name } · administrar →

journal.window.thinking.keys.label.provider = tu clave de { $provider_name }

journal.window.thinking.keys.manage.provider = administrar la clave de { $provider_name } →

journal.window.thinking.keys.model.absent = { $provider_name } no ofrece acceso a "{ $model_name }" con esta clave. revisa el id del modelo o prueba otro.

journal.window.thinking.keys.model.checking = revisando { $model_name } con tu clave…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
    [rejected] tu clave funciona, pero { $model_name } no respondió: { $provider_name } no lo aceptó.
    [quota] tu clave funciona, pero { $model_name } no respondió: { $provider_name } indica que por ahora se agotó el cupo.
    [network] tu clave funciona, pero { $model_name } no respondió: no se pudo conectar con { $provider_name }. revisa tu conexión.
   *[other] tu clave funciona, pero { $model_name } no respondió: no se pudo revisar { $provider_name }.
    }

journal.window.thinking.keys.model.provider.instructions = escribe el id del modelo tal como aparece en { $provider_name }. tu diario lo revisa con { $provider_name } antes de guardarlo. puedes cambiarlo cuando quieras.

journal.window.thinking.keys.model.restored = se guardó { $model_name }. el procesamiento confidencial sigue activado.

journal.window.thinking.keys.model.unresponsive.legacy = tu clave funciona, pero { $model_name } no respondió: { $failure_reason }.

journal.window.thinking.keys.openai.endpoint.option = usa una clave de API de OpenAI para conectarte directamente con OpenAI. para otro proveedor compatible con OpenAI, usa { $endpoint_button }.

journal.window.thinking.keys.paste.provider = pega tu clave de { $provider_name }

journal.window.thinking.keys.provider.processing.terms = { $provider_name } verá las partes de tu diario que usa el procesamiento, según tu propio acuerdo con ese proveedor. { $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = { $provider_name } verá las partes de tu diario que usa el procesamiento, según tu propio acuerdo con ese proveedor.

journal.window.thinking.keys.reason.network = no se pudo conectar con { $provider_name }. revisa tu conexión

journal.window.thinking.keys.reason.quota = { $provider_name } indica que por ahora se agotó el cupo

journal.window.thinking.keys.reason.rejected = { $provider_name } no la aceptó

journal.window.thinking.keys.reason.unknown = no se pudo revisar { $provider_name }

journal.window.thinking.keys.verified.provider = tu clave de { $provider_name } funciona · revisada { $checked_at }

journal.window.thinking.label.thinking.events = eventos de razonamiento

journal.window.thinking.label.tool.calls = llamadas de herramienta

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = tu diario debe verificar el servicio antes de enviar nada. si no puede verificarlo, no envía nada.

journal.window.thinking.lane.check.failed.keep.active = no se pudo revisar la configuración local. todavía puedes usar { $active_lane }.

journal.window.thinking.lane.claims.no.content.is.retained.no.human = no se retiene contenido · ninguna persona lo revisa · nada se usa para entrenar

journal.window.thinking.lane.current.can.continue = todavía puedes usar { $active_lane }.

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = las solicitudes al modelo se quedan en la computadora de tu diario.

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 } ejecuta el modelo en GPU confidenciales.

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = tu diario envía las solicitudes para el modelo al proveedor o endpoint que elijas. las claves del proveedor se quedan en tu diario.

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = el portal de servicios muestra cómo obtenerlo.

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = cuando está activado, el razonamiento sale de tu dispositivo. tu diario en sí nunca sale.

journal.window.thinking.lane.endpoint.check = revisa el endpoint en { $active_lane } y luego vuelve a intentarlo.

journal.window.thinking.lane.heading.confidential.processing = procesamiento confidencial

journal.window.thinking.lane.label.confidential.processing = procesamiento confidencial

journal.window.thinking.lane.label.local = local

journal.window.thinking.lane.label.your.own.model = tu propio modelo

journal.window.thinking.lane.languages.confidential = el procesamiento confidencial usa el mismo modelo, con las mismas fortalezas en cada idioma.

journal.window.thinking.lane.languages.local = el modelo local escribe mejor en inglés, español, francés, italiano y chino. en otros idiomas comete más errores, y en tailandés y birmano se equivoca a menudo. tu propio modelo tiene sus propias fortalezas.

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 } ejecuta por su cuenta el modelo en GPU confidenciales de Microsoft Azure. el hardware aísla lo que se procesa del host de la nube. ningún proveedor externo de IA interviene.

journal.window.thinking.lane.retry.or.use.active = vuelve a intentarlo, o usa { $active_lane }.

journal.window.thinking.lane.sub.on.your.journal.s.computer = en la computadora de tu diario

journal.window.thinking.lane.sub.operated.by.sol.pbc = operado por { $slot1 }

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = plan de ChatGPT, clave de proveedor o endpoint

journal.window.thinking.lane.switch.byo = el procesamiento va a usar tu propio modelo. { $saved_setup } sigue aquí.

journal.window.thinking.lane.switch.keep.current = seguir usando { $current_setup }

journal.window.thinking.lane.switch.local = el procesamiento se hará en la computadora de tu diario. tu configuración de { $current_setup } queda guardada. puedes volver a ella cuando quieras.

journal.window.thinking.lane.unsupported.keep.active = la computadora de tu diario no tiene una GPU compatible, así que un modelo local sería demasiado lento para usarse. todavía puedes usar { $active_lane }.

journal.window.thinking.link.label.minimum.requirements = requisitos mínimos ↗

journal.window.thinking.local.hardware.gpu.required = la computadora de tu diario todavía no puede ejecutar un modelo local. necesita una GPU compatible.

journal.window.thinking.local.install.button.sized = instalar modelo local ({ $size })

journal.window.thinking.local.install.note.sized = descarga aprox. { $size } a la computadora de tu diario. no cambia el razonamiento por sí solo y no se puede quitar desde tu diario.

journal.window.thinking.local.install.note.unsized = descarga el modelo local a la computadora de tu diario. no cambia el razonamiento por sí solo y no se puede quitar desde tu diario.

journal.window.thinking.local.requirements.or.own.model = { $requirements_link } o usa { $own_model_button }

journal.window.thinking.notice.check.again.after.the.local.service = revisa de nuevo después de que el servicio local se estabilice.

journal.window.thinking.notice.choose.another.thinking.option = elige otra opción de razonamiento.

journal.window.thinking.notice.finish.local.setup.before.turning.on = termina la configuración local antes de activar el razonamiento local.

journal.window.thinking.notice.local.thinking.will.stay.in.your = el razonamiento local se quedará en tu diario cuando el modelo esté listo.

journal.window.thinking.notice.try.checking.again.in.a.moment = vuelve a revisar en un momento.

journal.window.thinking.notice.you.re.pointed.at.your.own = estás usando tu propio endpoint. quítalo para ejecutar el modelo incluido

journal.window.thinking.option.label.all = todos

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = contado hasta { $through_time }.

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
    [one] contado hasta { $through_time }. en lo que va de esta hora: { $thoughts_count } pensamiento.
    [many] contado hasta { $through_time }. en lo que va de esta hora: { $thoughts_count } pensamientos.
   *[other] contado hasta { $through_time }. en lo que va de esta hora: { $thoughts_count } pensamientos.
    }

journal.window.thinking.pace.day.summary = { $day_quantity ->
    [one] { $period }: { $day_count } pensamiento en una hora típica, { $thoughts_quantity ->
    [one] { $thoughts_count } pensamiento
    [many] { $thoughts_count } pensamientos
   *[other] { $thoughts_count } pensamientos
    } a lo largo de { $hours_quantity ->
    [one] { $hours_count } hora
    [many] { $hours_count } horas
   *[other] { $hours_count } horas
    } de razonamiento, { $older_share } sobre días anteriores
    [many] { $period }: { $day_count } pensamientos en una hora típica, { $thoughts_quantity ->
    [one] { $thoughts_count } pensamiento
    [many] { $thoughts_count } pensamientos
   *[other] { $thoughts_count } pensamientos
    } a lo largo de { $hours_quantity ->
    [one] { $hours_count } hora
    [many] { $hours_count } horas
   *[other] { $hours_count } horas
    } de razonamiento, { $older_share } sobre días anteriores
   *[other] { $period }: { $day_count } pensamientos en una hora típica, { $thoughts_quantity ->
    [one] { $thoughts_count } pensamiento
    [many] { $thoughts_count } pensamientos
   *[other] { $thoughts_count } pensamientos
    } a lo largo de { $hours_quantity ->
    [one] { $hours_count } hora
    [many] { $hours_count } horas
   *[other] { $hours_count } horas
    } de razonamiento, { $older_share } sobre días anteriores
    }

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
    [one] tu diario está razonando: { $thoughts_count } pensamiento en lo que va de esta hora. su ritmo se muestra aquí cuando termine la hora.
    [many] tu diario está razonando: { $thoughts_count } pensamientos en lo que va de esta hora. su ritmo se muestra aquí cuando termine la hora.
   *[other] tu diario está razonando: { $thoughts_count } pensamientos en lo que va de esta hora. su ritmo se muestra aquí cuando termine la hora.
    }

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
    [one] { $thoughts_count } pensamiento en una hora típica de razonamiento durante las últimas 24 horas →
    [many] { $thoughts_count } pensamientos en una hora típica de razonamiento durante las últimas 24 horas →
   *[other] { $thoughts_count } pensamientos en una hora típica de razonamiento durante las últimas 24 horas →
    }

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
    [one] { $period }: { $thoughts_count } pensamiento, { $older_quantity ->
    [one] { $older_count }
    [many] { $older_count }
   *[other] { $older_count }
    } sobre días anteriores
    [many] { $period }: { $thoughts_count } pensamientos, { $older_quantity ->
    [one] { $older_count }
    [many] { $older_count }
   *[other] { $older_count }
    } sobre días anteriores
   *[other] { $period }: { $thoughts_count } pensamientos, { $older_quantity ->
    [one] { $older_count }
    [many] { $older_count }
   *[other] { $older_count }
    } sobre días anteriores
    }

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
    [one] nada terminó en la última { $hours_count } hora.
    [many] nada terminó en las últimas { $hours_count } horas.
   *[other] nada terminó en las últimas { $hours_count } horas.
    }

journal.window.thinking.pace.period.none.finished = { $period }: nada terminó

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
    [one] en una hora típica de razonamiento. tu diario terminó de razonar en { $finished_quantity ->
    [one] { $finished_count }
    [many] { $finished_count }
   *[other] { $finished_count }
    } de la última { $hours_count } hora.
    [many] en una hora típica de razonamiento. tu diario terminó de razonar en { $finished_quantity ->
    [one] { $finished_count }
    [many] { $finished_count }
   *[other] { $finished_count }
    } de las últimas { $hours_count } horas.
   *[other] en una hora típica de razonamiento. tu diario terminó de razonar en { $finished_quantity ->
    [one] { $finished_count }
    [many] { $finished_count }
   *[other] { $finished_count }
    } de las últimas { $hours_count } horas.
    }

journal.window.thinking.pace.typical.level = típico { $level }

journal.window.thinking.pace.unfinished.share = { $share } de lo que ejecutó tu diario

journal.window.thinking.provider.local = Local

journal.window.thinking.runs.all.completed = { $runs_quantity ->
    [one] { $runs_count } ejecución en este día se completó.
    [many] todas las { $runs_count } ejecuciones en este día se completaron.
   *[other] todas las { $runs_count } ejecuciones en este día se completaron.
    }

journal.window.thinking.runs.column.facet = faceta

journal.window.thinking.runs.column.model = modelo

journal.window.thinking.runs.column.output = salida

journal.window.thinking.runs.column.provider = proveedor

journal.window.thinking.runs.column.runtime = tiempo de ejecución

journal.window.thinking.runs.column.status = estado

journal.window.thinking.runs.confirmation.time = confirmado por última vez { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
    [one] { $runs_count } ejecución en este día, ninguna en { $facet_name }.
    [many] { $runs_count } ejecuciones en este día, ninguna en { $facet_name }.
   *[other] { $runs_count } ejecuciones en este día, ninguna en { $facet_name }.
    }

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
    [one] { $runs_count } ejecución en { $facet_name } en este día se completó.
    [many] todas las { $runs_count } ejecuciones en { $facet_name } en este día se completaron.
   *[other] todas las { $runs_count } ejecuciones en { $facet_name } en este día se completaron.
    }

journal.window.thinking.runs.failed.total = { $failed_quantity ->
    [one] { $failed_count } fallida
    [many] { $failed_count } fallidas
   *[other] { $failed_count } fallidas
    }

journal.window.thinking.runs.filter.failed.only = solo ejecuciones fallidas

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } en { $model_name }.
    [many] { $runs_count } ejecuciones de { $talent_name } en { $model_name }.
   *[other] { $runs_count } ejecuciones de { $talent_name } en { $model_name }.
    }

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } en { $model_name }, { $duration }.
    [many] { $runs_count } ejecuciones de { $talent_name } en { $model_name }, { $duration } cada una.
   *[other] { $runs_count } ejecuciones de { $talent_name } en { $model_name }, { $duration } cada una.
    }

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
    [one] { $runs_count } ejecución · { $failed_quantity ->
    [one] { $failed_count } fallida
    [many] { $failed_count } fallidas
   *[other] { $failed_count } fallidas
    }
    [many] { $runs_count } ejecuciones · { $failed_quantity ->
    [one] { $failed_count } fallida
    [many] { $failed_count } fallidas
   *[other] { $failed_count } fallidas
    }
   *[other] { $runs_count } ejecuciones · { $failed_quantity ->
    [one] { $failed_count } fallida
    [many] { $failed_count } fallidas
   *[other] { $failed_count } fallidas
    }
    }

journal.window.thinking.runs.none.for.facet = ninguna ejecución de este día incluye { $facet_name }.

journal.window.thinking.runs.show.more = { $next_quantity ->
    [one] mostrar { $next_count } ejecución más · { $remaining_quantity ->
    [one] { $remaining_count } restante
    [many] { $remaining_count } restantes
   *[other] { $remaining_count } restantes
    }
    [many] mostrar { $next_count } ejecuciones más · { $remaining_quantity ->
    [one] { $remaining_count } restante
    [many] { $remaining_count } restantes
   *[other] { $remaining_count } restantes
    }
   *[other] mostrar { $next_count } ejecuciones más · { $remaining_quantity ->
    [one] { $remaining_count } restante
    [many] { $remaining_count } restantes
   *[other] { $remaining_count } restantes
    }
    }

journal.window.thinking.runs.status.failed = falló

journal.window.thinking.runs.status.unknown = desconocido

journal.window.thinking.runs.talent.exact.id = id exacto: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
    [one] { $runs_count } ejecución
    [many] { $runs_count } ejecuciones
   *[other] { $runs_count } ejecuciones
    }

journal.window.thinking.runs.updated.days.summary = { $quantity ->
        [one] el razonamiento todavía tiene 1 día pendiente
        [many] el razonamiento todavía tiene { $count } de días pendientes
       *[other] el razonamiento todavía tiene { $count } días pendientes
    }

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = local

journal.window.thinking.section.heading.run.instructions = instrucciones de la ejecución

journal.window.thinking.section.heading.runs = ejecuciones

journal.window.thinking.section.heading.saved.request = solicitud guardada

journal.window.thinking.section.heading.thoughts.per.hour = pensamientos por hora

journal.window.thinking.section.heading.where.the.thinking.happens = dónde ocurre el razonamiento

journal.window.thinking.section.heading.your.journal.s.computer.can.t = la computadora donde está tu diario no puede ejecutar el razonamiento local

journal.window.thinking.status.active = activo

journal.window.thinking.status.off = desactivado

journal.window.thinking.status.text.about.older.days = sobre días anteriores

journal.window.thinking.status.text.add.a.key.or.endpoint = o usar una clave o un endpoint →

journal.window.thinking.status.text.continue.in.browser = continuar en el navegador →

journal.window.thinking.status.text.details = detalles →

journal.window.thinking.status.text.downloading.the.local.model = descargando el modelo local.

journal.window.thinking.status.text.manage = administrar →

journal.window.thinking.status.text.manage.endpoint = administrar endpoint →

journal.window.thinking.status.text.no.busy.hour.yet = todavía no hay una hora de mayor actividad

journal.window.thinking.status.text.not.available = no disponible

journal.window.thinking.status.text.not.in.use.while.confidential.processing = no se usa mientras el procesamiento confidencial está activado.

journal.window.thinking.status.text.not.in.use.while.your.own = no se usa mientras tu propio endpoint está configurado.

journal.window.thinking.status.text.of.the.thinking.was.about.older = del razonamiento fue sobre días anteriores

journal.window.thinking.status.text.older.days = días anteriores

journal.window.thinking.status.text.one.at.a.time.the.one = solo una opción a la vez. el punto marca cuál está activa.

journal.window.thinking.status.text.pick.a.different.provider = ‹ elegir otro proveedor

journal.window.thinking.status.text.pick.one.of.these.or.choose = elige una de estas opciones o déjalo para después.

journal.window.thinking.status.text.pick.one.use.local.when.it = elige una opción: usa el modelo local en la computadora de tu diario, usa el procesamiento confidencial o conecta tu propio modelo.

journal.window.thinking.status.text.recent.days = días recientes

journal.window.thinking.status.text.right.now = ahora mismo

journal.window.thinking.status.text.run.a.thinking.model.right.in = ejecuta un modelo de razonamiento directamente en tu diario.

journal.window.thinking.status.text.set.up = configurar →

journal.window.thinking.status.text.set.up.the.bundled.model = configurar el modelo incluido →

journal.window.thinking.status.text.thinking = ‹ razonamiento

journal.window.thinking.status.text.thoughts.that.day = pensamientos ese día

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = desactiva el procesamiento confidencial primero y luego cambia al modelo local incluido.

journal.window.thinking.status.text.turn.on.local = activar el razonamiento local →

journal.window.thinking.status.text.typical.hour = hora típica

journal.window.thinking.status.text.use.a.google.ai.studio.key = usa una clave de Google AI Studio.

journal.window.thinking.status.text.using.endpoint.manage = usando el endpoint · administrar →

journal.window.thinking.status.text.you.can.switch.back.anytime = puedes volver en cualquier momento.

journal.window.thinking.status.text.you.re.pointed.at.your.own = estás usando tu propio endpoint. quítalo para ejecutar el modelo incluido

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = tu diario no completó ningún razonamiento en los últimos 30 días. cuando lo haga, verás aquí el ritmo.

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = el razonamiento local incluido no está disponible donde está tu diario.

journal.window.thinking.sub.checking.local.readiness = revisando si el razonamiento local está listo.

journal.window.thinking.sub.couldn.t.check.local.setup = no se pudo revisar la configuración local

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = no se pudo preparar el razonamiento local

journal.window.thinking.sub.local.setup.is.not.finished.yet = falta completar la configuración local

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = el razonamiento local todavía no está listo

journal.window.thinking.sub.setting.up.a.local.model = configurando un modelo local…

journal.window.thinking.sub.starting.the.local.model = iniciando el modelo local…

journal.window.thinking.sub.you.re.pointed.at.your.own = estás usando tu propio endpoint

journal.window.thinking.sub.your.journal.s.computer.can.run = la computadora de tu diario puede ejecutar un modelo local

journal.window.thinking.sub.your.journal.s.computer.can.t = la computadora de tu diario todavía no puede ejecutar uno

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = la computadora donde está tu diario no puede ejecutar el razonamiento local

journal.window.thinking.sub.your.journal.s.computer.needs.more = la computadora de tu diario necesita más memoria para el razonamiento local

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = tu propio endpoint no respondió

journal.window.thinking.text.loading.thinking.settings = cargando la configuración de razonamiento…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = no se puede conectar con el procesamiento confidencial ahora mismo

journal.window.thinking.thinking.brain.headline.checking.on.thinking = revisando el razonamiento

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = el procesamiento confidencial no está activo para este acceso

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = el razonamiento local no se está ejecutando

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = configurando el razonamiento local

journal.window.thinking.thinking.brain.headline.thinking.is.ready = el razonamiento está listo

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = el razonamiento todavía no está configurado

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = el razonamiento necesita atención

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = estado del razonamiento no disponible

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = una revisión ya está en curso

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = Límite de uso de ChatGPT alcanzado

journal.window.thinking.thinking.brain.reason.checking.now = revisando ahora

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = el procesamiento confidencial no está activo para este acceso

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = no se pudo conectar con el modelo

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = no se pudo conectar con el proveedor

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = no se pudo conectar con el servicio para verificarlo

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = la verificación de hardware no está disponible

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = necesita hardware compatible

journal.window.thinking.thinking.brain.reason.no.key.added.yet = todavía no se agregó una clave

journal.window.thinking.thinking.brain.reason.not.checked.yet = todavía sin revisar

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = todavía no se eligió nada

journal.window.thinking.thinking.brain.reason.ok = ok

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = sesión cerrada en ChatGPT

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = no se pudo leer la respuesta

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = no se pudo terminar la revisión

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = la revisión quedó a medias

journal.window.thinking.thinking.brain.reason.the.key.was.refused = la clave fue rechazada

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = no se puede leer la última revisión

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = la última revisión no terminó

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = la última revisión está desactualizada

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = la última revisión se interrumpió

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = el modelo local cambió desde que se revisó

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = el modelo local todavía no está instalado

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = el modelo local no se está ejecutando

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = no se puede leer el estado del modelo local

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = el estado del modelo local está desactualizado

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = el modelo local dejó de responder

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = el modelo no respondió a la revisión

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = el modelo no respondió como debía

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = el modelo no está disponible ahora mismo

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = no se encontró el modelo

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = se alcanzó el límite de uso del proveedor

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = se denegó la solicitud

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = el servicio no pasó la verificación

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = la configuración de razonamiento necesita corrección

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = esta cuenta de ChatGPT no cumple los requisitos

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = tu endpoint todavía no está configurado del todo

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = tu diario necesita verificar el servicio de nuevo

journal.window.thinking.thinking.component.status.unknown.unknown = desconocido

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = falta un campo obligatorio.

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = attempt_id es obligatorio

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = El endpoint local BYO está activo

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = elige primero qué modelo usar con tu clave.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = no se pudo desactivar el procesamiento confidencial. vuelve a intentarlo y, si sigue pasando, revisa el estado de tu diario.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = no se pudo activar el procesamiento confidencial. vuelve a intentarlo y, si sigue pasando, revisa el estado de tu diario.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = el procesamiento confidencial ya se está activando. termina de activarlo en el portal de servicios.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = el procesamiento confidencial ya está configurado.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = el procesamiento confidencial no está activo.

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_url tiene que ser una URL http o https con un host

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = el estado local no se puede cambiar ahora mismo; revisa de nuevo

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = el estado local cambió; revisa de nuevo

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = el razonamiento local no puede iniciarse en la computadora de tu diario.

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = model tiene que ser una cadena no vacía.

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = No se proporcionaron datos

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = no se pudo usar uno de esos valores.

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = la operación ya está en curso

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = el reintento del entorno de ejecución requiere el estado de recuperación actual

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = esa solicitud no tenía datos.

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = no se pudo guardar esa configuración porque un valor no era válido.

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = esa URL tiene que empezar con http:// o https:// y nombrar un host.

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = no se pudo guardar esa configuración ahora mismo porque estaba en uso. vuelve a intentarlo en un momento.

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = el valor tiene que ser una cadena

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = el valor no puede estar vacío

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = tu cambio se guardó, pero tu diario no pudo confirmar su entrada de registro. revisa el estado de tu diario.

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = no se pudo revisar tu clave. vuelve a intentarlo y, si sigue pasando, revisa el estado de tu diario.

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = la configuración está en uso. vuelve a intentarlo.

journal.window.thinking.tooltip.this.run.left.no.log = esta ejecución no dejó ningún registro

journal.window.thinking.visible.text.active = activo

journal.window.thinking.visible.text.all = todo

journal.window.thinking.visible.text.all.runs.for.this.day = todas las ejecuciones de este día

journal.window.thinking.visible.text.busiest.hour = hora de mayor actividad

journal.window.thinking.visible.text.catching.up = poniéndose al día

journal.window.thinking.visible.text.check.back.soon = vuelve a revisar pronto.

journal.window.thinking.visible.text.checking = revisando

journal.window.thinking.visible.text.checking.local.readiness = revisando si el razonamiento local está listo.

journal.window.thinking.visible.text.couldn.t.load.runs = no se pudieron cargar las ejecuciones

journal.window.thinking.visible.text.couldn.t.load.that.output = no se pudo cargar esa salida

journal.window.thinking.visible.text.couldn.t.load.that.run = no se pudo cargar esa ejecución

journal.window.thinking.visible.text.couldn.t.load.the.current.template = no se pudo cargar la plantilla actual

journal.window.thinking.visible.text.didn.t.finish = no terminó

journal.window.thinking.visible.text.each.thought.is.one.run.your = cada pensamiento es una ejecución que tu diario completó. se cuenta en la hora en que terminó.

journal.window.thinking.visible.text.it.needs.supported.hardware = necesita hardware compatible.

journal.window.thinking.visible.text.loading.current.template = cargando la plantilla actual…

journal.window.thinking.visible.text.loading.output = cargando la salida…

journal.window.thinking.visible.text.loading.run.details = cargando los detalles de la ejecución…

journal.window.thinking.visible.text.loading.runs = cargando ejecuciones…

journal.window.thinking.visible.text.loading.thinking.settings = cargando la configuración de razonamiento…

journal.window.thinking.visible.text.loading.your.processing.setup = cargando tu configuración de procesamiento…

journal.window.thinking.visible.text.minimum.requirements = requisitos mínimos ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = ninguna ejecución fallida coincide con esta vista

journal.window.thinking.visible.text.no.request.text.was.saved.for = no se guardó el texto de la solicitud de esta ejecución.

journal.window.thinking.visible.text.no.runs.in.this.facet.on = no hay ejecuciones en esta faceta en este día

journal.window.thinking.visible.text.no.runs.of.this.kind.on = no hay ejecuciones de este tipo en este día

journal.window.thinking.visible.text.no.runs.on.this.day = no hay ejecuciones en este día

journal.window.thinking.visible.text.no.runs.on.this.day.match = ninguna ejecución en este día coincide con la vista actual. prueba todas las ejecuciones u otro día.

journal.window.thinking.visible.text.off = desactivado

journal.window.thinking.visible.text.older.days = días anteriores

journal.window.thinking.visible.text.one.at.a.time.the.one = solo una opción a la vez. el punto marca cuál está activa.

journal.window.thinking.visible.text.pick = elegir

journal.window.thinking.visible.text.reading.your.journal.s.thinking = leyendo el razonamiento de tu diario…

journal.window.thinking.visible.text.recent.days = días recientes

journal.window.thinking.visible.text.run.a.thinking.model.right.in = ejecuta un modelo de razonamiento directamente en tu diario.

journal.window.thinking.visible.text.run.log = registro de la ejecución

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = las ejecuciones aparecen aquí cuando ocurre el procesamiento.

journal.window.thinking.visible.text.show.all.facets = mostrar todas las facetas

journal.window.thinking.visible.text.show.all.runs = mostrar todas las ejecuciones

journal.window.thinking.visible.text.still.working = todavía en curso…

journal.window.thinking.visible.text.stored.text = texto almacenado

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = el razonamiento todavía no se ha puesto al día con estos días:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = esta ejecución no tiene una salida guardada.

journal.window.thinking.visible.text.this.run.is.still.in.progress = esta ejecución todavía está en curso.

journal.window.thinking.visible.text.this.uses.the.current.template.and = usa la plantilla y la configuración de ahora, no todas las instrucciones de esa ejecución. puede haber marcadores de posición vacíos.

journal.window.thinking.visible.text.thoughts.per.hour = pensamientos por hora

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = no se pudieron leer los pensamientos por hora.

journal.window.thinking.visible.text.try.again = vuelve a intentarlo

journal.window.thinking.visible.text.typical.hour = hora típica

journal.window.thinking.visible.text.use.a.google.ai.studio.key = usa una clave de Google AI Studio.

journal.window.thinking.visible.text.use.an.anthropic.api.key = usa una clave de API de Anthropic.

journal.window.thinking.visible.text.use.an.openai.api.key = usa una clave de API de OpenAI.

journal.window.thinking.visible.text.you.re.pointed.at.your.own = estás usando tu propio endpoint. quítalo para ejecutar el modelo incluido

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = revisando si la computadora de tu diario puede ejecutar un modelo local.

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = elige otra opción de razonamiento. tu diario guarda todo hasta que lo hagas.

journal.window.thinking.window.explanation.choose.or.check.your.model.in = elige o revisa tu modelo en la configuración.

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = elige dónde ocurre el razonamiento. tu diario guarda todo hasta que lo hagas.

journal.window.thinking.window.explanation.couldn.t.check.local.setup = no se pudo revisar la configuración local.

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = no se pudo revisar la configuración local. revisa de nuevo en un momento.

journal.window.thinking.window.explanation.couldn.t.finish.that.request = no se pudo terminar esa solicitud.

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = no se pudo preparar el razonamiento local.

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = no se pudo saber si la computadora de tu diario puede ejecutar un modelo local.

journal.window.thinking.window.explanation.each.day.of.the.last.by = cada uno de los últimos 30 días, por su hora típica

journal.window.thinking.window.explanation.each.hour.of.the.last = cada hora de las últimas 24

journal.window.thinking.window.explanation.each.hour.of.the.last.days = cada hora de los últimos 7 días

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = termina de configurar el procesamiento confidencial

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = termina de configurar el procesamiento confidencial. tu diario guarda todo hasta que lo hagas.

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = termina de configurar el razonamiento local

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = termina de configurar el razonamiento local. tu diario guarda todo hasta que lo hagas.

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = termina de configurar tu propio modelo

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = termina de configurar tu propio modelo. tu diario guarda todo hasta que lo hagas.

journal.window.thinking.window.explanation.installed.but.it.won.t.start = instalado, pero no se inicia en la computadora de tu diario.

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = instalado. esperando a que el procesamiento confirme que está listo.

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = no se pudo cancelar la configuración local. revisa de nuevo en un momento.

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = la configuración local no se inició. revisa de nuevo en un momento.

journal.window.thinking.window.explanation.local.setup.is.already.running.check = la configuración local ya está en curso. revisa de nuevo en un momento.

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = no se pudo activar el razonamiento local. vuelve a intentarlo en un momento.

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = el razonamiento local se está preparando. tu diario guarda todo hasta que lo esté.

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = el razonamiento local no está disponible donde vive tu diario

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = el razonamiento local todavía no está listo.

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = no se registró ningún detalle de este paso

journal.window.thinking.window.explanation.not.set.up.on.your.journal = todavía no está configurado en la computadora de tu diario.

journal.window.thinking.window.explanation.point.at.a.bar.or.select = toca o señala una barra, o selecciona el gráfico y usa las teclas de flecha.

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B (local)

journal.window.thinking.window.explanation.some.run.details.aren.t.available = algunos detalles de la ejecución no están disponibles ahora mismo.

journal.window.thinking.window.explanation.that.run.isn.t.available = esa ejecución no está disponible.

journal.window.thinking.window.explanation.tool.call.did.not.complete = la llamada de herramienta no se completó

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = la computadora donde está tu diario no puede ejecutar el razonamiento local

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = la computadora de tu diario no puede ejecutar el razonamiento local. elige otra manera cuando quieras. tu diario guarda todo hasta entonces.

journal.window.thinking.window.explanation.your.model.is.ready.you.can = tu modelo está listo. puedes cambiarlo en la configuración.

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = no se pudo quitar tu propio endpoint. inténtalo otra vez en un momento.

journal.window.thinking.window.state.text.a.saved.key = una clave guardada

journal.window.thinking.window.state.text.confidential.processing = Procesamiento confidencial

journal.window.thinking.window.state.text.continue.in.browser = continuar en el navegador →

journal.window.thinking.window.state.text.couldn.t.check = no se pudo revisar

journal.window.thinking.window.state.text.did.not.complete = no se completó

journal.window.thinking.window.state.text.endpoint.cleared = endpoint eliminado

journal.window.thinking.window.state.text.endpoint.saved = endpoint guardado

journal.window.thinking.window.state.text.entity.detection = detección de entidades

journal.window.thinking.window.state.text.entity.facts = hechos de la entidad

journal.window.thinking.window.state.text.just.now = justo ahora

journal.window.thinking.window.state.text.not.active = inactivo

journal.window.thinking.window.state.text.not.ready = no está listo

journal.window.thinking.window.state.text.not.yet = todavía no

journal.window.thinking.window.state.text.possible.names = nombres posibles

journal.window.thinking.window.state.text.run.log = registro de la ejecución

journal.window.thinking.window.state.text.screen.descriptions = descripciones de pantalla

journal.window.thinking.window.state.text.setup.needed = se necesita configuración

journal.window.thinking.window.state.text.still.running = sigue en ejecución

journal.window.thinking.window.state.text.thinking.events = eventos de razonamiento

journal.window.thinking.window.state.text.tool.calls = llamadas de herramienta

journal.window.thinking.window.state.text.under = menos del 1%

journal.window.thinking.window.state.text.your.endpoint = tu endpoint

journal.window.stats.accessible.name.day.token.activity.rollup = resumen de actividad de tokens de 30 días

journal.window.stats.accessible.name.generate.and.cogitate.comparison = desglose de actividad de razonamiento

journal.window.stats.accessible.name.model.token.activity.table = tabla de actividad de tokens por modelo

journal.window.stats.accessible.name.provider.token.activity.table = tabla de actividad de tokens por proveedor

journal.window.stats.accessible.name.selected.token.day = día de tokens seleccionado

journal.window.stats.activities.accessible = número de actividades por tipo de los últimos 30 días con actividades

journal.window.stats.activities.empty = todavía no hay datos de actividad

journal.window.stats.backlog.automatic = el procesamiento continúa automáticamente, primero el día más reciente.

journal.window.stats.backlog.catching.up = poniéndose al día

journal.window.stats.backlog.caught.up = tu diario ya está al día.

journal.window.stats.backlog.details = detalles del procesamiento

journal.window.stats.backlog.process.now = procesar ahora

journal.window.stats.backlog.queued = en cola, trabajando en ello ahora

journal.window.stats.backlog.reason.context.window = un resumen era demasiado largo para que el modelo lo leyera de una vez

journal.window.stats.backlog.reason.retry = no se pudo terminar, se va a reintentar

journal.window.stats.backlog.reason.sensed = se recibió, todavía sin razonar

journal.window.stats.backlog.reason.unattempted = todavía no se miró

journal.window.stats.backlog.redo.confirm = ¿rehacer los textos de este día? tus grabaciones, transcripciones, etiquetas de hablantes y cambios guardados se mantienen. se vuelven a escribir las actividades, experiencias, resúmenes y el informe diario con el modelo que elegiste.

journal.window.stats.backlog.repair.fallback = un paso del procesamiento sigue fallando. vuelve a intentarlo

journal.window.stats.backlog.scope = últimos 30 días

journal.window.stats.backlog.stuck.badge = atascado

journal.window.stats.backlog.stuck.description = estos días no pudieron terminar por sí solos. cada día muestra su estado actual.

journal.window.stats.backlog.stuck.heading = días que necesitan ayuda

journal.window.stats.backlog.unknown = no está claro si tu diario está al día ahora mismo.

journal.window.stats.backlog.work.remaining = trabajo restante

journal.window.stats.button.label.cached = en caché

journal.window.stats.button.label.model = modelo

journal.window.stats.button.label.provider = proveedor

journal.window.stats.button.label.requests = solicitudes

journal.window.stats.button.label.token.share = proporción de tokens

journal.window.stats.button.label.tokens = tokens

journal.window.stats.chart.date = { $day } de { $month }

journal.window.stats.chart.empty = No hay datos disponibles

journal.window.stats.chart.hours.accessible = gráfico de barras de horas de observación que muestra el tiempo de audio y de pantalla por día

journal.window.stats.chart.hours.audio = audio

journal.window.stats.chart.hours.empty.detail = todavía no hay actividad de audio ni de pantalla

journal.window.stats.chart.hours.empty.heading = todavía no hay actividad

journal.window.stats.chart.hours.screen = pantalla

journal.window.stats.chart.inspection.caption = día{ $slot1 }

journal.window.stats.chart.inspection.label = día

journal.window.stats.facets.accessible = número de actividades por faceta de los últimos 30 días con actividades

journal.window.stats.facets.empty = todavía no hay datos de facetas

journal.window.stats.facets.unassigned = sin asignar

journal.window.stats.heatmap.accessible = mapa de calor de actividad por día de la semana y hora

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.hour.am = { $hour }{ $slot1 }a. m.

journal.window.stats.heatmap.hour.pm = { $hour }{ $slot1 }p. m.

journal.window.stats.heatmap.midnight = 12 a. m.

journal.window.stats.heatmap.narrow.empty = todavía no hay actividad para graficar.

journal.window.stats.heatmap.noon = 12 p. m.

journal.window.stats.heatmap.six.am = 6 a. m.

journal.window.stats.heatmap.six.pm = 6 p. m.

journal.window.stats.page.heading.stats = estadísticas

journal.window.stats.pending.stats = tus estadísticas todavía no están listas. vuelve a revisar en un momento.

journal.window.stats.progress.audio = procesamiento de audio

journal.window.stats.refresh = actualizar

journal.window.stats.response.invalid.day.detail = Formato de día no válido

journal.window.stats.response.invalid.day.error = no se pudo usar ese día.

journal.window.stats.response.invalid.month.detail = Formato de mes no válido, se esperaba { $slot1 }

journal.window.stats.response.invalid.month.error = no se pudo usar ese mes.

journal.window.stats.response.read.failed.error = no se pudo leer ese archivo.

journal.window.stats.response.read.stats.detail = No se pudieron leer los datos de estadísticas

journal.window.stats.response.read.token.detail = No se pudieron leer los datos de tokens

journal.window.stats.section.heading.activities = actividades

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = mapa de calor de actividad (desde que empezó tu diario)

journal.window.stats.section.heading.audio.and.screen.hours.in.your = horas de audio y pantalla por día, contando ambas cuando coinciden

journal.window.stats.section.heading.facets = facetas

journal.window.stats.section.heading.selected.day = día seleccionado

journal.window.stats.section.heading.token.activity.last.days = actividad de tokens (últimos 30 días)

journal.window.stats.tokens.day.error = la actividad de tokens no está disponible para este día.

journal.window.stats.tokens.empty = no hay actividad de tokens este día.

journal.window.stats.tokens.exact.ids = ids exactos de modelo

journal.window.stats.tokens.index.error = el historial de 30 días no está disponible. el día seleccionado sigue disponible.

journal.window.stats.tokens.kind.cogitate = ejecuciones de razonamiento (formato anterior)

journal.window.stats.tokens.kind.generate = ejecuciones de razonamiento

journal.window.stats.tokens.model.single = un modelo este día:{ $slot1 }{ $model }.

journal.window.stats.tokens.model.single.unnamed = un modelo este día, no se indicó el nombre.

journal.window.stats.tokens.model.single.with.provider = un modelo este día:{ $slot1 }{ $model }, a través de{ $slot2 }{ $provider }.

journal.window.stats.tokens.models.empty = no hay modelos este día.

journal.window.stats.tokens.provider.single = un proveedor este día:{ $slot1 }{ $provider }.

journal.window.stats.tokens.provider.single.unnamed = un proveedor este día, no se indicó el nombre.

journal.window.stats.tokens.provider.unnamed = ningún proveedor nombrado

journal.window.stats.tokens.providers.empty = no hay proveedores este día.

journal.window.stats.tokens.share = { $percent }% de los tokens del día

journal.window.stats.totals.audio = horas de audio

journal.window.stats.totals.days = total de días

journal.window.stats.totals.days.unit = días

journal.window.stats.totals.disk = tamaño de tus días

journal.window.stats.totals.disk.unit = en disco

journal.window.stats.totals.hours.unit = horas

journal.window.stats.totals.screen = horas de pantalla

journal.window.stats.totals.tokens = total de tokens

journal.window.stats.totals.tokens.unit = tokens

journal.window.stats.try.again = vuelve a intentarlo

journal.window.stats.visible.text.loading.dashboard.data = cargando los datos del panel…

journal.window.stats.visible.text.loading.token.activity = cargando la actividad de tokens…

journal.window.stats.visible.text.models = modelos

journal.window.stats.visible.text.providers = proveedores

journal.window.stats.visible.text.since.your.journal.began = desde que empezó tu diario

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = el gráfico muestra el resumen diario. los totales del día seleccionado incluyen las entradas más recientes, así que pueden diferir brevemente del gráfico.

journal.window.stats.visible.text.the.last.days.split.two.ways = número de actividades de los últimos 30 días con actividades, primero por faceta y luego por tipo

journal.window.describe.notification.blocked.chatgpt.not.eligible = esta cuenta de ChatGPT no se puede usar para el razonamiento. elige otro proveedor en la página de razonamiento

journal.window.describe.notification.blocked.chatgpt.sign.in.required = se cerró la sesión de ChatGPT. inicia sesión de nuevo en la página de razonamiento

journal.window.describe.notification.blocked.confidential.access.ended = el procesamiento confidencial no está activo para este diario. abre la página de razonamiento para ver por qué

journal.window.describe.notification.blocked.provider.key.invalid = tu proveedor de IA rechazó tu clave. revísala en la página de razonamiento

journal.window.describe.notification.blocked.provider.key.missing = tu proveedor de IA necesita una clave. agrega una en la página de razonamiento

journal.window.describe.notification.blocked.title = las descripciones de pantalla están en pausa

journal.window.sol.link.capability.runtime.unavailable = la app del diario no proporciona este entorno de ejecución local

journal.window.thinking.confidential.status.unreachable = no se puede conectar

journal.window.thinking.lane.label.byo.short = por tu cuenta

journal.window.thinking.local.download.quantity = { $received }{ $slot1 }{ $slot2 } de{ $slot3 }{ $total }{ $slot4 }{ $slot5 }

journal.window.thinking.local.status.endpoint = endpoint

journal.window.agents.activity.reason.audit.unavailable = no se pudo escribir el registro de auditoría

journal.window.agents.activity.reason.cursor.unavailable = la inicialización del cursor de recuerdos no está disponible

journal.window.agents.activity.reason.different.bytes = el identificador de la operación está ligado a bytes distintos

journal.window.agents.activity.reason.empty.index = el índice de búsqueda está vacío

journal.window.agents.activity.reason.file.unreadable = no se pudo leer un archivo del diario

journal.window.agents.activity.reason.index.absent = el índice de búsqueda no existe

journal.window.agents.activity.reason.index.locked = el índice de búsqueda estaba bloqueado

journal.window.agents.activity.reason.index.unreadable = no se pudo leer el índice de búsqueda

journal.window.agents.activity.reason.invalid.arguments = los argumentos de la solicitud no eran válidos para esta herramienta

journal.window.agents.activity.reason.missing.activity.source = esta conexión no tiene la categoría de transacciones, transcripciones, redes sociales, mensajes, glows, texto de pantalla, cuerpo, notas, documentos ni fotos

journal.window.agents.activity.reason.missing.entities = esta conexión no tiene la categoría de entidades

journal.window.agents.activity.reason.missing.facets = esta conexión no tiene la categoría de resúmenes

journal.window.agents.activity.reason.missing.search = esta conexión no tiene la categoría de recuerdos compartidos, transcripciones, redes sociales, mensajes, glows, transacciones, hogar, texto de pantalla, cuerpo, resúmenes, notas, documentos, calendario, lugares ni fotos

journal.window.agents.activity.reason.missing.segment = esta conexión no tiene la categoría de capturas de pantalla, transcripciones, redes sociales, mensajes, glows, transacciones, hogar, cuerpo, notas, documentos, calendario ni fotos

journal.window.agents.activity.reason.missing.suggestion = esta conexión no tiene la categoría de resúmenes, entidades, transcripciones ni cuerpo

journal.window.agents.activity.reason.missing.transcripts = esta conexión no tiene la categoría de transcripciones

journal.window.agents.activity.reason.missing.week = esta conexión no tiene la categoría de transcripciones y resúmenes

journal.window.agents.activity.reason.no.read = esta conexión no tiene permiso de lectura

journal.window.agents.activity.reason.not.indexed = el material solicitado no está indexado

journal.window.agents.activity.reason.operation.conflict = una operación con este id ya se procesó con argumentos distintos

journal.window.agents.activity.reason.original.encoding = el original del recuerdo no es UTF-8 válido

journal.window.agents.activity.reason.original.unconfirmed = no se pudieron volver a confirmar los originales de los recuerdos antes de enviarlos

journal.window.agents.activity.reason.outside.permission = la solicitud estaba fuera del permiso de esta conexión

journal.window.agents.activity.reason.outside.scope = la solicitud nombró una categoría o faceta fuera del permiso de esta conexión

journal.window.agents.activity.reason.paused = estaba en pausa, así que no se leyó ni se guardó nada.

journal.window.agents.activity.reason.permission.changed = el permiso de esta conexión cambió mientras se preparaba la respuesta

journal.window.agents.activity.reason.person.or.activity = filtrar por persona o actividad necesita el permiso de resúmenes

journal.window.agents.activity.reason.read.body = esta conexión no tiene permiso para leer el cuerpo

journal.window.agents.activity.reason.read.calendar = esta conexión no tiene permiso para leer el calendario

journal.window.agents.activity.reason.read.documents = esta conexión no tiene permiso para leer los documentos

journal.window.agents.activity.reason.read.entities = esta conexión no tiene permiso para leer las entidades

journal.window.agents.activity.reason.read.facets = esta conexión no tiene permiso para leer los resúmenes

journal.window.agents.activity.reason.read.messages = esta conexión no tiene permiso para leer los mensajes

journal.window.agents.activity.reason.read.notes = esta conexión no tiene permiso para leer las notas

journal.window.agents.activity.reason.read.photos = esta conexión no tiene permiso para leer las fotos

journal.window.agents.activity.reason.read.places = esta conexión no tiene permiso para leer los lugares

journal.window.agents.activity.reason.read.profile.pics = esta conexión no tiene permiso para leer las fotos de perfil

journal.window.agents.activity.reason.read.screen.text = esta conexión no tiene permiso para leer el texto de pantalla

journal.window.agents.activity.reason.read.screenshots = esta conexión necesita permiso para incluir capturas de pantalla

journal.window.agents.activity.reason.read.transcripts = esta conexión no tiene permiso para leer las transcripciones

journal.window.agents.activity.reason.receipt.unconfirmed = no se pudo confirmar la preparación del recibo del recuerdo; reintenta la misma operación

journal.window.agents.activity.reason.record.read = no se pudo leer el registro del recuerdo

journal.window.agents.activity.reason.record.validation = falló la validación del registro del recuerdo

journal.window.agents.activity.reason.reference.missing = la referencia no apunta a nada que esta conexión pueda leer

journal.window.agents.activity.reason.reservation.publication = no se pudo publicar la reserva del recuerdo

journal.window.agents.activity.reason.response.preparation = no se pudo preparar la respuesta del recuerdo

journal.window.agents.activity.reason.response.serialization = no se pudo serializar la respuesta del recuerdo

journal.window.agents.activity.reason.unenforceable = esta compilación no pudo hacer cumplir el permiso almacenado de esta conexión

journal.window.agents.activity.reason.week.whole = esta conexión puede leer una semana o un rango de fechas solo con acceso al diario completo.

journal.window.agents.activity.reason.whole.place = filtrar por lugar necesita acceso al diario completo

journal.window.agents.connection.label.unnamed = agente conectado

journal.window.agents.notice.connected.body = si lo conectaste, no hay nada que hacer. si no, desconéctalo en la vista de agentes.

journal.window.agents.notice.connected.named.title = "{ $agent_name }" ya puede conectar con tu diario

journal.window.agents.notice.connected.unnamed.title = un agente nuevo ya puede conectar con tu diario

journal.window.agents.service.account.changed = { $slot1 } vincula tu dirección a otra copia de este diario, así que la dirección sigue desactivada aquí. esto pasa cuando se restaura o se vuelve a configurar un diario. recupérala aquí y la otra copia dejará de usarla.

journal.window.agents.service.address.not.ready = tu dirección de { $slot1 } todavía no está lista. tu diario sigue intentándolo por sí solo.

journal.window.agents.service.address.refused = { $slot1 } no pudo interpretar la solicitud de este diario. actualizar tu diario puede ayudar. tu diario sigue intentándolo por sí solo.

journal.window.agents.service.bootstrap.failed = tu diario no pudo configurar su dirección de { $slot1 } a partir de lo que guarda en su computadora. esto normalmente necesita una corrección, no más tiempo. el registro de tu diario nombra el paso que falló: ejecuta { $slot2 }.

journal.window.agents.service.certificate.wait = la cuota actual de la autoridad de certificación se agotó. tu diario está en cola y volverá a intentarlo por sí solo. no se necesita ninguna acción; lo verás aquí cuando esté listo.

journal.window.agents.service.not.accepted = { $slot1 } no aceptó la solicitud de este diario. si todavía no has permitido { $slot1 } para este diario, desactiva { $slot1 } y vuelve a activarlo para hacerlo. tu diario sigue intentándolo por sí solo.

journal.window.agents.service.not.accepted.address.kept = { $slot1 } no aceptó la solicitud de este diario. si todavía no has permitido { $slot1 } para este diario, desactiva { $slot1 } y vuelve a activarlo para hacerlo. tu dirección se conserva, y tu diario sigue intentándolo por sí solo.

journal.window.agents.service.offline = tu diario está sin conexión ahora mismo. tus agentes podrán conectar cuando vuelva

journal.window.agents.service.retrying = el diario sigue intentándolo por sí solo

journal.window.agents.service.services.unavailable = la computadora de tu diario no pudo conectar con { $slot1 }; volverá a intentarlo cuando el servicio se reinicie

journal.window.agents.service.subscription = { $slot1 } todavía no está activado. tu diario sigue intentándolo por sí solo. termina de activarlo en el portal de servicios.

journal.window.agents.service.subscription.address.kept = { $slot1 } todavía no está activado. tu dirección se conserva, y tu diario sigue intentándolo por sí solo. termina de activarlo en el portal de servicios.

journal.window.agents.service.update.required = { $slot1 } necesita una versión más reciente de tu diario. actualiza tu diario en la computadora en la que se ejecuta, y tu dirección se activará por sí sola.

journal.window.oauth.cancel.after.code = ¿cambiaste de opinión? cierra esta pestaña. no hay nada conectado, y este código no vuelve a funcionar.

journal.window.oauth.cancel.before.code = ¿no eres tú, o no esperabas esto? cierra esta pestaña. no se ha conectado nada, y este código sigue sin usarse.

journal.window.oauth.cancel.reconnect = ¿cambiaste de opinión? cierra esta pestaña. nada cambia, y este código no vuelve a funcionar.

journal.window.oauth.closed.heading = crea primero un código de vinculación.

journal.window.oauth.closed.instructions = tu diario solo permite conectar un agente mientras esté activo un código de vinculación de un solo uso.

journal.window.oauth.code.explanation = poder leer el código en tu diario demuestra que eres tú. sin contraseña, sin iniciar sesión.

journal.window.oauth.code.heading = código de vinculación

journal.window.oauth.code.label = ingresa el código que se muestra en tu diario, en agentes › conectar un agente

journal.window.oauth.connect.button = conectar { $client_name }

journal.window.oauth.connect.heading = { $client_name } quiere conectar con tu diario.

journal.window.oauth.connect.return = cuando termines, volverá a { $return_host }.

journal.window.oauth.connect.return.and.scope = cuando termines, volverá a { $return_host }. puede guardar y recuperar sus propias notas. otras lecturas del diario se mantienen dentro de lo que elijas.

journal.window.oauth.error.agent.code = este código ya no funciona para el agente para el que se creó. crea uno nuevo en la vista de agentes y luego conecta de nuevo desde tu agente.

journal.window.oauth.error.attempts = demasiados códigos incorrectos para esta solicitud. conecta de nuevo desde tu agente.

journal.window.oauth.error.code = este código de vinculación ya no funciona. crea uno nuevo en la vista de agentes y luego conecta de nuevo desde tu agente.

journal.window.oauth.error.expired = esta solicitud venció o ya no es válida. conecta de nuevo desde tu agente, con un código nuevo de la vista de agentes si el tuyo ya no está abierto.

journal.window.oauth.error.facets = no se pudieron verificar las facetas elegidas; vuelve a tu diario y vuelve a intentarlo

journal.window.oauth.error.form.size = la solicitud de autorización excede su límite de tamaño

journal.window.oauth.error.locked = se ingresaron demasiados códigos incorrectos. crea un código nuevo en la vista de agentes y luego conecta de nuevo desde tu agente.

journal.window.oauth.error.no.code = no hay un código de vinculación activo. crea uno en la vista de agentes y luego conecta de nuevo desde tu agente.

journal.window.oauth.error.start = no se pudo iniciar la solicitud de autorización

journal.window.oauth.error.unavailable = la autorización no está disponible temporalmente

journal.window.oauth.facets.empty = tu diario todavía no tiene facetas.

journal.window.oauth.reconnect.body = tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name }.

journal.window.oauth.reconnect.body.live = tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name }. la conexión actual deja de funcionar.

journal.window.oauth.reconnect.body.live.memories = { $quantity ->
    [one] tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name } y puede recordar su { $memory_count } recuerdo. la conexión actual deja de funcionar.
    [many] tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name } y puede recordar sus { $memory_count } recuerdos. la conexión actual deja de funcionar.
   *[other] tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name } y puede recordar sus { $memory_count } recuerdos. la conexión actual deja de funcionar.
    }

journal.window.oauth.reconnect.body.memories = { $quantity ->
    [one] tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name } y puede recordar su { $memory_count } recuerdo.
    [many] tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name } y puede recordar sus { $memory_count } recuerdos.
   *[other] tu código coincidió. lo creaste en tu diario para este agente, así que se conecta otra vez como { $agent_name } y puede recordar sus { $memory_count } recuerdos.
    }

journal.window.oauth.reconnect.button = conectar { $agent_name } de nuevo

journal.window.oauth.reconnect.heading = ¿conectar { $agent_name } de nuevo?

journal.window.oauth.reconnect.scope = elige lo que { $agent_name } puede ver.

journal.window.oauth.reconnect.scope.live = esto es lo que { $agent_name } puede ver ahora. cambia lo que puede ver aquí o más tarde en la vista de agentes.

journal.window.oauth.scope.choose.detail = { $client_name } puede guardar sus propias notas. todo lo demás se mantiene dentro de lo que elijas.

journal.window.oauth.scope.choose.heading = ¿conectar { $client_name }?

journal.window.oauth.scope.facets = solo las facetas que eliges

journal.window.oauth.scope.heading = lo que { $client_name } puede ver

journal.window.oauth.scope.kinds = qué tipos de material

journal.window.oauth.scope.required.after.code = mantén marcadas todas las facetas de tu diario o elige al menos una faceta, y elige al menos un tipo de material.

journal.window.oauth.scope.required.before.code = elige tu diario completo o solo las facetas que eliges, y al menos un tipo de material. tu código no se ha usado, así que ingrésalo otra vez abajo.

journal.window.oauth.scope.whole = tu diario completo

journal.window.oauth.scope.whole.detail = todo lo que hay en tu diario ahora, y todo lo que se agregue después, incluidas las facetas que crees después.

journal.window.oauth.wrong.code = ese código no coincidió. ingrésalo de nuevo, o crea uno nuevo en la vista de agentes y luego conecta de nuevo desde tu agente.

journal.window.briefing.coverage.activities = { $count ->
    [one] una actividad
    [many] { $count } actividades
   *[other] { $count } actividades
    }

journal.window.briefing.coverage.list = { $items }; { $item }

journal.window.briefing.coverage.location = { $count ->
    [one] una entrada de ubicación
    [many] { $count } entradas de ubicación
   *[other] { $count } entradas de ubicación
    }

journal.window.briefing.coverage.note = Este resumen no incluye lo siguiente: { $items }.

journal.window.briefing.coverage.pulse = el último resumen actualizado

journal.window.briefing.coverage.stories = { $count ->
    [one] la historia de una actividad
    [many] las historias de { $count } actividades
   *[other] las historias de { $count } actividades
    }

journal.window.briefing.gap.activities = { $count ->
    [one] actividades omitidas: { $count }.
    [many] actividades omitidas: { $count }.
   *[other] actividades omitidas: { $count }.
    }

journal.window.briefing.gap.facets = facetas activas

journal.window.briefing.gap.file = actividades de { $facet }, que no se pudieron leer

journal.window.briefing.gap.id = las actividades de { $facet } incluyen un registro sin id de actividad

journal.window.briefing.gap.line = las actividades de { $facet } incluyen una línea que no se pudo leer

journal.window.briefing.gap.location = { $count ->
    [one] entradas de ubicación omitidas: { $count }.
    [many] entradas de ubicación omitidas: { $count }.
   *[other] entradas de ubicación omitidas: { $count }.
    }

journal.window.briefing.gap.pulse = el pulso más reciente

journal.window.briefing.gap.stories = { $count ->
    [one] historias de actividad omitidas: { $count }.
    [many] historias de actividad omitidas: { $count }.
   *[other] historias de actividad omitidas: { $count }.
    }

journal.window.briefing.section.attention = Necesita atención

journal.window.briefing.section.yesterday = ayer

journal.window.briefing.section.empty = Nada que informar.

journal.window.talent.pulse.body.unavailable = no se pudo resumir tu actividad reciente.

journal.window.talent.pulse.gap.activities.read = no se pudieron cargar las actividades de { $facet }: { $error }

journal.window.talent.pulse.gap.activity.empty = a la actividad completada le falta la faceta o el id: (ninguno)

journal.window.talent.pulse.gap.activity.id = a la actividad completada le falta la faceta o el id: { $activity }

journal.window.talent.pulse.gap.activity.missing = no se encontró el registro de actividad: { $facet }/{ $activity }

journal.window.talent.pulse.gap.awareness.current = no se pudo leer el contexto actual: { $error }

journal.window.talent.pulse.gap.awareness.import = no se pudo leer el contexto de importación: { $error }

journal.window.talent.pulse.gap.day = a la unidad completada le falta el día de la fuente

journal.window.talent.pulse.gap.recent = no se pudo leer las entidades recientes: { $error }

journal.window.talent.pulse.gap.segment.id = al segmento completado le falta el id de segmento

journal.window.talent.pulse.gap.segment.missing = no se pudo encontrar el segmento completado { $segment }

journal.window.talent.pulse.gap.segment.summary = no hay resumen de actividad para el segmento { $segment }

journal.window.talent.pulse.gap.sense.invalid = evidencia de percepción no válida para el segmento { $segment }

journal.window.talent.pulse.gap.sense.limit = no se pudo leer la evidencia de percepción del segmento { $segment }: la evaluación de percepción excede el límite de contexto

journal.window.talent.pulse.gap.sense.read = no se pudo leer la evidencia de percepción del segmento { $segment }: { $error }

journal.window.talent.pulse.title.unavailable = resumen no disponible

journal.window.talent.story.line.message.owner = Dicho en un mensaje con fecha { $date }: "{ $quote }"

journal.window.talent.story.line.owner = Dicho: "{ $quote }"

journal.window.talent.story.message.agent = Tu agente dijo en un mensaje con fecha { $date }: "{ $quote }"

journal.window.talent.story.message.owner = Dijiste en un mensaje con fecha { $date }: "{ $quote }"

journal.window.talent.story.notes.date.missing = fecha del mensaje no disponible

journal.window.talent.story.notes.date.missing.sender = { $sender } · fecha del mensaje no disponible

journal.window.talent.story.notes.heading = notas de pantalla (sin verificar)

journal.window.talent.story.notes.recorded = registrado: { $date }

journal.window.talent.story.notes.recorded.app = registrado: { $date } · { $app }

journal.window.talent.story.speech.named = { $name } dijo: "{ $quote }"

journal.window.talent.story.speech.numbered = Hablante { $speaker }, a quien el diario no ha identificado, dijo: "{ $quote }"

journal.window.talent.story.speech.owner = Dijiste: "{ $quote }"

journal.window.talent.story.speech.unknown = Un hablante no identificado dijo: "{ $quote }"

journal.window.oauth.callback.success = iniciaste sesión. puedes cerrar esta pestaña y volver a tu diario

journal.window.oauth.callback.failure = no se completó el inicio de sesión. regresa a tu diario y vuelve a intentarlo

journal.window.agents.ideas.heading = ideas para preguntarle a { $agent_name }

journal.window.agents.ideas.lead = a partir de lo que guarda tu diario y de lo que puede ver { $agent_name }.

journal.window.agents.ideas.prompt.chapter = convierte la semana pasada de mi diario en un capítulo breve, con citas y enlaces a cada día.

journal.window.agents.ideas.prompt.people.circles = haz un mapa de las personas con las que pasé más tiempo este año. agrúpalas por círculos e incluye los días que compartimos.

journal.window.agents.ideas.prompt.entities = ¿qué personas y proyectos aparecen en mi diario y qué anotó sobre cada uno?

journal.window.agents.ideas.prompt.places.map = haz un mapa de los lugares donde pasé el año, con los viajes que hice.

journal.window.agents.ideas.prompt.places.list = haz una lista de los lugares y viajes de mi año.

journal.window.agents.ideas.prompt.photos = reúne las fotos de este año en una hoja de contacto día por día, con una línea breve para cada foto.

journal.window.agents.ideas.prompt.today = ¿de qué hablé hace poco y qué personas o temas aparecieron?

journal.window.agents.ideas.uses.transcripts.summaries = usa transcripciones y resúmenes

journal.window.agents.ideas.uses.entities.summaries.transcripts = usa entidades, resúmenes y transcripciones

journal.window.agents.ideas.uses.entities = usa entidades

journal.window.agents.ideas.uses.places = usa lugares

journal.window.agents.ideas.uses.photos = usa fotos

journal.window.agents.ideas.uses.transcripts = usa transcripciones

journal.window.agents.permission.kind.womens.health.label = ciclo y embarazo

journal.window.agents.permission.kind.womens.health.description = ciclo menstrual, fertilidad, embarazo y registros relacionados de tus fuentes de datos corporales. requiere el permiso "cuerpo".

journal.window.agents.activity.reason.read.womens.health = esta conexión no tiene permiso para leer datos de ciclo y embarazo

journal.window.stats.empty.processing.status.link = { $heading_start }todavía no hay estadísticas. { $heading_end }revisa el procesamiento en { $health_start }la página de estado{ $health_end }.

journal.window.thinking.error.status.generic = algo salió mal. vuelve a intentarlo y, si sigue ocurriendo, revisa el estado del diario.

journal.window.thinking.error.status.save = no se pudo guardar esa configuración. vuelve a intentarlo y, si sigue ocurriendo, revisa el estado del diario.

journal.window.thinking.response.error.confidential.off.status = no se pudo desactivar el procesamiento confidencial. vuelve a intentarlo y, si sigue ocurriendo, revisa el estado del diario.

journal.window.thinking.response.error.confidential.on.status = no se pudo activar el procesamiento confidencial. vuelve a intentarlo y, si sigue ocurriendo, revisa el estado del diario.

journal.window.thinking.response.error.log.unconfirmed.status = se guardó tu cambio, pero tu diario no pudo confirmar la entrada del registro. revisa el estado del diario.

journal.window.thinking.response.error.key.check.status = no se pudo revisar tu clave. vuelve a intentarlo y, si sigue ocurriendo, revisa el estado del diario.

journal.window.agents.permission.kind.transactions.label = transacciones

journal.window.agents.permission.kind.transactions.description = resúmenes de tus transacciones, sin montos.

journal.window.agents.permission.kind.audio.media.label = incluir audio

journal.window.agents.permission.kind.audio.media.description = este agente puede pedir fragmentos de audio de tus transcripciones si tu diario todavía guarda la grabación. requiere transcripciones.

journal.window.agents.activity.reason.read.audio.media = esta conexión necesita permiso para incluir audio

journal.window.agents.permission.kind.shared.label = recuerdos compartidos

journal.window.agents.permission.kind.shared.description = experiencias que otras personas compartieron contigo en cualquier espacio, incluso si este agente solo puede leer ciertas facetas.

journal.window.agents.activity.reason.read.shared = esta conexión no tiene permiso para leer recuerdos compartidos

journal.window.sol.link.fit.tight.mac.gb = esta mac tiene { $gb } GB de memoria. el razonamiento local funciona aquí, aunque usa varios GB de memoria mientras está activo. tu propio modelo está seleccionado para que esta computadora tenga menos carga. también puedes elegir el razonamiento local y programarlo fuera de horario en razonamiento.

journal.window.sol.link.fit.tight.mac.available = esta mac tiene { $gb } GB de memoria libre en este momento. el razonamiento local usa varios GB mientras está activo. tu propio modelo está seleccionado para que esta computadora tenga menos carga. también puedes elegir el razonamiento local y programarlo fuera de horario en razonamiento.

journal.window.sol.link.fit.tight.gpu.vram = esta computadora tiene { $gb } GB de memoria de GPU. el razonamiento local funciona aquí, aunque usa varios GB de memoria mientras está activo. tu propio modelo está seleccionado para que esta computadora tenga menos carga. también puedes elegir el razonamiento local y programarlo fuera de horario en razonamiento.

journal.window.sol.link.fit.tight.cpu.transcription = el razonamiento local funciona aquí y la transcripción de voz se ejecuta al mismo tiempo en la CPU. tu propio modelo está seleccionado para que esta computadora tenga menos carga. también puedes elegir el razonamiento local y programarlo fuera de horario en razonamiento.

journal.window.sol.link.fit.tight.low.ram = esta computadora tiene { $gb } GB de memoria. el razonamiento local usa varios GB mientras está activo. tu propio modelo está seleccionado para que esta computadora tenga menos carga. también puedes elegir el razonamiento local y programarlo fuera de horario en razonamiento.

journal.window.sol.link.fit.blocked.mac.memory = esta mac tiene { $gb } GB de memoria. el razonamiento local necesita al menos 16 GB, así que tu propio modelo está seleccionado aquí.

journal.window.sol.link.fit.blocked.gpu.memory = esta computadora tiene { $gb } GB de memoria de GPU. el razonamiento local necesita una GPU con al menos 6 GB, así que tu propio modelo está seleccionado aquí.

journal.window.sol.link.fit.blocked.gpu.absent = esta computadora no tiene una GPU compatible con el razonamiento local, así que tu propio modelo está seleccionado aquí.

journal.window.sol.link.fit.blocked.platform = el razonamiento local no está disponible en esta computadora, así que tu propio modelo está seleccionado aquí.

journal.window.thinking.setup.spare.summary = ¿quieres usar otra computadora para tu diario?

journal.window.thinking.setup.spare.body = también puedes ejecutar tu diario en otra computadora de escritorio o en una que siempre esté encendida y conectarte desde esta por tu red. termina aquí primero la configuración inicial o instala solstone directamente en esa computadora.

journal.window.thinking.lane.fact.computer.label = en la computadora de tu diario

journal.window.thinking.lane.fact.where.label = dónde se ejecuta el razonamiento

journal.window.thinking.lane.fact.local.computer = usa varios GB de memoria mientras está activo · el reconocimiento de voz se mantiene local

journal.window.thinking.lane.fact.local.where = se queda en la computadora de tu diario

journal.window.thinking.lane.fact.confidential.computer = sin modelo de razonamiento local

journal.window.thinking.lane.fact.confidential.where = GPU confidenciales operadas por sol pbc

journal.window.thinking.lane.fact.byo.computer = sin modelo de razonamiento local · el reconocimiento de voz se mantiene local

journal.window.thinking.lane.fact.byo.where = el proveedor o endpoint que elijas

journal.window.thinking.lane.schedule.realtime = se ejecuta de inmediato

journal.window.thinking.lane.schedule.window = fuera de horario · de { $start } a { $end }

journal.window.thinking.lane.schedule.display = fuera de horario · cuando la pantalla entra en reposo

journal.window.thinking.lane.schedule.paused = fuera de horario · en pausa

journal.window.thinking.chatgpt.model.lightness = un modelo más pequeño y rápido funciona bien para los resúmenes cotidianos del diario y te permite aprovechar más tu uso. la opción para que el modelo razone más tiempo está desactivada de forma predeterminada.

journal.window.thinking.local.standby.deferred.pill = fuera de horario

journal.window.thinking.local.standby.deferred.verdict = en espera del horario configurado

journal.window.thinking.local.standby.deferred.reason = el modelo local se retira de la memoria para mantenerla libre. se carga automáticamente al comenzar el horario configurado.

journal.window.thinking.local.standby.paused.pill = en pausa

journal.window.thinking.local.standby.paused.verdict = el procesamiento fuera de horario está en pausa

journal.window.thinking.local.standby.paused.reason = activa al menos una de las reglas de horario de abajo o el procesamiento seguirá en pausa.

journal.window.thinking.local.standby.battery.pill = con batería

journal.window.thinking.local.standby.battery.verdict = en pausa mientras funciona con batería

journal.window.thinking.local.standby.battery.reason = el modelo local se retira de la memoria hasta que conectes la computadora de tu diario a la corriente.

journal.window.thinking.local.standby.idle.pill = en espera

journal.window.thinking.local.standby.idle.verdict = fuera de la memoria mientras está inactivo

journal.window.thinking.local.standby.idle.reason = el modelo local liberó su memoria al ponerse al día. se carga automáticamente cuando llega trabajo nuevo.

journal.window.thinking.schedule.heading = cuándo procesa tu diario

journal.window.thinking.schedule.intro = reduce la actividad de la computadora de tu diario durante el día pasando el procesamiento a otro horario o retirando el modelo local de la memoria cuando se ponga al día.

journal.window.thinking.schedule.mode.realtime.label = de inmediato

journal.window.thinking.schedule.mode.realtime.sub = procesa las grabaciones y pantallas nuevas a medida que llegan.

journal.window.thinking.schedule.mode.deferred.label = solo fuera de horario

journal.window.thinking.schedule.mode.deferred.sub = pone el procesamiento en espera hasta que se cumpla una de las reglas siguientes.

journal.window.thinking.schedule.window.label = durante un intervalo diario

journal.window.thinking.schedule.window.from = desde

journal.window.thinking.schedule.window.to = hasta

journal.window.thinking.schedule.window.same.time = las horas de inicio y fin deben ser distintas o el intervalo queda cerrado.

journal.window.thinking.schedule.display.label = cuando la pantalla está en reposo

journal.window.thinking.schedule.display.sub = espera dos minutos después de que se apague la pantalla para empezar.

journal.window.thinking.schedule.display.windows = la detección del reposo de pantalla todavía no está disponible en windows.

journal.window.thinking.schedule.no.active.rule = activa al menos una regla de horario o el procesamiento seguirá en pausa.

journal.window.thinking.schedule.awake.mac.laptop = tu diario solo procesa durante este intervalo si tu mac está activa. abre Configuración del Sistema, elige Batería y luego Opciones. activa "Impedir que la computadora entre en reposo automáticamente al usar el adaptador de corriente cuando la pantalla esté apagada". funciona con la corriente conectada y la tapa abierta. tu diario pone en espera el trabajo del modelo durante las activaciones breves en segundo plano.

journal.window.thinking.schedule.awake.mac.desktop = tu diario solo procesa durante este intervalo si tu mac está activa. abre Configuración del Sistema, elige Ahorrador de energía y activa "Impedir que la computadora entre en reposo automáticamente cuando la pantalla esté apagada". tu diario pone en espera el trabajo del modelo durante las activaciones breves en segundo plano.

journal.window.thinking.schedule.awake.other = tu diario solo procesa durante este intervalo mientras su computadora se mantenga activa.

journal.window.thinking.schedule.unload.label = retirar el modelo local de la memoria cuando no está razonando

journal.window.thinking.schedule.unload.note = libera la memoria del modelo local tras 10 minutos de inactividad o fuera del horario configurado. vuelve a cargarlo automáticamente cuando hace falta.

journal.window.thinking.schedule.battery.label = pausar el procesamiento mientras funciona con batería

journal.window.thinking.schedule.battery.note = pone en espera el razonamiento y retira el modelo local de la memoria hasta que conectes la computadora de tu diario a la corriente.

journal.window.thinking.schedule.save = guardar horario

journal.window.thinking.schedule.saved = se guardó el horario.

journal.window.thinking.schedule.save.error = no se pudo guardar el horario. vuelve a intentarlo.

journal.window.thinking.pressure.stt.heading = la transcripción de voz está en espera de memoria

journal.window.thinking.pressure.stt.body.measured = la transcripción local de voz se pausó porque la memoria libre bajó de { $floor } GB ({ $available } GB libres). tus grabaciones están a salvo y se transcribirán cuando se libere memoria. también puedes abrir el procesamiento confidencial para transcribirlas fuera de esta computadora.

journal.window.thinking.pressure.stt.body.fallback = la transcripción local de voz está en pausa hasta que se libere memoria. tus grabaciones están a salvo y se transcribirán cuando haya memoria. también puedes abrir el procesamiento confidencial para transcribirlas fuera de esta computadora.

journal.window.thinking.pressure.stt.primary = abrir procesamiento confidencial

journal.window.thinking.pressure.stt.secondary = mover tu diario a otra computadora

journal.window.thinking.pressure.local.heading = el razonamiento local exige mucho a la computadora de tu diario

journal.window.thinking.pressure.local.body = varias ejecuciones recientes del razonamiento local no terminaron. puedes pasar el procesamiento a otro horario, elegir una opción que funcione fuera de esta computadora o ejecutar tu diario en otra.

journal.window.thinking.pressure.local.primary = programar fuera de horario

journal.window.thinking.pressure.local.secondary = ver opciones fuera de esta computadora

journal.window.thinking.pressure.local.tertiary = usar otra computadora

journal.window.thinking.pressure.dismiss = descartar

journal.window.thinking.spare.footer.prompt = ¿quieres que tu computadora de uso diario quede libre de esta carga?

journal.window.thinking.spare.footer.link = ejecutar tu diario en otra computadora →

journal.window.thinking.spare.heading = ejecutar tu diario en otra computadora

journal.window.thinking.spare.intro = tu diario puede estar en una computadora de escritorio más antigua o en una que siempre esté encendida en casa. tu computadora de uso diario queda con menos carga y se conecta por tu red. tu diario sigue siendo privado y solo tuyo.

journal.window.thinking.spare.step1.heading = 1. hacer una copia de seguridad de este diario

journal.window.thinking.spare.step1.body = activa la copia de seguridad cifrada y guarda tu clave de recuperación para trasladar tu historial.

journal.window.thinking.spare.step1.action = abrir copia de seguridad

journal.window.thinking.spare.step2.heading = 2. instalar solstone en la otra computadora

journal.window.thinking.spare.step2.body = instala solstone en la otra computadora y elige "restaurar desde una copia de seguridad" durante la configuración inicial.

journal.window.thinking.spare.step2.action = abrir guía de instalación

journal.window.thinking.spare.step3.heading = 3. vincular tu computadora de uso diario

journal.window.thinking.spare.step3.body = cuando la otra computadora esté funcionando, abre red en esa computadora para vincular la que usas a diario. así podrás leer, buscar y compartir con tu diario por tu red.

journal.window.thinking.pressure.local.body.gpu = la GPU no tuvo suficiente memoria disponible para iniciar el modelo local. puedes mover el procesamiento fuera de horario, cambiar a una opción fuera de esta computadora o ejecutar tu diario en una computadora de repuesto.


journal.window.thinking.confidential.off.speech.clause.ready = la transcripción de audio vuelve a la computadora de tu diario.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = la transcripción de audio vuelve a la computadora de tu diario usando los archivos de habla en { $language } instalados.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = la transcripción de audio vuelve a la computadora de tu diario usando los archivos de habla en { $language } instalados. una actualización no pudo terminar; abre la configuración de transcripción para reintentar la actualización.

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = la transcripción de audio vuelve a la computadora de tu diario, que descargará alrededor de { $model_size } de archivos del modelo en { $language } más el auxiliar local de habla para las grabaciones en espera o nuevas configuradas en { $language }.

journal.window.thinking.confidential.off.speech.clause.will.download.total = la transcripción de audio vuelve a la computadora de tu diario, que descargará alrededor de { $total_size } de archivos de habla en { $language } para las grabaciones en espera o nuevas configuradas en { $language }.

journal.window.thinking.confidential.off.speech.clause.metered = la transcripción en { $language } esperará mientras la computadora de tu diario esté en una conexión de uso medido, o puedes iniciar la descarga en la configuración de transcripción.

journal.window.thinking.confidential.off.speech.clause.manual = la transcripción en { $language } esperará hasta que instales los archivos de habla en { $language } en la configuración de transcripción.

journal.window.thinking.confidential.off.speech.clause.suppressed = las grabaciones configuradas en { $language } esperarán porque esos archivos de habla se desactivaron para este diario.

journal.window.thinking.confidential.off.speech.clause.needs.setup = las grabaciones configuradas en { $language } esperarán hasta que termines la configuración de habla en { $language } en la configuración de transcripción.

journal.window.thinking.confidential.off.speech.clause.unsupported.host = las grabaciones configuradas en { $language } esperarán porque la computadora de tu diario no puede transcribir { $language } de forma local.

journal.window.thinking.confidential.off.speech.clause.unsupported.language = la transcripción en { $language } no está disponible, así que las grabaciones configuradas en { $language } esperarán.

journal.window.thinking.confidential.off.speech.clause.unknown = no se pudo confirmar si los archivos de habla locales en { $language } están listos en la computadora de tu diario, así que las grabaciones configuradas en { $language } pueden esperar hasta que eso se revise.

journal.window.thinking.confidential.off.speech.clause.unknown.generic = no se pudo confirmar si los archivos de habla locales están listos en la computadora de tu diario, así que las grabaciones pueden esperar hasta que eso se revise.

journal.window.thinking.confidential.off.body.dynamic.key = el razonamiento nuevo vuelve a usar tu clave de { $provider }. { $speech_clause } todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.dynamic.chatgpt = el razonamiento nuevo vuelve a tu cuenta de ChatGPT. { $speech_clause } todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.dynamic.endpoint = el razonamiento nuevo vuelve a tu endpoint personalizado. { $speech_clause } todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.dynamic.local = el razonamiento nuevo vuelve a tu modelo local. { $speech_clause } todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.

journal.window.thinking.confidential.off.body.dynamic.pause = el razonamiento nuevo se pausa hasta que elijas otra forma de razonar. { $speech_clause } todo lo que ya está en tu diario se queda como está. desactivar esta opción aquí no cambia nada en el portal de servicios.
journal.window.thinking.confidential.off.speech.clause.will.use.installed = la transcripción de audio vuelve a la computadora de tu diario, y { $language } usará archivos de habla que ya están ahí, sin descarga adicional.

journal.window.agents.connection.journals.computer = la computadora de tu diario

journal.window.agents.error.local.network.closed = tu diario está cerrado a los dispositivos de tu red. abre el acceso a la red local en la computadora donde funciona tu diario antes de activar agentes en tu red.

journal.window.agents.label.full.url = URL completa

journal.window.agents.label.short.address = dirección de solstone.me

journal.window.agents.lan.invalid.paired.closed = el archivo de configuración de tu diario tiene un valor para esta opción que tu diario no entiende, así que la mantiene desactivada. abre el acceso a la red local en la computadora donde funciona tu diario y luego activa esta opción, o actívala ahí, para reemplazar ese valor.

journal.window.agents.lan.off.paired.closed = para permitir que los agentes en otros dispositivos de tu wifi o VPN se conecten con tu diario, abre primero el acceso a la red local en la computadora donde funciona tu diario.

journal.window.agents.me.pairing.cue = para conectar un agente nuevo, primero debes obtener un código de vinculación de un solo uso en "conectar un agente".

journal.window.agents.own.minimized.note = los agentes locales pueden conectarse directamente si están en la computadora donde funciona tu diario.

journal.window.agents.pair.browser.check.prefix = tu navegador abre la página de tu diario. revisa que la dirección empiece con { $address } antes de continuar.


journal.window.agents.pair.chatgpt.short.address.label = tu dirección de solstone.me (para el plugin de solstone en ChatGPT)

journal.window.agents.pair.code.copy.label = copiar código de vinculación

journal.window.agents.pair.code.expiry.expired = este código venció.

journal.window.agents.pair.code.expiry.minutes = { $quantity ->
    [one] funciona una vez · vence en { $count } min.
    [many] funciona una vez · vence en { $count } min.
   *[other] funciona una vez · vence en { $count } min.
    }

journal.window.agents.pair.code.expiry.under.minute = funciona una vez · vence en menos de un minuto.

journal.window.agents.pair.code.making = creando un código de vinculación…

journal.window.agents.pair.needs.local = Tiles (tiles.run) se conecta en la computadora donde funciona tu diario. activa primero agentes en el mismo dispositivo que tu diario.

journal.window.agents.pair.needs.relay = { $agent_name } se conecta desde la web, así que activa primero solstone.me (o tu propio dominio).

journal.window.agents.pair.pick.agent.first = elige un agente arriba para obtener su código de vinculación y los pasos de configuración.

journal.window.agents.pair.relay.turning.on = solstone.me todavía se está activando. vuelve aquí cuando esté listo.

journal.window.agents.pair.route.label = ruta de conexión

journal.window.agents.pair.which.agent = ¿qué agente vas a conectar?

journal.window.agents.permission.facets.choose = elige qué facetas puede ver este agente

journal.window.agents.permission.presets.label = preajustes rápidos

journal.window.agents.status.remote.lan.port = otra cosa en la computadora de tu diario está usando una de las direcciones de red del diario.

journal.window.agents.status.remote.local.and.me = los agentes en la computadora de tu diario, y en cualquier lugar a través de solstone.me, pueden conectar con tu diario.

journal.window.agents.status.remote.local.down = los agentes en la computadora de tu diario no pueden conectar con tu diario ahora mismo.

journal.window.agents.status.remote.local.me.offline = los agentes en la computadora de tu diario pueden conectar con tu diario. solstone.me no conecta con tu diario ahora mismo.

journal.window.agents.status.remote.local.me.stopped = los agentes en la computadora de tu diario pueden conectar con tu diario. solstone.me no funciona en esa computadora.

journal.window.agents.status.remote.local.only = los agentes en la computadora de tu diario pueden conectar con tu diario.

journal.window.agents.status.remote.local.port = otra cosa en la computadora de tu diario está usando la dirección del diario para agentes.

journal.window.oauth.closed.continue = continuar con mi código

journal.window.oauth.closed.open.app = abrir la app de solstone

journal.window.oauth.closed.step.one = abre tu diario y ve a agentes › conectar un agente.

journal.window.oauth.closed.step.three = vuelve a esta pestaña y elige "continuar con mi código".

journal.window.oauth.closed.step.two = elige tu agente para obtener un código de vinculación.

journal.window.oauth.code.matched = el código coincidió

journal.window.oauth.code.placeholder = XXXX XXXX

journal.window.oauth.connect.with.everyday = conectar { $client_name } con acceso cotidiano

journal.window.oauth.connect.with.everything = conectar { $client_name } con acceso a todo

journal.window.oauth.error.locked.heading = este código de vinculación está bloqueado.

journal.window.oauth.facets.all.detail = abarca tu diario completo, incluidas las entradas sin faceta y cualquier faceta que agregues después. desmarca esta opción para limitar este agente a facetas específicas.

journal.window.oauth.facets.choose.for = elige qué facetas puede ver { $client_name }

journal.window.oauth.facets.empty.hint = tu diario todavía no tiene facetas. mantén marcada la casilla "todas las facetas de tu diario" hasta que crees algunas.

journal.window.oauth.preset.custom = personalizado

journal.window.oauth.preset.everyday = cotidiano

journal.window.oauth.preset.everything = todo

journal.window.oauth.preset.label = nivel de acceso

journal.window.oauth.receipt.band.everyday = contexto cotidiano

journal.window.oauth.receipt.band.extras = opciones adicionales

journal.window.oauth.receipt.band.sensitive = personal y sensible

journal.window.oauth.receipt.can.save = puede guardar

journal.window.oauth.receipt.extra.audio = fragmentos de audio

journal.window.oauth.receipt.extra.cycle = ciclo y embarazo

journal.window.oauth.receipt.extra.screenshots = capturas de pantalla

journal.window.oauth.receipt.facets.all = todas las facetas de tu diario

journal.window.oauth.receipt.facets.note = abarca tu diario completo, incluidas las entradas sin faceta y cualquier faceta que agregues después

journal.window.oauth.receipt.kinds = tipos

journal.window.oauth.receipt.kinds.count.all = todos los { $total } incluidos

journal.window.oauth.receipt.kinds.count.partial = { $included } de { $total } incluidos · { $excluded } sin incluir

journal.window.oauth.receipt.own.notes = sus propias notas

journal.window.oauth.receipt.sr.included = tipo incluido:

journal.window.oauth.receipt.sr.not.included = tipo no incluido:

journal.window.oauth.receipt.status.included = grupo incluido

journal.window.oauth.receipt.status.left.out = sin incluir

journal.window.oauth.receipt.status.partial = el acceso incluye { $included } de { $total }

journal.window.oauth.reconnect.current.access = acceso actual

journal.window.oauth.reconnect.edit.action = editar permisos

journal.window.oauth.reconnect.edit.heading = cambiar lo que { $agent_name } puede ver

journal.window.oauth.step.one = paso 1 de 2

journal.window.oauth.step.two = paso 2 de 2

journal.window.oauth.step.two.reconnect = paso 2 de 2 · reconectar

journal.window.agents.permission.kind.social.label = redes sociales

journal.window.agents.permission.kind.social.description = publicaciones, artículos, imágenes, archivos adjuntos, comentarios, reacciones, tus contactos, datos de perfil y otra actividad de las redes sociales que agregaste, como Bluesky, Facebook o LinkedIn. esto incluye lo que no era público y cualquier red social que agregues más adelante. el permiso de mensajes cubre los chats y el de calendario, los eventos.

journal.window.agents.activity.reason.read.social = esta conexión no tiene permiso para leer redes sociales

journal.window.agents.permission.summary.transcripts.with.audio = { $label } (con audio)

journal.window.agents.permission.summary.screen.with.screenshots = { $label } (con capturas de pantalla)

journal.window.agents.permission.summary.audio = audio

journal.window.agents.permission.summary.screenshots = capturas de pantalla

journal.window.agents.tiles.permission.heading = mosaicos

journal.window.agents.tiles.permission.label = leer y sugerir mosaicos

journal.window.agents.tiles.permission.description = lee los archivos de cualquier mosaico y sugiere mosaicos nuevos o actualizaciones para que los revises en la vista de mosaicos. no puede leer lo que guarda un mosaico, y solo tú puedes agregar o actualizar mosaicos.

journal.window.agents.tiles.permission.summary = leer y sugerir mosaicos

journal.window.agents.permission.summary.with.tiles = { $read } · { $tiles }

journal.window.agents.tiles.permission.unreadable = no se pudo leer el permiso de mosaicos en este momento. el acceso a los mosaicos sigue desactivado hasta que tu diario pueda leerlo de nuevo.

journal.window.agents.connection.permissions.heading.all = permisos para { $agent_name }

journal.window.agents.visible.text.access = acceso

journal.window.agents.button.label.change.permissions = cambiar permisos

journal.window.oauth.receipt.tiles.note = las sugerencias esperan tu revisión en la vista de mosaicos

journal.window.oauth.scope.required.after.code.tiles = elige al menos un tipo de material o elige leer y sugerir mosaicos. si eliges tipos de material, mantén marcadas todas las facetas de tu diario o elige al menos una faceta.

journal.window.oauth.reconnect.edit.heading.all = cambiar permisos para { $agent_name }
journal.window.agents.permission.kind.transaction.rows.description = incluye montos y monedas. las coordenadas de los comercios siguen tu configuración de lugares.
journal.window.agents.permission.kind.transaction.rows.label = filas sin procesar de transacciones
journal.window.thinking.keys.worked.date = tu clave de { $provider_name } funcionó el { $checked_at }
journal.window.thinking.keys.worked.undated = tu clave de { $provider_name } funcionó en la última revisión. se desconoce la fecha.
journal.window.thinking.runs.answer.truncated = el modelo alcanzó su límite antes de terminar la respuesta.

journal.window.agents.activity.outcome.refused = rechazado
journal.window.agents.activity.outcome.served = entregado
journal.window.agents.activity.outcome.stored = guardado
journal.window.stats.day.state.unknown = estado no disponible
journal.window.stats.reprocess.saved = solicitud guardada.
journal.window.stats.reprocess.unconfirmed = no se pudo confirmar esa solicitud. vuelve a intentarlo.
journal.window.stats.tokens.rollup.peak = { $quantity ->
    [one] pico: { $count } token
    [many] pico: { $count } de tokens
   *[other] pico: { $count } tokens
}

journal.window.agents.activity.asked.nothing = no dio palabras de búsqueda ni fechas.

journal.window.agents.activity.asked.query = "{ $query }"

journal.window.agents.activity.asked.range = { $day_from } a { $day_to }

journal.window.agents.activity.asked.since = desde { $day_from }

journal.window.agents.activity.asked.through = hasta { $day_to }

journal.window.agents.activity.counts.none = no hay solicitudes en esta lista.

journal.window.agents.activity.item.entity = entidad: { $name }

journal.window.agents.activity.item.facet = faceta: { $name }

journal.window.agents.activity.item.memory = recuerdo guardado

journal.window.agents.activity.item.other = un elemento en tu diario

journal.window.agents.activity.item.page = página web

journal.window.agents.activity.item.photo = foto

journal.window.agents.activity.item.record = registro del diario

journal.window.agents.activity.item.screen = texto de pantalla

journal.window.agents.activity.item.summary = resumen

journal.window.agents.activity.item.transcript = transcripción

journal.window.agents.activity.item.week = semana de { $day }

journal.window.agents.activity.released.count = { $quantity ->
        [one] { $count } elemento entregado
        [many] { $count } de elementos entregados
       *[other] { $count } elementos entregados
    }

journal.window.agents.activity.released.more = { $quantity ->
        [one] mostrar { $count } más
        [many] mostrar { $count } más
       *[other] mostrar { $count } más
    }

journal.window.agents.activity.released.partial = esta lista se recortó, así que se entregó más de lo que muestra.

journal.window.agents.activity.technical.note = la solicitud y el resultado tal como los registró tu diario.

journal.window.agents.permission.changes.apply = los cambios se aplican a partir de su próxima solicitud.

journal.window.stats.backlog.older.waiting.count = { $quantity ->
        [one] { $count } elemento de antes de los últimos 30 días sigue en espera de redactarse.
        [many] { $count } de elementos de antes de los últimos 30 días siguen en espera de redactarse.
       *[other] { $count } elementos de antes de los últimos 30 días siguen en espera de redactarse.
    }

journal.window.stats.backlog.waiting.count = { $quantity ->
        [one] { $count } elemento en tu diario sigue en espera de redactarse.
        [many] { $count } de elementos en tu diario siguen en espera de redactarse.
       *[other] { $count } elementos en tu diario siguen en espera de redactarse.
    }

journal.window.thinking.chatgpt.training = en un plan personal de ChatGPT, OpenAI puede usar lo que envía tu diario para entrenar su IA. puedes desactivar "Mejorar el modelo para todos" en los { $controls_start }controles de datos de ChatGPT{ $controls_end }, aunque OpenAI no dice si eso cubre apps como esta.

journal.window.thinking.keys.google.free.use = con una clave gratuita de Google (una sin la facturación de API activada), Google puede usar lo que envía tu diario para mejorar sus productos y entrenar su IA, y es posible que lo lean personas. los términos de Google dicen que no se deben usar claves gratuitas para información personal, confidencial o sensible, y tu diario puede contener las tres. sugerimos activar la facturación de API: Google dice que entonces no usa lo que envía tu diario para mejorar sus productos. en el EEE, Suiza y el Reino Unido, Google también aplica esto a las claves gratuitas.

journal.window.thinking.run.read.activities = { $quantity ->
        [one] leyó { $count } actividad de { $day }.
        [many] leyó { $count } de actividades de { $day }.
       *[other] leyó { $count } actividades de { $day }.
    }

journal.window.thinking.run.read.activities.since = { $quantity ->
        [one] leyó { $count } actividad de { $day } y lo que tu diario procesó desde { $start_time }.
        [many] leyó { $count } de actividades de { $day } y lo que tu diario procesó desde { $start_time }.
       *[other] leyó { $count } actividades de { $day } y lo que tu diario procesó desde { $start_time }.
    }

journal.window.thinking.run.read.activities.stories = { $quantity ->
        [one] leyó { $count } actividad de { $day } y su relato completo.
        [many] leyó { $count } de actividades de { $day } y el relato completo de { $stories } de ellas.
       *[other] leyó { $count } actividades de { $day } y el relato completo de { $stories } de ellas.
    }

journal.window.thinking.run.read.entries = { $quantity ->
        [one] leyó { $count } entrada de { $day }.
        [many] leyó { $count } de entradas de { $day }.
       *[other] leyó { $count } entradas de { $day }.
    }

journal.window.thinking.run.read.incomplete = no pudo leer todo lo de ese día.

journal.window.thinking.runs.column.ran = inicio

journal.window.thinking.runs.group.completed = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } completada.
    [many] { $runs_count } de ejecuciones de { $talent_name } completadas.
   *[other] { $runs_count } ejecuciones de { $talent_name } completadas.
    }

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } completada, { $duration }.
    [many] { $runs_count } de ejecuciones de { $talent_name } completadas, { $duration } cada una.
   *[other] { $runs_count } ejecuciones de { $talent_name } completadas, { $duration } cada una.
    }

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } completada en { $model_name }.
    [many] { $runs_count } de ejecuciones de { $talent_name } completadas en { $model_name }.
   *[other] { $runs_count } ejecuciones de { $talent_name } completadas en { $model_name }.
    }

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } completada en { $model_name }, { $duration }.
    [many] { $runs_count } de ejecuciones de { $talent_name } completadas en { $model_name }, { $duration } cada una.
   *[other] { $runs_count } ejecuciones de { $talent_name } completadas en { $model_name }, { $duration } cada una.
    }

journal.window.thinking.runs.group.failed = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } falló.
    [many] { $runs_count } de ejecuciones de { $talent_name } fallaron.
   *[other] { $runs_count } ejecuciones de { $talent_name } fallaron.
    }

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } falló, { $duration }.
    [many] { $runs_count } de ejecuciones de { $talent_name } fallaron, { $duration } cada una.
   *[other] { $runs_count } ejecuciones de { $talent_name } fallaron, { $duration } cada una.
    }

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } falló en { $model_name }.
    [many] { $runs_count } de ejecuciones de { $talent_name } fallaron en { $model_name }.
   *[other] { $runs_count } ejecuciones de { $talent_name } fallaron en { $model_name }.
    }

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } falló en { $model_name }, { $duration }.
    [many] { $runs_count } de ejecuciones de { $talent_name } fallaron en { $model_name }, { $duration } cada una.
   *[other] { $runs_count } ejecuciones de { $talent_name } fallaron en { $model_name }, { $duration } cada una.
    }

journal.window.thinking.runs.group.model.line = se ejecutaron en { $model_name }.

journal.window.thinking.runs.group.running = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } sigue en curso.
    [many] { $runs_count } de ejecuciones de { $talent_name } siguen en curso.
   *[other] { $runs_count } ejecuciones de { $talent_name } siguen en curso.
    }

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
    [one] { $runs_count } ejecución de { $talent_name } sigue en curso en { $model_name }.
    [many] { $runs_count } de ejecuciones de { $talent_name } siguen en curso en { $model_name }.
   *[other] { $runs_count } ejecuciones de { $talent_name } siguen en curso en { $model_name }.
    }

journal.window.thinking.runs.status.completed = completada

journal.window.thinking.runs.status.running = en curso

journal.window.thinking.runs.updated.days.reason = algo se agregó o cambió en estos días después de su último razonamiento diario, o ese razonamiento todavía no terminó.

journal.window.thinking.runs.updated.days.year = { $quantity ->
        [one] { $year } · { $count } día
        [many] { $year } · { $count } de días
       *[other] { $year } · { $count } días
    }

journal.window.agents.activity.tally.deleted = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } original eliminado
    [many] { $number_start }{ $count }{ $number_end } de originales eliminados
    *[other] { $number_start }{ $count }{ $number_end } originales eliminados
    }

journal.window.agents.activity.tally.empty = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } sin coincidencias
    [many] { $number_start }{ $count }{ $number_end } sin coincidencias
    *[other] { $number_start }{ $count }{ $number_end } sin coincidencias
    }

journal.window.agents.activity.tally.error = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } no se pudo completar
    [many] { $number_start }{ $count }{ $number_end } no se pudieron completar
    *[other] { $number_start }{ $count }{ $number_end } no se pudieron completar
    }

journal.window.agents.activity.tally.refused = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } rechazada
    [many] { $number_start }{ $count }{ $number_end } rechazadas
    *[other] { $number_start }{ $count }{ $number_end } rechazadas
    }

journal.window.agents.activity.tally.replayed = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } ya guardada
    [many] { $number_start }{ $count }{ $number_end } ya guardadas
    *[other] { $number_start }{ $count }{ $number_end } ya guardadas
    }

journal.window.agents.activity.tally.served = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } atendida
    [many] { $number_start }{ $count }{ $number_end } atendidas
    *[other] { $number_start }{ $count }{ $number_end } atendidas
    }

journal.window.agents.activity.tally.stored = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } guardada
    [many] { $number_start }{ $count }{ $number_end } guardadas
    *[other] { $number_start }{ $count }{ $number_end } guardadas
    }

journal.window.agents.activity.tally.uncertain = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } resultado desconocido
    [many] { $number_start }{ $count }{ $number_end } de resultados desconocidos
    *[other] { $number_start }{ $count }{ $number_end } resultados desconocidos
    }

journal.window.agents.connection.replay.disconnected.route = { $route ->
    [local] tu diario desconectó a { $agent_name } en la computadora de tu diario porque el token que { $agent_name } usa para seguir conectado se usó dos veces. vuelve a conectarlo con un código de vinculación nuevo.
    [lan] tu diario desconectó a { $agent_name } en tu red porque el token que { $agent_name } usa para seguir conectado se usó dos veces. vuelve a conectarlo con un código de vinculación nuevo.
    [relay] tu diario desconectó a { $agent_name } en solstone.me porque el token que { $agent_name } usa para seguir conectado se usó dos veces. vuelve a conectarlo con un código de vinculación nuevo.
    [byo] tu diario desconectó a { $agent_name } en tu propio dominio porque el token que { $agent_name } usa para seguir conectado se usó dos veces. vuelve a conectarlo con un código de vinculación nuevo.
   *[other] tu diario desconectó a { $agent_name } porque el token que { $agent_name } usa para seguir conectado se usó dos veces. vuelve a conectarlo con un código de vinculación nuevo.
    }

journal.window.agents.memory.receipt.erase.when = { $when ->
    [today] se borra hoy a menos que lo recuperes.
    [tomorrow] se borra mañana a menos que lo recuperes.
   *[date] se borra el { $erase_day } a menos que lo recuperes.
    }

journal.window.thinking.lane.switch.local.from.endpoint = el procesamiento se ejecutará directamente en la computadora de tu diario. tu endpoint queda guardado. puedes volver al endpoint cuando quieras.

journal.window.thinking.chatgpt.store.unavailable = tu diario no puede abrir su acceso de ChatGPT ahora. recarga esta página para volver a intentarlo. si sigue pasando, revisa que el almacén de claves en la computadora de tu diario, como el llavero en linux, esté en ejecución y desbloqueado.

journal.window.agents.activity.filters.waiting = estas opciones todavía no se aplicaron.

journal.window.agents.agent.gone = ese agente ya no está conectado.

journal.window.backup.offload.counting.again = se contó { $counted_at }. contando de nuevo ahora.

journal.window.backup.status.last.attempt.completed.running = tu última copia de seguridad terminó ({ $completed_at }). hay una en curso ahora.

journal.window.backup.status.link.failing.guide = cuando la copia de seguridad no funciona

journal.window.backup.status.schedule.running = hay una copia de seguridad en curso ahora.

journal.window.items.show.newer = mostrar más recientes ({ $remaining } por mostrar)

journal.window.thinking.runs.all.day = ejecuciones del { $day }

journal.window.thinking.runs.find.experiences = buscar experiencias en una faceta

journal.window.thinking.runs.quoted.task = "{ $task }"

journal.window.thinking.runs.review.experiences = revisar si hay experiencias superpuestas

journal.window.thinking.runs.suggest.facts = sugerir hechos sobre entidades

journal.window.talent.story.speech.someone = Alguien dijo: "{ $quote }"

journal.window.talent.story.speech.someone.more = { $said } "{ $quote }"
