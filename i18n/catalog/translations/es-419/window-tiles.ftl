journal.window.agents.name.tiles.run = Tiles (tiles.run)

journal.window.agents.pair.tiles.authenticate.disambiguated = con el plugin de solstone instalado, Tiles (tiles.run) ya tiene la dirección. en el chat de Tiles (tiles.run), escribe { $command } { $copy_button }

journal.window.agents.pair.tiles.helper = asistente de IA local en tiles.run, distinto de los mosaicos de tu diario.

journal.window.agents.tiles.disabled = { $agent_name } no puede leer archivos de mosaicos ni sugerir mosaicos a través de esta conexión. las sugerencias anteriores siguen en la vista de mosaicos.

journal.window.agents.tiles.enabled = hasta que desactives esta opción, { $agent_name } puede leer los archivos de cualquier mosaico, pero no los datos que guarda el mosaico. puede sugerir mosaicos nuevos, cambios en sus propios mosaicos y copias de otros. solo tú puedes agregar, actualizar o abrir mosaicos.

journal.window.agents.tiles.heading = mosaicos sugeridos

journal.window.agents.tiles.open.link = abrir mosaicos

journal.window.agents.tiles.toggle.label = permitir sugerencias de mosaicos

journal.window.agents.tiles.waiting.count = { $quantity ->
        [one] { $agent_name } sugirió 1 mosaico
        [many] { $agent_name } sugirió { $count } mosaicos
       *[other] { $agent_name } sugirió { $count } mosaicos
    }

journal.window.more.tiles.state.counts = { $quantity ->
        [one] 1 mosaico
        [many] { $count } mosaicos
       *[other] { $count } mosaicos
    }

journal.window.more.tiles.state.empty = todavía ninguno

journal.window.more.tiles.state.suggested = { $quantity ->
        [one] 1 en espera
        [many] { $count } en espera
       *[other] { $count } en espera
    }

journal.window.more.tiles.state.updates = { $quantity ->
        [one] 1 actualización
        [many] { $count } actualizaciones
       *[other] { $count } actualizaciones
    }

journal.window.tiles.action.add = agregar mosaico

journal.window.tiles.action.cancel = cancelar

journal.window.tiles.action.check.update = buscar actualización

journal.window.tiles.action.checking.update = buscando…

journal.window.tiles.action.close = cerrar

journal.window.tiles.action.copied = copiado

journal.window.tiles.action.copy.prompt = copiar indicación

journal.window.tiles.action.more.aria = más acciones para { $name }

journal.window.tiles.action.open = abrir

journal.window.tiles.action.pin = anclar en inicio

journal.window.tiles.action.pin.aria = anclar { $name } en inicio en la app de solstone

journal.window.tiles.action.pinned = anclado en inicio

journal.window.tiles.action.remove = quitar

journal.window.tiles.action.retry = reintentar

journal.window.tiles.action.unpin.aria = desanclar { $name } de inicio en la app de solstone

journal.window.tiles.action.update.file = actualizar desde un archivo

journal.window.tiles.add.address.helper = pega una dirección pública de mosaico completa, como at://handle/ing.dasl.masl/... tu diario obtiene ese paquete exacto una sola vez.

journal.window.tiles.add.address.invalid = escribe una dirección pública de mosaico completa, como at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.label = dirección pública del mosaico

journal.window.tiles.add.address.placeholder = at://handle/ing.dasl.masl/...

journal.window.tiles.add.address.submit = obtener y agregar

journal.window.tiles.add.address.submitting = obteniendo…

journal.window.tiles.add.duplicate.jump = mostrar el mosaico que ya está

journal.window.tiles.add.error.heading = no se pudo agregar este mosaico.

journal.window.tiles.add.file.button = elegir archivo .tile

journal.window.tiles.add.file.drop = o suelta aquí un archivo .tile.


journal.window.tiles.add.file.missing = elige primero un archivo .tile.

journal.window.tiles.add.file.selected = seleccionado: { $filename } ({ $size })

journal.window.tiles.add.file.submit = agregar mosaico

journal.window.tiles.add.file.submitting = agregando…

journal.window.tiles.add.file.too.large = ese archivo supera el límite de 6 MB. elige un archivo .tile más pequeño.


journal.window.tiles.add.heading = agregar un mosaico

journal.window.tiles.add.intro = un mosaico puede leer tu diario, pero no puede cambiarlo, y solo se ejecuta cuando lo abres en la app de solstone.

journal.window.tiles.add.pin.checkbox = anclar también en inicio en la app de solstone

journal.window.tiles.add.receipt = se agregó { $name }.

journal.window.tiles.add.receipt.pinned = se agregó { $name } y se ancló en inicio en la app de solstone.

journal.window.tiles.add.tab.address = dirección pública

journal.window.tiles.add.tab.file = archivo .tile

journal.window.tiles.add.tabs.aria = cómo agregar un mosaico

journal.window.tiles.added.count = { $quantity ->
        [one] 1 mosaico
        [many] { $count } mosaicos
       *[other] { $count } mosaicos
    }

journal.window.tiles.added.heading = en tu diario

journal.window.tiles.detail.address = dirección pública: { $uri }

journal.window.tiles.detail.readonly = solo lectura. al abrirse en la app de solstone, este mosaico puede leer tu diario y no puede agregarle nada, cambiarlo ni eliminarlo. guarda su propia configuración, aparte.

journal.window.tiles.detail.version = versión { $cid }

journal.window.tiles.empty.body = pídele a un agente conectado que haga una vista para tu diario, agrega un archivo .tile desde tu dispositivo o pega una dirección pública de mosaico.

journal.window.tiles.empty.heading = aún no hay mosaicos

journal.window.tiles.heading = mosaicos

journal.window.tiles.lede = abre un mosaico de tu diario, o ancla ese mosaico en inicio en la app de solstone.

journal.window.tiles.load.error.fallback = no se pudo conectar con tu diario ahora mismo. vuelve a intentarlo en un momento.

journal.window.tiles.load.error.heading = no se pudieron cargar tus mosaicos

journal.window.tiles.loading = cargando mosaicos…

journal.window.tiles.origin.agent = creado por { $agent }

journal.window.tiles.origin.atproto.handle = de @{ $handle }

journal.window.tiles.origin.atproto.nohandle = un mosaico público

journal.window.tiles.origin.file = agregado desde un archivo

journal.window.tiles.origin.file.named = agregado desde { $filename }

journal.window.tiles.placeholder.browser.open.mac = abrir en la app de solstone

journal.window.tiles.placeholder.offline.body = ahora mismo no se puede conectar con tu diario. vuelve a conectar para abrir este mosaico.

journal.window.tiles.placeholder.remove = quitar mosaico

journal.window.tiles.placeholder.unavailable.body = la app de solstone no pudo abrir la vista del mosaico. vuelve a intentarlo, o sigue administrando este mosaico aquí.

journal.window.tiles.placeholder.unavailable.heading = no se pudo abrir { $name } ahora mismo.

journal.window.tiles.placeholder.unsupported.body = este dispositivo o esta versión de la app todavía no tiene la vista aislada del mosaico. aquí todavía puedes anclar, actualizar o quitar { $name }.

journal.window.tiles.placeholder.unsupported.heading = este dispositivo o esta versión de la app todavía no puede abrir mosaicos.

journal.window.tiles.readonly.banner = este diario es de solo lectura ahora mismo. puedes revisar tu lista de mosaicos; abrir mosaicos y agregar, anclar, actualizar o quitar están desactivados.

journal.window.tiles.receipt.opened = se abrió { $name } en la app de solstone.

journal.window.tiles.receipt.pinned = se ancló { $name } en inicio en la app de solstone.

journal.window.tiles.receipt.unpinned = se desancló { $name } de inicio.

journal.window.tiles.receipt.up.to.date = { $name } ya está al día.

journal.window.tiles.receipt.update.found = hay una versión más nueva de { $name }. todavía no cambió nada.

journal.window.tiles.remove.body = tus recuerdos siguen intactos. quitar { $name } lo saca de inicio en la app de solstone y borra su configuración guardada.

journal.window.tiles.remove.confirm = quitar mosaico

journal.window.tiles.remove.heading = ¿quitar este mosaico?

journal.window.tiles.remove.keep = conservar mosaico

journal.window.tiles.remove.receipt = se quitó { $name }. no se tocaron tus recuerdos.

journal.window.tiles.standard.note = los mosaicos se basan en Web Tiles, un estándar abierto.

journal.window.tiles.starter.heading = pídele un mosaico a tu agente

journal.window.tiles.starter.prompt.people = "hazme un mosaico que muestre con quién hablé más este mes."

journal.window.tiles.starter.prompt.places = "hazme un mosaico que liste los lugares que visité esta semana."

journal.window.tiles.starter.prompt.sleep = "hazme un mosaico que muestre mi sueño y mis pasos al caminar, lado a lado, de los últimos 14 días."

journal.window.tiles.suggested.action.add = agregar

journal.window.tiles.suggested.action.add.pin = agregar y anclar

journal.window.tiles.suggested.action.dismiss = descartar

journal.window.tiles.suggested.count = { $quantity ->
        [one] 1 en espera
        [many] { $count } en espera
       *[other] { $count } en espera
    }

journal.window.tiles.suggested.heading = sugeridos por tus agentes

journal.window.tiles.suggested.meta = sugerido por { $agent } · todavía no se agregó

journal.window.tiles.suggested.note = un mosaico puede leer tu diario, pero no puede cambiarlo, y solo se ejecuta cuando lo abres. los agentes no pueden agregar ni anclar mosaicos por su cuenta.

journal.window.tiles.suggested.receipt.added = se agregó { $name }.

journal.window.tiles.suggested.receipt.added.pinned = se agregó { $name } y se ancló en inicio en la app de solstone.

journal.window.tiles.suggested.receipt.dismissed = se descartó el mosaico sugerido. no se tocó tu diario.

journal.window.tiles.update.action.apply = actualizar

journal.window.tiles.update.action.dismiss = descartar

journal.window.tiles.update.banner = hay una versión más nueva. no cambia nada hasta que la actualices. tu configuración guardada sigue igual.

journal.window.tiles.update.file.loaded = se cargó una versión más nueva de { $name }. elige actualizar cuando quieras.

journal.window.tiles.update.meta.agent = enviada por { $agent } · versión { $cid }

journal.window.tiles.update.meta.atproto = versión pública nueva · { $cid }

journal.window.tiles.update.meta.file = versión nueva desde un archivo · { $cid }

journal.window.tiles.update.receipt.applied = se actualizó { $name }. tu configuración guardada sigue igual.

journal.window.tiles.update.receipt.dismissed = se descartó la versión más nueva de { $name }.

journal.window.tiles.update.wasm.hint = esta versión más nueva parece usar WebAssembly, que no es compatible con la vista de mosaicos de la app de solstone.

journal.window.tiles.wasm.hint = parece usar WebAssembly, que no es compatible con la vista de mosaicos de la app de solstone.

journal.window.view.tiles.description = ver, agregar y administrar los mosaicos de tu diario

journal.window.view.tiles.label = mosaicos

journal.window.view.tiles.source = se basa en Web Tiles, un estándar abierto
journal.window.tiles.offers.dismissed = sugerencia descartada.
journal.window.tiles.offers.heading = mosaicos para probar
journal.window.tiles.offers.note = un mosaico puede leer tu diario, pero no puede cambiarlo, y solo se ejecuta cuando lo abres.
journal.window.tiles.offers.public = tu diario descarga este mosaico público cuando lo agregas.
journal.window.tiles.offers.unavailable = no se pudieron cargar los mosaicos para probar.

journal.window.tiles.lede.browser = los mosaicos se abren en la app de solstone. aquí puedes agregarlos, anclarlos y quitarlos.

journal.window.view.tiles.keywords = mosaicos, mosaicos web, vistas, apps, dasl

journal.window.tiles.add.file.limits = hasta 4 MB de contenido y 6 MB de subida.

journal.window.tiles.suggested.action.add.named = agregar { $name }

journal.window.tiles.suggested.action.add.pin.named = agregar y anclar { $name }

journal.window.tiles.suggested.action.dismiss.named = descartar { $name }

journal.window.tiles.offers.action.restore = volver a mostrar

journal.window.tiles.offers.action.restore.named = volver a mostrar { $name }

journal.window.tiles.offers.dismissed.heading = descartados

journal.window.tiles.offers.restored = { $name } está de vuelta en "mosaicos para probar".
