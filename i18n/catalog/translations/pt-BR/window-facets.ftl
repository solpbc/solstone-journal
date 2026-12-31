journal.setup.cancel.admission = admissão do instalador indisponível

journal.setup.cancel.attempt = tentativa do instalador indisponível

journal.setup.cancel.busy = o instalador ainda detém a trava de instalação

journal.setup.cancel.changed = a tentativa de instalação mudou

journal.setup.cancel.failed = falha ao cancelar

journal.setup.cancel.identity = a identidade do instalador está indisponível

journal.setup.cancel.owner = processo responsável pelo instalador indisponível

journal.setup.cleanup.legacy.log = falha ao limpar o alias de registro antigo: { $error }

journal.setup.cleanup.retired.support = falha ao limpar o estado do portal de suporte descontinuado: { $error }

journal.setup.recovery.check = verificar estado da restauração

journal.setup.recovery.checking = verificando o estado da restauração…

journal.setup.recovery.continue = continuar restauração

journal.setup.recovery.credentials.incomplete = digite as duas credenciais de armazenamento.

journal.setup.recovery.credentials.update = atualizar credenciais de armazenamento

journal.setup.recovery.details = detalhes da restauração

journal.setup.recovery.key.hide = ocultar chave

journal.setup.recovery.key.label = chave de recuperação

journal.setup.recovery.key.required = digite sua chave de recuperação.

journal.setup.recovery.key.show = mostrar chave

journal.setup.recovery.region = região (opcional)

journal.setup.recovery.restoring = restaurando seu diário...

journal.setup.recovery.result.unread = não foi possível ler o resultado da restauração. verifique o estado da restauração.

journal.setup.recovery.secret.hide = ocultar segredo

journal.setup.recovery.secret.show = mostrar segredo

journal.setup.recovery.stop = parar restauração

journal.setup.recovery.stop.unread = não foi possível ler o resultado da parada. verifique o estado da restauração.

journal.setup.recovery.unavailable = não é possível usar o registro da restauração, então seu diário não está pronto. procure ajuda e deixe seu backup como está até lá: ele pode guardar a única cópia do seu diário.

journal.setup.recovery.unfinished = a restauração não terminou. digite sua chave de recuperação para continuar.

journal.window.access.notice.removed.body = isto não tem mais acesso.

journal.window.access.notice.still.body = isto ainda tem acesso.

journal.window.atmosphere.account = configurar seu acesso Atmosphere

journal.window.atmosphere.account.note = use este endereço de e-mail e esta senha para entrar na sua conta Atmosphere. seu diário mantém a conta no próprio servidor.

journal.window.atmosphere.account.open = abrir sua conta no servidor

journal.window.atmosphere.backup.restore.cta = restaurar de um backup

journal.window.atmosphere.backup.restore.desc = para restaurar seus posts, mídia e Espaços em um computador novo, é preciso um backup criptografado do servidor e sua chave de recuperação do diário (no solstone.me, restaure em um diário com a mesma atribuição de endereço de servidor). mantenha qualquer cópia anterior parada, para que dois servidores não atualizem a mesma identidade.

journal.window.atmosphere.backup.restore.title = restaurar em um computador novo

journal.window.atmosphere.backup.snapshot.cta = salvar backup criptografado

journal.window.atmosphere.backup.snapshot.desc = salva uma cópia criptografada do seu repositório Atmosphere, da mídia, dos Espaços e das chaves do servidor online, protegida por sua chave de recuperação do diário. é separada do backup do seu diário.

journal.window.atmosphere.backup.snapshot.pause.note = salvar um backup pausa o serviço Atmosphere por alguns segundos, para que a cópia fique consistente, e depois o reinicia automaticamente.

journal.window.atmosphere.backup.snapshot.title = backup criptografado do servidor

journal.window.atmosphere.change.handle.cta.apply = mudar para @{ $new_handle }

journal.window.atmosphere.change.handle.intro = seu ID permanente ({ $did }) e o endereço do servidor (https://{ $server_host }) continuam os mesmos. seu nome de usuário atual (@{ $current_handle }) continua ativo até o novo ser verificado nos dois sentidos.

journal.window.atmosphere.change.handle.old.managed.to.custom.note = mudar para seu próprio domínio remove o registro DNS de @{ $current_handle }, mas mantém esse nome reservado para seu ID permanente. ninguém mais pode pegá-lo, e você pode voltar a ele depois.

journal.window.atmosphere.change.handle.old.managed.to.managed.note = mudar para outro nome de usuário solstone.me remove o registro DNS de @{ $current_handle } e aposenta esse nome de forma permanente, para que ninguém possa pegá-lo de novo, nem você.

journal.window.atmosphere.change.handle.title = alterar seu nome de usuário público

journal.window.atmosphere.checked = última conexão pelo endereço público em { $time }.

journal.window.atmosphere.cleanup = seu nome foi aposentado. a remoção do DNS ainda está em andamento.

journal.window.atmosphere.confirm.ack.endpoint = aprovo a publicação do endereço do servidor do meu diário (https://{ $pds_hostname }) e do ID permanente em diretórios Atmosphere públicos, no DNS e em logs de certificados, sabendo que os logs de certificados ficam públicos de vez e que outros links públicos podem persistir.

journal.window.atmosphere.confirm.ack.endpoint.default = aprovo a publicação do endereço do servidor do meu diário (https://{ $pds_hostname }), do nome de usuário padrão (@{ $pds_hostname }) e do ID permanente em diretórios Atmosphere públicos, no DNS e em logs de certificados, sabendo que os logs de certificados ficam públicos de vez e que outros links públicos podem persistir.

journal.window.atmosphere.confirm.ack.endpoint.default.tunnel = aprovo a publicação do endereço do servidor do meu diário (https://{ $tunnel_host }), do nome de usuário padrão (@{ $tunnel_host }) e do ID permanente em diretórios Atmosphere públicos, sabendo que links públicos podem persistir.

journal.window.atmosphere.confirm.ack.endpoint.tunnel = aprovo a publicação do endereço do servidor do meu diário (https://{ $tunnel_host }) e do ID permanente em diretórios Atmosphere públicos, sabendo que links públicos podem persistir.

journal.window.atmosphere.confirm.ack.handle.custom.create = aprovo começar com @{ $server_host } e mudar para @{ $handle } quando meu registro DNS TXT, o ID permanente e o endereço do servidor coincidirem nos dois sentidos.

journal.window.atmosphere.confirm.ack.handle.custom.migrate = aprovo a associação de @{ $handle } ao meu ID permanente existente quando meu registro DNS TXT, o ID permanente e o endereço do servidor coincidirem nos dois sentidos.

journal.window.atmosphere.confirm.ack.handle.managed = aprovo a publicação de @{ $handle } no DNS do solstone.me e a associação dele ao meu ID permanente. entendo que abrir mão deste nome é definitivo e que ninguém pode pegá-lo de novo, nem eu.

journal.window.atmosphere.confirm.card1.body = seu diário continua privado e local. lembranças comuns nunca entram no seu servidor de dados pessoais, a menos que você as publique ou compartilhe. seu diário nunca envia sua chave de recuperação para sol pbc.

journal.window.atmosphere.confirm.card1.title = o que continua privado

journal.window.atmosphere.confirm.card2.body.custom.create = o endereço do servidor do seu diário (https://{ $pds_hostname }), o nome de usuário padrão (@{ $pds_hostname }) e o ID permanente são gravados primeiro em diretórios Atmosphere públicos, no DNS e em logs de certificados, para que seu diário possa fornecer o registro TXT exato para { $domain }. os logs de certificados ficam públicos de vez, e outros registros públicos podem continuar existindo depois que você parar, fechar seu acesso ou mudar para outro servidor.

journal.window.atmosphere.confirm.card2.body.custom.create.tunnel = o endereço do servidor do seu diário (https://{ $tunnel_host }), o nome de usuário padrão (@{ $tunnel_host }) e o ID permanente são gravados primeiro em diretórios Atmosphere públicos, para que seu diário possa fornecer o registro TXT exato para { $domain }. o DNS e os logs de certificados do seu túnel continuam públicos por conta própria, e os registros públicos da Atmosphere podem continuar existindo depois que você parar ou mudar para outro servidor.

journal.window.atmosphere.confirm.card2.body.custom.migrate = o endereço do servidor do seu diário (https://{ $pds_hostname }) e a atualização do seu ID permanente existente são gravados em diretórios Atmosphere públicos, no DNS e em logs de certificados, junto com a verificação de { $domain } pelo registro TXT _atproto. os logs de certificados ficam públicos de vez, e outros registros públicos podem continuar existindo depois que você parar, fechar seu acesso ou mudar para outro servidor.

journal.window.atmosphere.confirm.card2.body.custom.migrate.tunnel = o endereço do servidor do seu diário (https://{ $tunnel_host }) e a atualização do seu ID permanente existente são gravados em diretórios Atmosphere públicos, junto com a verificação de { $domain } pelo registro TXT _atproto. o DNS e os logs de certificados do seu túnel continuam públicos por conta própria, e os registros públicos da Atmosphere podem continuar existindo depois que você parar ou mudar para outro servidor.

journal.window.atmosphere.confirm.card2.body.default = o endereço do servidor do seu diário (https://{ $pds_hostname }), seu nome de usuário padrão (@{ $pds_hostname }) e seu ID permanente são gravados em diretórios Atmosphere públicos, no DNS e em logs de certificados. os logs de certificados ficam públicos de vez, e outros registros públicos podem continuar existindo depois que você parar, fechar seu acesso ou mudar para outro servidor.

journal.window.atmosphere.confirm.card2.body.default.tunnel = o endereço do servidor do seu diário (https://{ $tunnel_host }), seu nome de usuário padrão (@{ $tunnel_host }) e seu ID permanente são gravados em diretórios Atmosphere públicos. o DNS e os logs de certificados do seu túnel continuam públicos por conta própria, e os registros públicos da Atmosphere podem continuar existindo depois que você parar ou mudar para outro servidor.

journal.window.atmosphere.confirm.card2.body.managed = o endereço do servidor do seu diário (https://{ $pds_hostname }), seu ID permanente e o nome de usuário que você escolheu (@{ $handle }) são gravados em diretórios Atmosphere públicos, no DNS e em logs de certificados. os logs de certificados ficam públicos de vez, e outros registros públicos podem continuar existindo depois que você parar, abrir mão de um nome, fechar seu acesso ou mudar para outro servidor. abrir mão de @{ $handle } depois é definitivo, e ninguém pode pegá-lo de novo, nem você.

journal.window.atmosphere.confirm.card2.title = o que se torna público, e pode persistir

journal.window.atmosphere.confirm.card3.body.default.offline = a consulta ao vivo do nome de usuário, novos acessos, posts, carregamentos ao vivo e parte do acesso a Espaços privados ficam em pausa até seu diário voltar a ficar online. posts públicos já copiados por retransmissores podem continuar visíveis enquanto ele estiver offline.

journal.window.atmosphere.confirm.card3.body.dns.offline = seu nome de usuário ainda é resolvido no DNS. novos acessos, posts, carregamentos ao vivo e parte do acesso a Espaços privados ficam em pausa até seu diário voltar a ficar online. posts públicos já copiados por retransmissores podem continuar visíveis enquanto ele estiver offline.

journal.window.atmosphere.confirm.card3.title.offline = enquanto seu diário estiver offline

journal.window.atmosphere.confirm.card4.details.p1 = no solstone.me, sol pbc opera o host de retransmissão e a zona DNS. o retransmissor vê endereços de rede, horários, volume de tráfego e o nome de host do servidor, e não consegue ler o tráfego HTTPS criptografado que passa por ele.

journal.window.atmosphere.confirm.card4.details.p2 = sol pbc publica uma fixação DNS que restringe a emissão de certificados para o endereço de servidor gerado à chave de conta do Let's Encrypt do seu diário. o controle da zona DNS do solstone.me ainda permite alterar essa fixação e obter outro certificado, e certificados públicos deixam entradas permanentes nos registros de transparência de certificados.

journal.window.atmosphere.confirm.card4.details.p3 = para um nome de usuário @name.solstone.me escolhido, sol pbc publica um registro DNS TXT público que associa esse nome ao seu ID permanente. sol pbc só retira um nome de usuário solstone.me por violação das regras de nomes, abuso comprovado, engano ou infração de direitos, ou processo legal, com aviso e recurso onde a lei permite, e nunca o transfere para outra pessoa. no seu próprio domínio, é você quem publica e remove esse registro TXT no seu provedor de DNS.

journal.window.atmosphere.confirm.card4.details.p4 = seu servidor de dados pessoais é executado no seu diário como um processo gerenciado separado, com armazenamento e chaves próprios. as lembranças comuns do diário ficam separadas e não são acessíveis a ele. os Espaços privados podem ser lidos pelos hosts participantes que os recebem.

journal.window.atmosphere.confirm.card4.details.summary = como isso é protegido

journal.window.atmosphere.confirm.card4.surface.sme = seu diário guarda a própria chave TLS e executa o servidor localmente. o retransmissor do solstone.me repassa bytes criptografados que não consegue ler. sol pbc vê que houve uma conexão criptografada e guarda o vínculo entre seu acesso, este endereço de servidor e qualquer nome de usuário solstone.me.

journal.window.atmosphere.confirm.card4.surface.tunnel = sol pbc não está no caminho. seu túnel leva o tráfego Atmosphere de https://{ $tunnel_host } até seu diário, e seu diário atende apenas solicitações Atmosphere nesse listener.

journal.window.atmosphere.confirm.card4.title.sme = o que sol pbc vê

journal.window.atmosphere.confirm.card4.title.tunnel = seu próprio túnel

journal.window.atmosphere.confirm.cta.back = voltar

journal.window.atmosphere.confirm.cta.create.custom = criar conta e configurar DNS

journal.window.atmosphere.confirm.cta.create.default = criar conta no seu diário

journal.window.atmosphere.confirm.cta.create.managed = criar conta e publicar @{ $handle }

journal.window.atmosphere.confirm.cta.migrate = começar a mudança para seu diário

journal.window.atmosphere.confirm.lead.create = nada foi publicado ainda. revise o que continua privado no seu diário e o que se torna público antes de criar sua conta.

journal.window.atmosphere.confirm.lead.migrate = nada mudou na sua conta atual ainda. revise o que se torna público antes de começar a mudança para seu diário.

journal.window.atmosphere.confirm.summary.handle = nome de usuário público

journal.window.atmosphere.confirm.summary.server = servidor no seu diário

journal.window.atmosphere.confirm.title = revisar antes de publicar

journal.window.atmosphere.detach.button = desassociar servidor do seu diário

journal.window.atmosphere.detach.confirm.changes = isto desativa de forma permanente o servidor no seu diário para https://{ $server_host }. os logs de certificados ficam públicos de vez, o histórico público do ID permanente pode persistir, e qualquer registro DNS ativo continua publicado até você removê-lo ou abrir mão dele.

journal.window.atmosphere.detach.confirm.commit = desassociar e desativar servidor

journal.window.atmosphere.detach.confirm.keep = manter servidor associado

journal.window.atmosphere.detach.confirm.reversibility = não é possível desfazer isto aqui. para executar esta identidade de novo depois, restaure um backup criptografado do servidor com sua chave de recuperação do diário. desassociar não altera nada no portal de serviços.

journal.window.atmosphere.detach.confirm.safe = as lembranças do seu diário e os backups criptografados que você salvou ficam intactos. a cópia parada do servidor é mantida no disco, desativada para que não possa enviar atualizações desatualizadas.

journal.window.atmosphere.detach.confirm.title = desassociar seu servidor Atmosphere?

journal.window.atmosphere.detach.receipt = servidor Atmosphere local desativado e desassociado. seu diário está intacto.

journal.window.atmosphere.dns.card.intro = adicione este registro para { $domain }. seu site, seu e-mail e o certificado do domínio que já existem ficam intactos.

journal.window.atmosphere.dns.card.title = adicione um registro TXT no seu provedor de DNS

journal.window.atmosphere.dns.conflict = o registro TXT não corresponde ao seu ID permanente. verifique se há um segundo registro ou um valor antigo.

journal.window.atmosphere.dns.cta.verify = verificar registro DNS

journal.window.atmosphere.dns.status.not.found = nenhum registro TXT _atproto foi encontrado para { $domain } ainda. alterações de DNS costumam levar alguns minutos, e às vezes até uma hora.

journal.window.atmosphere.dns.table.fqdn = nome completo

journal.window.atmosphere.dns.table.type = tipo

journal.window.atmosphere.dns.table.value = valor

journal.window.atmosphere.email = endereço de e-mail

journal.window.atmosphere.entry.back = todas as opções

journal.window.atmosphere.entry.existing.cta = usar uma conta existente

journal.window.atmosphere.entry.existing.cue = Bluesky ou qualquer servidor Atmosphere

journal.window.atmosphere.entry.existing.desc = já usa o Bluesky ou outro app Atmosphere? entre onde a conta está ou mova-a para seu diário.

journal.window.atmosphere.entry.existing.title = já tenho uma conta Atmosphere

journal.window.atmosphere.entry.new.cta = configurar no seu diário

journal.window.atmosphere.entry.new.cue = seu diário é seu servidor de dados pessoais

journal.window.atmosphere.entry.new.desc = crie uma identidade Atmosphere nova, guardada direto no seu diário, no seu próprio computador.

journal.window.atmosphere.entry.new.title = começar uma conta Atmosphere no seu diário

journal.window.atmosphere.entry.remote.notice = você está vendo seu diário em outro dispositivo. comece a configuração da Atmosphere no computador do seu diário.

journal.window.atmosphere.existing.move.bsky.note = nomes de usuário que terminam em .bsky.social continuam com o Bluesky, então você pode usar o endereço do seu diário ou escolher um novo nome de usuário durante a configuração.

journal.window.atmosphere.existing.move.cta = continuar

journal.window.atmosphere.existing.move.desc = traga seu ID permanente, posts públicos, mídia e Espaços privados do Bluesky ou de outro servidor para seu diário, no seu próprio computador.

journal.window.atmosphere.existing.move.reassure = nada muda na sua conta atual até você revisar e confirmar na etapa final.

journal.window.atmosphere.existing.move.title = mover para seu diário

journal.window.atmosphere.existing.password = senha Atmosphere

journal.window.atmosphere.existing.signin.cta = entrar com Atmosphere

journal.window.atmosphere.existing.signin.desc = mantenha sua conta no Bluesky ou no seu servidor atual e conecte-a ao seu diário para compartilhar Espaços e vivências.

journal.window.atmosphere.existing.signin.note = seu servidor atual continua no comando. nada novo é publicado para seu diário.

journal.window.atmosphere.existing.signin.title = entrar onde a conta está

journal.window.atmosphere.existing.title = o que você quer fazer com sua conta?

journal.window.atmosphere.expired = sua confirmação expirou ou algo mudou. revise os detalhes de novo.

journal.window.atmosphere.failed = seu diário não conseguiu concluir esta etapa. verifique o estado atual antes de tentar novamente.

journal.window.atmosphere.handle.check.cta = verificar disponibilidade

journal.window.atmosphere.handle.input.domain.label = domínio ou subdomínio

journal.window.atmosphere.handle.input.sme.label = nome escolhido

journal.window.atmosphere.handle.lead = seu nome de usuário é como as pessoas encontram você e como você entra nos apps Atmosphere. você pode alterá-lo quando quiser sem perder seu ID permanente.

journal.window.atmosphere.handle.opt.default.desc = não precisa de um nome extra. responde enquanto seu diário está online; mude para um nome de usuário personalizado quando quiser, para que ele seja resolvido no DNS mesmo offline.

journal.window.atmosphere.handle.opt.default.title = manter @{ $default_handle }

journal.window.atmosphere.handle.opt.domain.desc = use um domínio que já é seu, como alice.example. seu site, e-mail e certificado de domínio ficam intactos.

journal.window.atmosphere.handle.opt.domain.title = usar seu próprio domínio

journal.window.atmosphere.handle.opt.sme.desc = por ordem de chegada, no seu próprio sistema de escrita. é resolvido no DNS mesmo quando seu diário está offline.

journal.window.atmosphere.handle.opt.sme.title = escolher @name.solstone.me

journal.window.atmosphere.handle.review.cta = solicitar revisão

journal.window.atmosphere.handle.state.available = @{ $handle } está disponível. nada é reservado nem publicado até você confirmar na etapa de revisão.

journal.window.atmosphere.handle.state.invalid = use de 2 a 24 caracteres sem misturar sistemas de escrita não relacionados, com pelo menos uma letra (combinações padrão de japonês e coreano são permitidas). dígitos e hifens internos simples são permitidos, sem emoji nem símbolos.

journal.window.atmosphere.handle.state.pending = @{ $handle } está reservado para você até { $deadline } enquanto a configuração termina.

journal.window.atmosphere.handle.state.review = @{ $handle } precisa de uma revisão antes de ser publicado. escolha outro nome agora ou solicite uma revisão (ele fica reservado por até 48 horas durante a revisão).

journal.window.atmosphere.handle.state.review.unavailable = @{ $handle } precisa de uma revisão antes de ser publicado, e não há capacidade de revisão disponível agora. escolha outro nome, mantenha seu nome de usuário padrão ou use seu próprio domínio.

journal.window.atmosphere.handle.state.unavailable = @{ $handle } não está disponível. tente outro nome, mantenha seu nome de usuário padrão ou use seu próprio domínio.

journal.window.atmosphere.handle.title = escolha seu nome de usuário

journal.window.atmosphere.inactive = sua conta Atmosphere não está ativa neste servidor. verifique sua mudança antes de começar de novo.

journal.window.atmosphere.invalid.domain = digite um domínio seu, como alice.example.

journal.window.atmosphere.loading = verificando a Atmosphere…

journal.window.atmosphere.migrate.in.awaiting.activation = a mudança para https://{ $server_host } foi assinada, e seu servidor Atmosphere ainda precisa ser ativado para concluir. não publique novos posts no servidor antigo. conclua a troca no seu diário.

journal.window.atmosphere.migrate.in.complete = mudança concluída. seu ID permanente continua o mesmo. entre de novo em https://{ $server_host } no Bluesky e em outros apps Atmosphere e configure senhas de app ou chaves de acesso conforme necessário (elas não são transferidas do servidor antigo).

journal.window.atmosphere.migrate.in.cta.activate = concluir a troca

journal.window.atmosphere.migrate.in.cta.resume = retomar transferência

journal.window.atmosphere.migrate.in.leg.blobs = copiando mídia ({ $synced } de { $total })

journal.window.atmosphere.migrate.in.leg.plc = confirmando a mudança assinada com seu servidor antigo

journal.window.atmosphere.migrate.in.leg.repo = copiando itens do repositório

journal.window.atmosphere.migrate.in.safe = antes da troca final assinada, seu servidor antigo continua ativo e você pode cancelar quando quiser.

journal.window.atmosphere.migration.note = continue no seu servidor. use o código de convite quando for solicitado. verifique se seus posts, mídia e Espaços estão lá antes de aprovar a mudança.

journal.window.atmosphere.migration.open = continuar sua mudança

journal.window.atmosphere.mismatch = digite o nome exato mostrado.

journal.window.atmosphere.move.guide = comece a transferência no seu novo servidor. mantenha este servidor em execução até você verificar seus posts, mídia e Espaços lá e confirmar que seu ID permanente aponta para o novo servidor.

journal.window.atmosphere.move.open = abrir página de transferência

journal.window.atmosphere.move.out.cta = começar a mudança

journal.window.atmosphere.move.out.host.note = você pode mover seu ID permanente para qualquer servidor Atmosphere que aceite transferências de entrada.

journal.window.atmosphere.move.out.safe.note = as lembranças do seu diário ficam intactas.

journal.window.atmosphere.move.out.title = mover sua identidade para outro servidor

journal.window.atmosphere.moved = seu ID permanente aponta para um servidor diferente. verifique sua conta Atmosphere lá antes de continuar.

journal.window.atmosphere.names = gerenciar nomes solstone.me

journal.window.atmosphere.names.empty = você não tem nomes solstone.me personalizados aqui.

journal.window.atmosphere.overview.endpoint.lapsed.cta = abrir o portal de serviços

journal.window.atmosphere.overview.endpoint.lapsed.detail = a conexão ao vivo fica em pausa enquanto o solstone.me não está ativo. o endereço do seu servidor continua reservado, qualquer registro DNS de nome de usuário continua no lugar (a consulta de um nome de usuário padrão fica em pausa enquanto a conexão está em pausa), e você pode mover sua identidade para outro servidor quando quiser. abra o portal de serviços para retomar a conexão.

journal.window.atmosphere.overview.handle.domain.lost = o registro DNS não corresponde

journal.window.atmosphere.overview.handle.verified = verificado no DNS

journal.window.atmosphere.overview.handle.verified.cached.detail = última verificação em { $last_verified_at }. é resolvido no DNS mesmo quando seu diário está offline.

journal.window.atmosphere.overview.handle.verified.default.cached.detail = última verificação em { $last_verified_at }. o nome de usuário padrão responde enquanto seu diário está online; mude para um nome de usuário personalizado quando quiser, para que seu nome de usuário seja resolvido no DNS mesmo offline.

journal.window.atmosphere.page.lede = uma identidade portátil no Bluesky, em Espaços privados e em apps Atmosphere abertos. seu diário é seu servidor de dados pessoais, então seus posts e sua identidade social ficam no seu próprio computador, e não na nuvem de outra pessoa.

journal.window.atmosphere.page.primer.p1.body = entre no Bluesky, compartilhe Espaços privados do seu diário e use outros apps Atmosphere com um só nome de usuário. se você já usa o Bluesky, já tem uma conta Atmosphere.

journal.window.atmosphere.page.primer.p1.title = uma identidade em vários apps

journal.window.atmosphere.page.primer.p2.body = em vez de manter sua conta social no servidor de outra pessoa, seu diário a guarda no seu próprio computador. as lembranças comuns do diário continuam privadas e nunca entram no seu servidor de dados pessoais, a menos que você as publique ou compartilhe.

journal.window.atmosphere.page.primer.p2.title = seu diário guarda sua identidade

journal.window.atmosphere.page.primer.p3.body = seu ID permanente pertence a você. você pode mover sua identidade e seus dados para outro servidor Atmosphere que os aceite quando quiser.

journal.window.atmosphere.page.primer.p3.title = sua, para mover quando quiser

journal.window.atmosphere.page.primer.summary = primeira vez na Atmosphere? como funciona

journal.window.atmosphere.page.title = Atmosphere

journal.window.atmosphere.password = nova senha Atmosphere

journal.window.atmosphere.pause.backup = tire o servidor de serviço antes de salvar um backup criptografado dele. coloque-o em serviço de novo quando terminar.

journal.window.atmosphere.port = porta local para seu túnel

journal.window.atmosphere.provisional = sua conta Atmosphere começa com @{ $default_handle } até o novo nome de usuário ser verificado.

journal.window.atmosphere.reach.lead = seu diário é executado localmente. para que seu diário funcione como seu servidor de dados pessoais na Atmosphere, os apps precisam de um endereço HTTPS público que chegue até ele.

journal.window.atmosphere.reach.sme.cta = configurar solstone.me

journal.window.atmosphere.reach.sme.desc = sol pbc opera um retransmissor que não consegue ler o que passa, para que apps Atmosphere possam chegar ao seu diário. ative uma vez no portal de serviços e ele fica pronto em todo o seu diário.

journal.window.atmosphere.reach.sme.notyet = o solstone.me ainda não está ativo. termine de configurá-lo no portal de serviços ou use seu próprio túnel no lugar.

journal.window.atmosphere.reach.sme.ready.cta = continuar com solstone.me

journal.window.atmosphere.reach.sme.ready.title = o solstone.me já está ativado para seu diário

journal.window.atmosphere.reach.sme.title = solstone.me

journal.window.atmosphere.reach.sme.waiting.body = termine de permitir o solstone.me no portal de serviços e volte para cá. seu diário continua automaticamente.

journal.window.atmosphere.reach.sme.waiting.open = continuar no portal de serviços

journal.window.atmosphere.reach.sme.waiting.title = aguardando você permitir o solstone.me

journal.window.atmosphere.reach.title = como os apps Atmosphere chegam ao seu diário

journal.window.atmosphere.reach.tunnel.check.cta = verificar conexão

journal.window.atmosphere.reach.tunnel.desc = encaminhe um endereço HTTPS público estável no seu próprio domínio para seu diário. de qualquer forma, seu diário continua sendo seu servidor de dados pessoais.

journal.window.atmosphere.reach.tunnel.host.label = seu nome de host HTTPS público

journal.window.atmosphere.reach.tunnel.host.placeholder = pds.alice.example

journal.window.atmosphere.reach.tunnel.setup.body = aponte a porta 443 de { $tunnel_host } para { $listener } com um certificado HTTPS público válido. um túnel ou proxy de terceiros que encerra o HTTPS pode ler o tráfego Atmosphere que passa por ele, então encerre o HTTPS em um computador que você controla antes de encaminhar para { $listener }.

journal.window.atmosphere.reach.tunnel.setup.summary = como apontar seu túnel para seu diário

journal.window.atmosphere.reach.tunnel.title = seu próprio túnel

journal.window.atmosphere.reach.tunnel.unreachable = https://{ $tunnel_host } ainda não chegou ao seu diário. verifique seu túnel e o DNS e tente novamente.

journal.window.atmosphere.reach.tunnel.wrong.cert = https://{ $tunnel_host } respondeu com um certificado que não corresponde a { $tunnel_host }. verifique o encaminhamento e o certificado e tente novamente.

journal.window.atmosphere.reckey.step.title = proteja sua identidade Atmosphere

journal.window.atmosphere.recovery.key.cta.backup.settings = abrir backup criptografado

journal.window.atmosphere.refresh = verificar de novo

journal.window.atmosphere.restore.file = nome do arquivo de backup na pasta do seu diário

journal.window.atmosphere.review.reason = por que este nome é o certo para você?

journal.window.atmosphere.review.sent = solicitação de revisão { $ticket } recebida. seu nome fica reservado até { $deadline }.

journal.window.atmosphere.running = seu servidor está em execução no seu diário.

journal.window.atmosphere.saved = backup criptografado do servidor salvo no seu diário como { $file }. copie-o para um lugar seguro.

journal.window.atmosphere.signin.appview.note = os retransmissores recebem seus posts públicos enquanto seu diário está online. índices de apps de terceiros decidem por conta própria se e quando mostram posts de servidores auto-hospedados há pouco tempo.

journal.window.atmosphere.signin.handle.label = nome de usuário

journal.window.atmosphere.signin.section.intro = quando um app pedir seu provedor de hospedagem, escolha servidor personalizado e digite o endereço do servidor do seu diário abaixo.

journal.window.atmosphere.signin.section.title = entrar no Bluesky e em apps Atmosphere

journal.window.atmosphere.signin.sharing.cta = usar para compartilhamento do diário

journal.window.atmosphere.start.button = colocar em serviço

journal.window.atmosphere.stop.button = tirar de serviço

journal.window.atmosphere.stop.confirm.changes = as conexões Atmosphere abertas são encerradas na hora. acessos, novos posts, atualizações ao vivo de Espaços e a consulta do nome de usuário padrão ficam em pausa até você colocar em serviço de novo. tirar de serviço nunca apaga o histórico público da identidade.

journal.window.atmosphere.stop.confirm.commit = tirar de serviço

journal.window.atmosphere.stop.confirm.keep = manter em serviço

journal.window.atmosphere.stop.confirm.reversibility = você pode colocar em serviço de novo quando quiser, por esta tela. desativar no seu diário não altera nada no portal de serviços.

journal.window.atmosphere.stop.confirm.safe = seu diário e seus posts, mídia e Espaços ficam intactos. tirar de serviço não remove suas chaves, nenhuma reserva de servidor solstone.me nem nenhum registro DNS de nome de usuário.

journal.window.atmosphere.stop.confirm.title = tirar a Atmosphere de serviço?

journal.window.atmosphere.stop.receipt = a Atmosphere saiu de serviço. seu diário está intacto. você pode colocar em serviço de novo quando quiser.

journal.window.atmosphere.stopped = seu servidor está offline.

journal.window.atmosphere.transfer.code = mostrar código de transferência

journal.window.atmosphere.transfer.empty = nenhum código de transferência está aguardando. solicite um no novo servidor ou na página de transferência e depois verifique de novo.

journal.window.atmosphere.transfer.warning = digite este código somente se você pediu para mover seu ID permanente e verificou o novo servidor. qualquer pessoa com o código e acesso à sua conta Atmosphere pode mover sua identidade.

journal.window.atmosphere.type.handle = digite o nome abaixo para confirmar

journal.window.atmosphere.verify = verificar acesso público

journal.window.atmosphere.verify.key = confirme nas configurações de backup a chave de recuperação do diário que você já tem e depois volte para cá. você pode deixar os backups desativados.

journal.window.atmosphere.wait = isto está demorando um pouco mais. espere um momento e verifique de novo.

journal.window.atmosphere.withdraw.name.button = abrir mão de @{ $handle }

journal.window.atmosphere.withdraw.name.confirm.changes = sol pbc remove o registro DNS TXT público de @{ $handle } e aposenta o nome de forma permanente, para que ninguém possa reivindicá-lo de novo, nem você. registros públicos anteriores em diretórios Atmosphere, caches e retransmissores ainda podem persistir.

journal.window.atmosphere.withdraw.name.confirm.commit = abrir mão de @{ $handle }

journal.window.atmosphere.withdraw.name.confirm.keep = manter @{ $handle }

journal.window.atmosphere.withdraw.name.confirm.reversibility = abrir mão de @{ $handle } é definitivo e não pode ser desfeito. sua conta pode voltar para @{ $default_handle } ou mudar para outro nome de usuário, para que os apps Atmosphere ainda encontrem você.

journal.window.atmosphere.withdraw.name.confirm.safe = as lembranças do seu diário, o ID permanente, os posts, a mídia e os Espaços ficam intactos. abrir mão de um nome não altera nada no portal de serviços.

journal.window.atmosphere.withdraw.name.confirm.title = abrir mão de @{ $handle } permanentemente?

journal.window.atmosphere.withdraw.name.receipt = @{ $handle } foi removido do DNS e aposentado de forma permanente. as configurações do seu servidor, do diário e do portal de serviços não foram alteradas.

journal.window.date.months.short.apr = abr

journal.window.date.months.short.aug = ago

journal.window.date.months.short.dec = dez

journal.window.date.months.short.feb = fev

journal.window.date.months.short.jan = jan

journal.window.date.months.short.jul = jul

journal.window.date.months.short.jun = jun

journal.window.date.months.short.mar = mar

journal.window.date.months.short.may = mai

journal.window.date.months.short.nov = nov

journal.window.date.months.short.oct = out

journal.window.date.months.short.sep = set

journal.window.date.today = hoje

journal.window.date.tomorrow = amanhã

journal.window.date.weekdays.friday = sexta-feira

journal.window.date.weekdays.monday = segunda-feira

journal.window.date.weekdays.saturday = sábado

journal.window.date.weekdays.short.fri = sex

journal.window.date.weekdays.short.mon = seg

journal.window.date.weekdays.short.sat = sáb

journal.window.date.weekdays.short.sun = dom

journal.window.date.weekdays.short.thu = qui

journal.window.date.weekdays.short.tue = ter

journal.window.date.weekdays.short.wed = qua

journal.window.date.weekdays.sunday = domingo

journal.window.date.weekdays.thursday = quinta-feira

journal.window.date.weekdays.tuesday = terça-feira

journal.window.date.weekdays.wednesday = quarta-feira

journal.window.date.yesterday = ontem

journal.window.facets.activities.calendar.scheduled.title = no seu calendário naquele momento: { $meeting_title }

journal.window.facets.activities.calendar.standalone.title = no seu calendário: { $meeting_title }

journal.window.facets.activities.calendar.standalone.untitled = no seu calendário

journal.window.facets.activities.copy.action.correct = isto não está certo

journal.window.facets.activities.copy.action.edit = editar

journal.window.facets.activities.copy.action.hide = ocultar

journal.window.facets.activities.copy.action.separate = separar

journal.window.facets.activities.copy.action.separate.yes = separar isto

journal.window.facets.activities.copy.action.unhide = mostrar de novo

journal.window.facets.activities.copy.back = voltar

journal.window.facets.activities.copy.cancel = cancelar

journal.window.facets.activities.copy.correct.title = isto não está certo

journal.window.facets.activities.copy.correct.what = o que realmente aconteceu

journal.window.facets.activities.copy.correct.who = quem disse isso

journal.window.facets.activities.copy.corrected.by.you = você corrigiu

journal.window.facets.activities.copy.cue.edited = você editou

journal.window.facets.activities.copy.empty.facet.show.all = mostrar todas as facetas

journal.window.facets.activities.copy.empty.today.heading = nada ainda hoje

journal.window.facets.activities.copy.evidence.open = abrir em lembranças ›

journal.window.facets.activities.copy.heading.accounts = o que registrou isto

journal.window.facets.activities.copy.heading.description = descrição

journal.window.facets.activities.copy.heading.history = histórico

journal.window.facets.activities.copy.heading.summary = resumo

journal.window.facets.activities.copy.hidden.outline = oculta

journal.window.facets.activities.copy.history.remove = desfazer edição

journal.window.facets.activities.copy.history.removed = removida

journal.window.facets.activities.copy.history.you.hid = você ocultou

journal.window.facets.activities.copy.history.you.unhid = você mostrou de novo

journal.window.facets.activities.copy.home.today.link = todas as atividades de hoje →

journal.window.facets.activities.copy.label.description = descrição

journal.window.facets.activities.copy.label.title = título

journal.window.facets.activities.copy.lines.loading = procurando as falas…

journal.window.facets.activities.copy.lines.only = só estas falas

journal.window.facets.activities.copy.lines.others = outras falas

journal.window.facets.activities.copy.load.error = não foi possível carregar as atividades

journal.window.facets.activities.copy.loading = carregando atividades…

journal.window.facets.activities.copy.now = agora

journal.window.facets.activities.copy.people.loading = carregando as pessoas do seu diário…

journal.window.facets.activities.copy.person.search = buscar uma pessoa

journal.window.facets.activities.copy.reason.other = oculta

journal.window.facets.activities.copy.reason.owner = você ocultou isto

journal.window.facets.activities.copy.save = salvar

journal.window.facets.activities.copy.scope.all.option = todas as facetas

journal.window.facets.activities.copy.sheet.close = fechar

journal.window.facets.activities.copy.show.hidden = mostrar ocultas

journal.window.facets.activities.copy.speaker.me = eu

journal.window.facets.activities.copy.speaker.person = uma pessoa

journal.window.facets.activities.copy.state.removed = removido

journal.window.facets.activities.copy.state.removed.by.you = removido por você

journal.window.facets.activities.copy.stop.showing.hidden = parar de mostrar ocultas

journal.window.facets.activities.copy.unhide = mostrar de novo

journal.window.facets.activities.copy.untimed.heading = sem horário

journal.window.facets.activities.copy.updating = atualizando…

journal.window.facets.activities.edit.scope.helper = o que você escreve aqui fica como você escreveu. salvar atualiza o resumo diário deste dia. "seu relato disso" também vale para atividades sobrepostas em outras facetas, e os textos gerados delas são atualizados para corresponder.

journal.window.facets.activities.edit.scope.helper.body = o que você escreve aqui fica como você escreveu.

journal.window.facets.activities.empty.facet.day = nada em { $facet_name } neste dia

journal.window.facets.activities.evidence.duration.minutes = { $quantity ->
        [one] { $count } min
        [many] { $count } min
       *[other] { $count } min
    }

journal.window.facets.activities.evidence.segments.mixed = { $quantity ->
        [one] { $count } segmento de mais de uma fonte, { $time_range }
        [many] { $count } de segmentos de mais de uma fonte, { $time_range }
       *[other] { $count } segmentos de mais de uma fonte, { $time_range }
    }

journal.window.facets.activities.evidence.segments.named = { $quantity ->
        [one] { $count } segmento de { $stream_name }, { $time_range }
        [many] { $count } de segmentos de { $stream_name }, { $time_range }
       *[other] { $count } segmentos de { $stream_name }, { $time_range }
    }

journal.window.facets.activities.evidence.segments.unknown = { $quantity ->
        [one] { $count } segmento de uma fonte desconhecida, { $time_range }
        [many] { $count } de segmentos de uma fonte desconhecida, { $time_range }
       *[other] { $count } segmentos de uma fonte desconhecida, { $time_range }
    }

journal.window.facets.activities.evidence.show.all.count = { $quantity ->
        [one] mostrar { $count } segmento
        [many] mostrar todos os { $count } de segmentos
       *[other] mostrar todos os { $count } segmentos
    }

journal.window.facets.activities.experiences.open = abrir vivência

journal.window.facets.activities.experiences.part.of = parte de: { $experience_title }

journal.window.facets.activities.experiences.start = começar uma vivência a partir desta atividade

journal.window.facets.activities.hidden.footer.count = { $quantity ->
        [one] { $count } oculta neste dia
        [many] { $count } ocultas neste dia
       *[other] { $count } ocultas neste dia
    }

journal.window.facets.activities.hidden.showing.count = { $quantity ->
        [one] mostrando { $count } oculta
        [many] mostrando { $count } ocultas
       *[other] mostrando { $count } ocultas
    }

journal.window.facets.activities.hide.failed = não foi possível ocultar isto. continua visível. tente novamente.

journal.window.facets.activities.hide.group.confirm.action = ocultar todos os { $count }

journal.window.facets.activities.hide.group.confirm.body.multiday = { $others_quantity ->
        [one] este item está associado a { $others } outro ao longo de { $days } dias. ocultá-lo oculta todos os { $total } das visualizações, da busca e de novas solicitações de agentes. os dados do seu treino ficam intactos, e você pode ativar "mostrar ocultas" quando quiser.
        [many] este item está associado a { $others } outros ao longo de { $days } dias. ocultá-lo oculta todos os { $total } das visualizações, da busca e de novas solicitações de agentes. os dados do seu treino ficam intactos, e você pode ativar "mostrar ocultas" quando quiser.
       *[other] este item está associado a { $others } outros ao longo de { $days } dias. ocultá-lo oculta todos os { $total } das visualizações, da busca e de novas solicitações de agentes. os dados do seu treino ficam intactos, e você pode ativar "mostrar ocultas" quando quiser.
    }

journal.window.facets.activities.hide.group.confirm.body.sameday = { $others_quantity ->
        [one] este item está associado a { $others } outro. ocultá-lo oculta todos os { $total } das visualizações, da busca e de novas solicitações de agentes. os dados do seu treino ficam intactos, e você pode ativar "mostrar ocultas" quando quiser.
        [many] este item está associado a { $others } outros. ocultá-lo oculta todos os { $total } das visualizações, da busca e de novas solicitações de agentes. os dados do seu treino ficam intactos, e você pode ativar "mostrar ocultas" quando quiser.
       *[other] este item está associado a { $others } outros. ocultá-lo oculta todos os { $total } das visualizações, da busca e de novas solicitações de agentes. os dados do seu treino ficam intactos, e você pode ativar "mostrar ocultas" quando quiser.
    }

journal.window.facets.activities.hide.group.confirm.cancel = manter visível

journal.window.facets.activities.hide.group.confirm.title = ocultar todos os { $count } itens de treino?

journal.window.facets.activities.history.changed.fields = { $field_group ->
       *[title] você alterou o título
        [description] você alterou a descrição
        [details] você alterou seu relato
        [title-description] você alterou o título e a descrição
        [title-details] você alterou o título e seu relato
        [description-details] você alterou a descrição e seu relato
        [title-description-details] você alterou o título, a descrição e seu relato
    }

journal.window.facets.activities.history.changed.unclassified = você alterou{ $slot1 }

journal.window.facets.activities.history.corrected.lines = { $quantity ->
        [one] você corrigiu quem disse { $count } fala
        [many] você corrigiu quem disse { $count } de falas
       *[other] você corrigiu quem disse { $count } falas
    }

journal.window.facets.activities.history.found.stream = encontrada em segmentos de { $stream_name }

journal.window.facets.activities.history.remove.description = remover: { $recorded_change }

journal.window.facets.activities.history.suggested.agent = sugestão de { $agent }

journal.window.facets.activities.history.undo.receipt = edição desfeita. o resumo diário deste dia está sendo atualizado.

journal.window.facets.activities.history.undo.receipt.body = edição desfeita.

journal.window.facets.activities.history.undo.subline = também reverte as atividades sobrepostas.

journal.window.facets.activities.line.correction.help = sua resposta vale para as falas que você marcar, não para as vozes delas. para ensinar o diário a reconhecer uma voz ou arrumar as vozes que ele conhece, vá para { $speakers_start }quem falou{ $speakers_end }.

journal.window.facets.activities.line.drawer.count = { $quantity ->
        [one] { $count } fala
        [many] { $count } de falas
       *[other] { $count } falas
    }

journal.window.facets.activities.line.play.time = reproduzir a fala em { $time }

journal.window.facets.activities.line.question.selected = { $quantity ->
        [one] quem disse a fala que você marcou?
        [many] quem disse as { $count } de falas que você marcou?
       *[other] quem disse as { $count } falas que você marcou?
    }

journal.window.facets.activities.media.action.move = mover para…

journal.window.facets.activities.media.action.move.label.photo = mover para outra atividade: foto, { $time }

journal.window.facets.activities.media.action.move.label.screenshot = mover para outra atividade: captura de tela, { $time }

journal.window.facets.activities.media.action.remove = remover

journal.window.facets.activities.media.action.remove.label.photo = remover foto, { $time }, desta atividade

journal.window.facets.activities.media.action.remove.label.screenshot = remover captura de tela, { $time }, desta atividade

journal.window.facets.activities.media.action.restore = restaurar

journal.window.facets.activities.media.action.restore.label.photo = restaurar foto, { $time }, nesta atividade

journal.window.facets.activities.media.action.restore.label.screenshot = restaurar captura de tela, { $time }, nesta atividade

journal.window.facets.activities.media.action.undo = desfazer

journal.window.facets.activities.media.heading = imagens

journal.window.facets.activities.media.kind.photo = foto

journal.window.facets.activities.media.kind.screenshot = captura de tela

journal.window.facets.activities.media.load.failed = não foi possível carregar a imagem

journal.window.facets.activities.media.move.cancel = manter aqui

journal.window.facets.activities.media.move.current = atual

journal.window.facets.activities.media.move.empty = não há outras atividades por perto para onde mover isto.

journal.window.facets.activities.media.move.error = não foi possível mover essa imagem. tente novamente.

journal.window.facets.activities.media.move.filter.empty = nenhuma atividade corresponde a essa busca.

journal.window.facets.activities.media.move.filter.label = filtrar atividades

journal.window.facets.activities.media.move.filter.placeholder = buscar por título, faceta ou horário

journal.window.facets.activities.media.move.group.nearby = por perto

journal.window.facets.activities.media.move.group.other = outras atividades

journal.window.facets.activities.media.move.heading.photo = mover foto ({ $time }) para outra atividade

journal.window.facets.activities.media.move.heading.screenshot = mover captura de tela ({ $time }) para outra atividade

journal.window.facets.activities.media.move.receipt = movida para "{ $activity_title }".

journal.window.facets.activities.media.open.image = mostrar em tamanho real

journal.window.facets.activities.media.open.label.photo = abrir foto, { $time }

journal.window.facets.activities.media.open.label.photo.described = abrir foto, { $time }: { $description }

journal.window.facets.activities.media.open.label.screenshot = abrir captura de tela, { $time }

journal.window.facets.activities.media.open.label.screenshot.described = abrir captura de tela, { $time }: { $description }

journal.window.facets.activities.media.relation.earlier = de antes

journal.window.facets.activities.media.relation.justafter = logo depois

journal.window.facets.activities.media.relation.justbefore = logo antes

journal.window.facets.activities.media.relation.nearby = por perto

journal.window.facets.activities.media.relation.ownerpinned = adicionada por você

journal.window.facets.activities.media.remove.error = não foi possível remover essa imagem. tente novamente.

journal.window.facets.activities.media.remove.receipt.photo = removida desta atividade. a foto continua no seu diário.

journal.window.facets.activities.media.remove.receipt.screenshot = removida desta atividade. a captura de tela continua no seu diário.

journal.window.facets.activities.media.removed.moved.to = movida para "{ $activity_title }"

journal.window.facets.activities.media.removed.note = as imagens removidas continuam no seu diário e não serão associadas aqui de novo, a menos que você as restaure.

journal.window.facets.activities.media.removed.summary = { $quantity ->
        [one] { $count } removida
        [many] { $count } removidas
       *[other] { $count } removidas
    }

journal.window.facets.activities.media.restore.error = não foi possível restaurar essa imagem. tente novamente.

journal.window.facets.activities.media.restore.receipt = restaurada nesta atividade.

journal.window.facets.activities.media.show.all = { $quantity ->
        [one] mostrar { $count } imagem
        [many] mostrar todas as { $count } de imagens
       *[other] mostrar todas as { $count } imagens
    }

journal.window.facets.activities.media.show.fewer = mostrar menos

journal.window.facets.activities.media.time.unknown = sem data

journal.window.facets.activities.media.viewer.label.photo = visualizador de fotos

journal.window.facets.activities.media.viewer.label.screenshot = visualizador de capturas de tela

journal.window.facets.activities.months.short.apr = abr

journal.window.facets.activities.months.short.aug = ago

journal.window.facets.activities.months.short.dec = dez

journal.window.facets.activities.months.short.feb = fev

journal.window.facets.activities.months.short.jan = jan

journal.window.facets.activities.months.short.jul = jul

journal.window.facets.activities.months.short.jun = jun

journal.window.facets.activities.months.short.mar = mar

journal.window.facets.activities.months.short.may = mai

journal.window.facets.activities.months.short.nov = nov

journal.window.facets.activities.months.short.oct = out

journal.window.facets.activities.months.short.sep = set

journal.window.facets.activities.people.recorded.more = { $quantity ->
        [one] com { $first_person }, { $second_person } e mais { $others } pessoa
        [many] com { $first_person }, { $second_person } e mais { $others } de pessoas
       *[other] com { $first_person }, { $second_person } e mais { $others } pessoas
    }

journal.window.facets.activities.people.recorded.one = com { $person }

journal.window.facets.activities.people.recorded.two = com { $first_person } e { $second_person }

journal.window.facets.activities.response.detail.disallowed.fields = o patch contém campos não permitidos: { $field_list }

journal.window.facets.activities.response.detail.previous.answer.unreadable = não é possível ler a resposta que esta edição substituiu: { $read_error }

journal.window.facets.activities.response.detail.segment.outside.activity = { $segment_path } não é um segmento desta atividade

journal.window.facets.activities.response.error.detail.activities.couldn.t.be.updated.right = não foi possível atualizar as atividades agora porque elas estavam ocupadas. tente novamente em instantes.

journal.window.facets.activities.response.error.detail.day.must.not.be.after.today = o dia não pode ser depois de hoje

journal.window.facets.activities.response.error.detail.day.not.found = Dia não encontrado

journal.window.facets.activities.response.error.detail.each.line.names.its.stream.segment = cada fala informa seu stream, segment, source e sentence_id

journal.window.facets.activities.response.error.detail.facet.must.not.be.empty = a faceta não pode estar vazia

journal.window.facets.activities.response.error.detail.invalid.month.format.expected.yyyymm = Formato de mês inválido, esperado { $slot1 }

journal.window.facets.activities.response.error.detail.lines.must.be.a.list.of = lines precisa ser uma lista de falas

journal.window.facets.activities.response.error.detail.only.a.record.in.a.group = só é possível separar um item de um grupo com dois ou mais

journal.window.facets.activities.response.error.detail.patch.must.be.a.non.empty = patch precisa ser um objeto não vazio

journal.window.facets.activities.response.error.detail.patch.must.not.be.empty = patch não pode estar vazio

journal.window.facets.activities.response.error.detail.playback.must.be.true.or.false = playback precisa ser true ou false

journal.window.facets.activities.response.error.detail.position.timestamp.and.actor.name.the = position, timestamp e actor identificam a edição a remover

journal.window.facets.activities.response.error.detail.removing.an.edit.needs.the.owner = remover uma edição exige o titular

journal.window.facets.activities.response.error.detail.saying.who.said.a.line.needs = só o titular pode indicar quem disse uma fala

journal.window.facets.activities.response.error.detail.separating.a.group.needs.the.owner = separar um grupo exige o titular

journal.window.facets.activities.response.error.detail.source.must.be.user = source precisa ser { $slot1 }

journal.window.facets.activities.response.error.detail.speaker.is.kind.owner.kind.person = speaker é { $slot1 }, { $slot2 } ou { $slot3 }

journal.window.facets.activities.response.error.detail.title.must.not.be.empty = o título não pode estar vazio

journal.window.facets.activities.response.error.message.activities.couldn.t.be.updated.right = não foi possível atualizar as atividades agora porque elas estavam ocupadas. tente novamente em instantes.

journal.window.facets.activities.response.error.message.only.you.can.remove.a.correction = só você pode remover uma correção.

journal.window.facets.activities.response.error.message.only.you.can.say.who.said = só você pode dizer quem disse essas falas.

journal.window.facets.activities.response.error.message.only.you.can.separate.a.group = só você pode separar um grupo.

journal.window.facets.activities.response.error.message.that.activity.couldn.t.be.created = não foi possível criar essa atividade porque ela já existe.

journal.window.facets.activities.response.error.message.that.activity.isn.t.in.the = essa atividade não está na faceta.

journal.window.facets.activities.response.error.message.that.activity.setting.couldn.t.be = não foi possível usar essa configuração de atividade.

journal.window.facets.activities.response.error.message.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.facets.activities.response.error.message.that.edit.couldn.t.be.removed = não foi possível remover essa edição.

journal.window.facets.activities.response.error.message.that.month.couldn.t.be.used = não foi possível usar esse mês.

journal.window.facets.activities.response.error.message.that.request.didn.t.finish = essa solicitação não terminou.

journal.window.facets.activities.response.error.message.this.isn.t.grouped.with.anything = isto não está agrupado com nada.

journal.window.facets.activities.response.error.message.this.record.is.being.moved.you = este item está sendo movido. você pode editá-lo quando isso terminar.

journal.window.facets.activities.response.error.message.who.said.those.lines.couldn.t = não foi possível salvar quem disse essas falas.

journal.window.facets.activities.scope.selected.facet = mostrando { $facet_name }

journal.window.facets.activities.timeline.item.hidden = { $time_range }, { $facet_name }, oculta: { $activity_title }

journal.window.facets.activities.timeline.item.hidden.source = { $time_range }, { $facet_name }, { $stream_name }, oculta: { $activity_title }

journal.window.facets.activities.timeline.item.visible = { $time_range }, { $facet_name }: { $activity_title }

journal.window.facets.activities.timeline.item.visible.source = { $time_range }, { $facet_name }, { $stream_name }: { $activity_title }

journal.window.facets.activities.tip.body = atividades são períodos individuais de tempo das suas gravações, telas, notas e fotos, cada um em uma faceta. quando uma ou mais fazem parte de uma história maior, seu diário também as agrupa em vivências.

journal.window.facets.activities.tip.dismiss = entendi

journal.window.facets.activities.tip.heading = o que são atividades

journal.window.facets.activities.tip.schematic.activity = uma atividade

journal.window.facets.activities.tip.schematic.activity.sub = bloco de tempo concentrado em uma faceta

journal.window.facets.activities.tip.schematic.experience = vivência

journal.window.facets.activities.tip.schematic.experience.sub = agrupada aqui quando é marcante

journal.window.facets.activities.tip.schematic.segments = segmentos

journal.window.facets.activities.tip.schematic.segments.sub = gravações, telas, fotos

journal.window.facets.activities.title.show.all = mostrar título completo

journal.window.facets.activities.title.show.less = mostrar menos

journal.window.facets.activities.unhide.failed = não foi possível mostrar isto de novo. continua oculto. tente novamente.

journal.window.facets.activities.window.explanation.a.line.shows.the.wrong.person = uma fala mostra a pessoa errada

journal.window.facets.activities.window.explanation.activities.appear.here.a.little.while = as atividades aparecem aqui um pouco depois de terminarem e ainda podem crescer conforme chega mais coisa.

journal.window.facets.activities.window.explanation.added.with.the.solstone.command = adicionada com o comando solstone

journal.window.facets.activities.window.explanation.as.the.day.goes.on.activities = ao longo do dia, as atividades do que você compartilha aparecem aqui.

journal.window.facets.activities.window.explanation.can.t.be.read.right.now = não é possível ler agora

journal.window.facets.activities.window.explanation.changed.with.the.solstone.command = alterada com o comando solstone

journal.window.facets.activities.window.explanation.couldn.t.load.the.people.in = não foi possível carregar as pessoas do seu diário.

journal.window.facets.activities.window.explanation.couldn.t.remove.that.try.again = não foi possível remover isso. tente novamente em instantes.

journal.window.facets.activities.window.explanation.couldn.t.save.that.try.again = não foi possível salvar isso. tente novamente em instantes.

journal.window.facets.activities.window.explanation.couldn.t.save.your.changes.are = não foi possível salvar. suas alterações ainda estão aqui, então você pode tentar novamente.

journal.window.facets.activities.window.explanation.found.in.segments.from.an.unknown = encontrada em segmentos de uma fonte desconhecida

journal.window.facets.activities.window.explanation.found.in.segments.from.more.than = encontrada em segmentos de mais de uma fonte

journal.window.facets.activities.window.explanation.grew.as.more.of.it.came = cresceu à medida que chegou mais

journal.window.facets.activities.window.explanation.hidden.it.s.still.in.your = oculta das visualizações, da busca e de novas solicitações de agentes. continua no seu diário.

journal.window.facets.activities.window.explanation.hidden.with.the.solstone.command = ocultada com o comando solstone

journal.window.facets.activities.window.explanation.it.won.t.join.this.group = não vai entrar neste grupo de novo. nada é excluído.

journal.window.facets.activities.window.explanation.lines.your.journal.credits.to.you = falas que seu diário atribui a você

journal.window.facets.activities.window.explanation.more.than.one.source = mais de uma fonte

journal.window.facets.activities.window.explanation.no.activities.on.this.day = nenhuma atividade neste dia

journal.window.facets.activities.window.explanation.no.longer.in.your.journal = não está mais no seu diário

journal.window.facets.activities.window.explanation.no.one.in.your.journal.matches = ninguém no seu diário corresponde a isso.

journal.window.facets.activities.window.explanation.on.your.calendar.then = no seu calendário naquele momento

journal.window.facets.activities.window.explanation.other.facets.have.activities.on.this = outras facetas têm atividades neste dia.

journal.window.facets.activities.window.explanation.part.of.it.removed = parte disso foi removida

journal.window.facets.activities.window.explanation.pick.an.activity.to.see.what = escolha uma atividade para ver no que ela se baseia.

journal.window.facets.activities.window.explanation.say.it.the.way.you.d = conte como contaria a um amigo: quem fez o quê, o que foi decidido, o que ainda está em aberto.

journal.window.facets.activities.window.explanation.seen.as.cancelled.or.declined = vista como cancelada ou recusada

journal.window.facets.activities.window.explanation.some.of.those.lines.aren.t = algumas dessas falas não fazem parte desta atividade.

journal.window.facets.activities.window.explanation.someone.i.don.t.know = alguém que não conheço

journal.window.facets.activities.window.explanation.tell.your.journal.in.your.own = conte ao seu diário com suas próprias palavras

journal.window.facets.activities.window.explanation.that.changed.since.it.was.shown = isso mudou desde que foi mostrado. veja como está agora.

journal.window.facets.activities.window.explanation.that.person.can.t.be.chosen = não é possível escolher essa pessoa. escolha outra, ou alguém que você não conhece.

journal.window.facets.activities.window.explanation.the.journal.adds.activities.as.it = o diário adiciona atividades à medida que processa o que você compartilhou.

journal.window.facets.activities.window.explanation.these.lines.can.t.take.an = estas falas não aceitam uma resposta sobre quem as disse. em vez disso, você pode contar ao seu diário o que aconteceu.

journal.window.facets.activities.window.explanation.these.lines.have.changed.since.they = estas falas mudaram desde que foram mostradas. volte e abra-as de novo.

journal.window.facets.activities.window.explanation.this.was.a.recording.or.video = era uma gravação ou um vídeo sendo reproduzido

journal.window.facets.activities.window.explanation.tick.the.lines.you.want.to = primeiro, marque as falas que você quer corrigir.

journal.window.facets.activities.window.explanation.unhidden.with.the.solstone.command = mostrada de novo com o comando solstone

journal.window.facets.activities.window.explanation.unhide.the.day.on.the.body = mostre o dia de novo na visualização do corpo

journal.window.facets.activities.window.explanation.what.it.s.based.on = no que se baseia

journal.window.facets.activities.window.explanation.who.said.the.lines.you.ticked = quem disse as falas que você marcou?

journal.window.facets.activities.window.explanation.yes.it.was.playing = sim, estava sendo reproduzido

journal.window.facets.activities.window.explanation.you.hid.this.day.s.body = você ocultou os dados do corpo deste dia

journal.window.facets.activities.window.explanation.you.said.this.was.a.recording = você disse que era uma gravação ou um vídeo sendo reproduzido

journal.window.facets.activities.window.explanation.you.told.your.journal.what.happened = você contou ao seu diário o que aconteceu

journal.window.facets.activities.window.explanation.your.account.of.it = seu relato disso

journal.window.facets.activities.window.explanation.your.earlier.answers.about.who.spoke = não é possível ler suas respostas anteriores sobre quem falou aqui, então esta não foi salva.

journal.window.facets.activities.window.explanation.your.journal.doesn.t.know.which = seu diário ainda não sabe qual pessoa é você, por isso não pode marcar falas como suas.

journal.window.facets.activities.window.explanation.your.journal.will.think.this.through = seu diário vai repensar isto como algo que você assistiu ou ouviu, sem a participação de mais ninguém.

journal.window.facets.awareness.response.detail.multiple.import.answers = informe exatamente um de { $slot1 }; recebido: { $answer_list }

journal.window.facets.awareness.response.detail.unknown.section = não há seção de percepção chamada '{ $section_name }'

journal.window.facets.awareness.response.detail.unreadable.settings = não foi possível ler seu arquivo de configurações em { $settings_path }. suas configurações não foram alteradas. corrija o arquivo ou restaure { $slot3 } de um backup e depois tente novamente.

journal.window.facets.awareness.response.error.detail.kind.is.required = kind é obrigatório

journal.window.facets.awareness.response.error.detail.no.request.body = sem corpo da solicitação

journal.window.facets.awareness.response.error.detail.request.body.must.be.a.json = o corpo da solicitação precisa ser um objeto { $slot1 }

journal.window.facets.awareness.response.error.message.a.required.field.is.missing = falta um campo obrigatório.

journal.window.facets.awareness.response.error.message.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.facets.awareness.response.error.message.that.json.request.couldn.t.be = não foi possível ler essa solicitação { $slot1 }.

journal.window.facets.awareness.response.error.message.that.part.of.your.journal.couldn = não foi possível encontrar essa parte do seu diário.

journal.window.facets.awareness.response.error.message.that.request.didn.t.finish = essa solicitação não terminou.

journal.window.facets.awareness.response.error.message.that.request.had.no.data.in = essa solicitação não continha dados.

journal.window.facets.awareness.response.error.message.the.awareness.operation.is.busy = A operação de percepção está ocupada.

journal.window.facets.awareness.response.error.message.your.settings.couldn.t.be.read = não foi possível ler suas configurações.

journal.window.facets.awareness.response.imports.busy.detail = as importações estão ocupadas; tente novamente

journal.window.facets.awareness.response.one.import.answer = informe exatamente um de { $slot1 }

journal.window.facets.curation.ambiguity.question = qual corresponde a "{ $ambiguous_name }"?

journal.window.facets.curation.ambiguity.resolved.partial = { $resolved_quantity ->
        [one] { $resolved } escolha salva como { $candidate_name }; { $remaining_quantity ->
            [one] resta { $remaining } neste grupo.
            [many] restam { $remaining } neste grupo.
           *[other] restam { $remaining } neste grupo.
        }
        [many] { $resolved } de escolhas salvas como { $candidate_name }; { $remaining_quantity ->
            [one] resta { $remaining } neste grupo.
            [many] restam { $remaining } neste grupo.
           *[other] restam { $remaining } neste grupo.
        }
       *[other] { $resolved } escolhas salvas como { $candidate_name }; { $remaining_quantity ->
            [one] resta { $remaining } neste grupo.
            [many] restam { $remaining } neste grupo.
           *[other] restam { $remaining } neste grupo.
        }
    }

journal.window.facets.curation.ambiguity.resolved.receipt = { $resolved_quantity ->
        [one] { $resolved } escolha salva como { $candidate_name }.
        [many] { $resolved } de escolhas salvas como { $candidate_name }.
       *[other] { $resolved } escolhas salvas como { $candidate_name }.
    }

journal.window.facets.curation.button.label.try.again = tentar novamente

journal.window.facets.curation.disclosure.label.source.evidence = indícios da fonte

journal.window.facets.curation.disclosure.label.technical.details = detalhes técnicos

journal.window.facets.curation.evidence.showing.partial = { $shown_quantity ->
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
        [one] { $count } momento
        [many] { $count } de momentos
       *[other] { $count } momentos
    }

journal.window.facets.curation.facet.additional.names = também aparece como { $alias_list }.

journal.window.facets.curation.facet.create.question = criar a faceta "{ $facet_name }"?

journal.window.facets.curation.facet.create.scope = parte do seu diário não se encaixa bem nas suas facetas. uma faceta nova começa vazia e se preenche a partir dos próximos dias. as atividades passadas continuam onde estão, e você ainda pode criar uma depois nas configurações.

journal.window.facets.curation.facet.dismissed.receipt = faceta "{ $facet_name }" dispensada. ela não será sugerida de novo.

journal.window.facets.curation.list.items = { $preceding_items } e { $last_item }

journal.window.facets.curation.pair.combined.receipt = combinadas em uma só voz.

journal.window.facets.curation.pair.confirm.action = combinar vozes

journal.window.facets.curation.pair.confirm.body = isto combina as amostras de voz delas em uma só voz, de vez. nada muda agora nas suas transcrições nem nas pessoas.

journal.window.facets.curation.pair.confirm.cancel = manter separadas

journal.window.facets.curation.pair.confirm.title = combinar estas duas vozes?

journal.window.facets.curation.pair.listen = ouvir

journal.window.facets.curation.pair.more = mais gravações e detalhes

journal.window.facets.curation.placeholder.this.is.a.speaker.label.not = isto é um rótulo de falante, não um nome

journal.window.facets.curation.preview.activities.count = { $quantity ->
        [one] item de atividade alterado: { $count }
        [many] itens de atividade alterados: { $count }
       *[other] itens de atividade alterados: { $count }
    }

journal.window.facets.curation.preview.aliases = outros nomes adicionados: { $aliases }

journal.window.facets.curation.preview.emails.count = { $quantity ->
        [one] e-mail adicionado: { $count }
        [many] e-mails adicionados: { $count }
       *[other] e-mails adicionados: { $count }
    }

journal.window.facets.curation.preview.facet.links = { $moved_quantity ->
        [one] vínculos com facetas: { $moved } movido, { $merged_quantity ->
            [one] { $merged } mesclado
            [many] { $merged } mesclados
           *[other] { $merged } mesclados
        }
        [many] vínculos com facetas: { $moved } movidos, { $merged_quantity ->
            [one] { $merged } mesclado
            [many] { $merged } mesclados
           *[other] { $merged } mesclados
        }
       *[other] vínculos com facetas: { $moved } movidos, { $merged_quantity ->
            [one] { $merged } mesclado
            [many] { $merged } mesclados
           *[other] { $merged } mesclados
        }
    }

journal.window.facets.curation.preview.notes.count = { $quantity ->
        [one] nota sob o nome que está sendo mesclado: { $count }
        [many] notas sob o nome que está sendo mesclado: { $count }
       *[other] notas sob o nome que está sendo mesclado: { $count }
    }

journal.window.facets.curation.preview.observations.count = { $quantity ->
        [one] nota movida: { $count }
        [many] notas movidas: { $count }
       *[other] notas movidas: { $count }
    }

journal.window.facets.curation.preview.speaker.labels.count = { $quantity ->
        [one] rótulo de falante alterado: { $count }
        [many] rótulos de falante alterados: { $count }
       *[other] rótulos de falante alterados: { $count }
    }

journal.window.facets.curation.preview.speaker.segments = { $labels_quantity ->
        [one] rótulos de falante atualizados: { $labels } rótulo, { $corrections_quantity ->
            [one] { $corrections } correção
            [many] { $corrections } de correções
           *[other] { $corrections } correções
        }
        [many] rótulos de falante atualizados: { $labels } de rótulos, { $corrections_quantity ->
            [one] { $corrections } correção
            [many] { $corrections } de correções
           *[other] { $corrections } correções
        }
       *[other] rótulos de falante atualizados: { $labels } rótulos, { $corrections_quantity ->
            [one] { $corrections } correção
            [many] { $corrections } de correções
           *[other] { $corrections } correções
        }
    }

journal.window.facets.curation.preview.voice.samples = { $added_quantity ->
        [one] amostras de voz movidas: { $added } adicionada, { $total_quantity ->
            [one] { $total } no total
            [many] { $total } no total
           *[other] { $total } no total
        }
        [many] amostras de voz movidas: { $added } adicionadas, { $total_quantity ->
            [one] { $total } no total
            [many] { $total } no total
           *[other] { $total } no total
        }
       *[other] amostras de voz movidas: { $added } adicionadas, { $total_quantity ->
            [one] { $total } no total
            [many] { $total } no total
           *[other] { $total } no total
        }
    }

journal.window.facets.curation.response.batch.candidate.identity.missing = falta facet, source_slug ou target_slug no candidato

journal.window.facets.curation.response.candidate.absent = candidato não encontrado

journal.window.facets.curation.response.candidate.accept.status = não é possível aceitar um candidato com o estado{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.dismiss.status = não é possível dispensar um candidato com o estado{ $slot1 }{ $status }

journal.window.facets.curation.response.candidate.kept.name.missing = a mesclagem de "{ $name }" em "{ $kept }" já foi feita, sem manter o nome. adicione "{ $name }" aos outros nomes de "{ $kept }" na página de entidades e aceite de novo.

journal.window.facets.curation.response.candidate.preview.status = não é possível ver a prévia de um candidato com o estado{ $slot1 }{ $status }

journal.window.facets.curation.response.copy.action.failed = não foi possível concluir isso. tente novamente.

journal.window.facets.curation.response.copy.ambiguity.body = qual corresponde a "{ $slot1 }"?

journal.window.facets.curation.response.copy.ambiguity.choose.action = escolher { $slot1 }

journal.window.facets.curation.response.copy.ambiguity.dismiss.action = nenhum destes

journal.window.facets.curation.response.copy.ambiguity.origin.label = notado em

journal.window.facets.curation.response.copy.empty.state = nada para revisar agora.

journal.window.facets.curation.response.copy.entity.batch.confirm.dismiss.action = manter todos separados

journal.window.facets.curation.response.copy.entity.batch.confirm.merge.action = mesclar todos

journal.window.facets.curation.response.copy.entity.batch.dismiss.action = manter selecionados separados

journal.window.facets.curation.response.copy.entity.batch.dismiss.lead = estes pares serão mantidos separados:

journal.window.facets.curation.response.copy.entity.batch.dismiss.summary = { $slot1 } de { $slot2 } mantidos separados.

journal.window.facets.curation.response.copy.entity.batch.failed.note = { $slot1 } ainda precisam de atenção abaixo.

journal.window.facets.curation.response.copy.entity.batch.merge.action = mesclar selecionados

journal.window.facets.curation.response.copy.entity.batch.merge.lead = estes pares serão mesclados. não é possível desfazer mesclagens:

journal.window.facets.curation.response.copy.entity.batch.merge.summary = { $slot1 } de { $slot2 } mesclados.

journal.window.facets.curation.response.copy.entity.body = "{ $slot1 }" e "{ $slot2 }" parecem ser a mesma entidade. mesclar?

journal.window.facets.curation.response.copy.entity.cancel.action = cancelar

journal.window.facets.curation.response.copy.entity.confirm.action = confirmar mesclagem

journal.window.facets.curation.response.copy.entity.dismiss.action = manter separadas

journal.window.facets.curation.response.copy.entity.done.for.now.action = concluído por agora

journal.window.facets.curation.response.copy.entity.facets.label = (em { $slot1 })

journal.window.facets.curation.response.copy.entity.group.lede = estes { $slot1 } pares se parecem. mesclá-los mantém os nomes organizados.

journal.window.facets.curation.response.copy.entity.merge.action = mesclar

journal.window.facets.curation.response.copy.entity.preview.empty = esta mesclagem não exige nenhuma alteração no diário.

journal.window.facets.curation.response.copy.entity.preview.errors = algumas atualizações de segmentos podem precisar de atenção.

journal.window.facets.curation.response.copy.entity.preview.lead = antes de mesclar, veja o que vai mudar. não é possível desfazer uma mesclagem.

journal.window.facets.curation.response.copy.entity.progress.label = { $slot1 } revisados · { $slot2 } restantes

journal.window.facets.curation.response.copy.entity.select.all.action = selecionar tudo

journal.window.facets.curation.response.copy.entity.show.rest.action = mostrar o restante ({ $slot1 })

journal.window.facets.curation.response.copy.facet.body = a atividade do diário não se encaixa bem nas suas facetas. criar a faceta "{ $slot1 }"?

journal.window.facets.curation.response.copy.facet.create.action = criar faceta

journal.window.facets.curation.response.copy.facet.dismiss.action = não sugerir de novo

journal.window.facets.curation.response.copy.heading = sugestões

journal.window.facets.curation.response.copy.preview.activities = itens de atividade alterados

journal.window.facets.curation.response.copy.preview.akas.label = outros nomes adicionados

journal.window.facets.curation.response.copy.preview.emails.label = e-mails adicionados

journal.window.facets.curation.response.copy.preview.facets.label = vínculos com facetas

journal.window.facets.curation.response.copy.preview.labels = rótulos de falante alterados

journal.window.facets.curation.response.copy.preview.notes.source = notas sob o nome que está sendo mesclado

journal.window.facets.curation.response.copy.preview.observations.label = notas movidas

journal.window.facets.curation.response.copy.preview.partial = a mesclagem também une os vínculos com facetas e as fotos.

journal.window.facets.curation.response.copy.preview.segments.label = rótulos de falante atualizados

journal.window.facets.curation.response.copy.preview.voiceprints.label = amostras de voz movidas

journal.window.facets.curation.response.copy.repair.required = { $slot1 } { $slot2 }

journal.window.facets.curation.response.copy.review.restore.action = restaurar para revisão

journal.window.facets.curation.response.copy.speaker.body = "{ $slot1 }" e "{ $slot2 }" podem ser a mesma pessoa falando. mesclar?

journal.window.facets.curation.response.copy.speaker.candidate.pair.body = duas vozes no seu diário soam parecidas. combinar as duas?

journal.window.facets.curation.response.copy.speaker.candidate.pair.dismiss.action = manter separadas

journal.window.facets.curation.response.copy.speaker.candidate.pair.intervals.label = intervalos

journal.window.facets.curation.response.copy.speaker.candidate.pair.merge.action = combinar vozes

journal.window.facets.curation.response.copy.speaker.candidate.pair.similarity.label = cosseno

journal.window.facets.curation.response.copy.speaker.candidate.pair.source.label = voz 1

journal.window.facets.curation.response.copy.speaker.candidate.pair.target.label = voz 2

journal.window.facets.curation.response.copy.speaker.dismiss.action = manter separadas

journal.window.facets.curation.response.copy.speaker.merge.action = revisar mesclagem

journal.window.facets.curation.response.detail.missing.field = Falta { $field_name }

journal.window.facets.curation.response.detail.unknown.group = grupo de seleção desconhecido: { $group }

journal.window.facets.curation.response.detail.unreadable.settings = não foi possível ler seu arquivo de configurações em { $settings_path }. suas configurações não foram alteradas. corrija o arquivo ou restaure { $slot3 } de um backup e depois tente novamente.

journal.window.facets.curation.response.entity.busy.detail = os candidatos à mesclagem de entidades estão ocupados; tente novamente

journal.window.facets.curation.response.error.detail.key.does.not.match.anchor.a = a chave não corresponde a { $slot1 }

journal.window.facets.curation.response.error.detail.key.does.not.match.source.id = a chave não corresponde a { $slot1 }

journal.window.facets.curation.response.error.message.a.required.field.is.missing = falta um campo obrigatório.

journal.window.facets.curation.response.error.message.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.facets.curation.response.error.message.that.entity.operation.couldn.t.be = não foi possível concluir essa operação com entidades.

journal.window.facets.curation.response.error.message.that.list.isn.t.one.curation = essa não é uma lista que a seleção pagina.

journal.window.facets.curation.response.error.message.the.entity.operation.is.busy = A operação com entidades está ocupada.

journal.window.facets.curation.response.error.message.your.settings.couldn.t.be.read = não foi possível ler suas configurações.

journal.window.facets.curation.response.pair.already.confirmed = não é possível mesclar dois candidatos confirmados

journal.window.facets.curation.response.pair.already.merged = o par de candidatos já está mesclado

journal.window.facets.curation.response.pair.anchor.absent = âncora do candidato não encontrada

journal.window.facets.curation.response.pair.below.threshold = o par de candidatos está abaixo do limiar de revisão

journal.window.facets.curation.response.pair.rejected = não é possível mesclar um candidato rejeitado

journal.window.facets.curation.response.speaker.busy.detail = as sugestões de quem falou estão ocupadas; tente novamente

journal.window.facets.curation.set.aside.subtitle = tratadas ou separadas automaticamente. nada aqui aguarda resposta.

journal.window.facets.curation.speaker.merge.question = "{ $source_name }" e "{ $target_name }" podem ser a mesma pessoa falando. mesclar?

journal.window.facets.curation.status.text.restore.to.review = restaurar para revisão

journal.window.facets.curation.suggestion.display.text.another.change.is.in.progress.try = há outra alteração em andamento. tente novamente em instantes.

journal.window.facets.curation.suggestion.display.text.automatic.review = revisão automática

journal.window.facets.curation.suggestion.display.text.couldn.t.apply.that.choice.refresh = não foi possível aplicar essa escolha. atualize as sugestões e tente novamente.

journal.window.facets.curation.suggestion.display.text.couldn.t.save.that.change.try = não foi possível salvar essa alteração. tente novamente.

journal.window.facets.curation.suggestion.display.text.facet.suggestions = sugestões de facetas

journal.window.facets.curation.suggestion.display.text.names.to.clarify = nomes a esclarecer

journal.window.facets.curation.suggestion.display.text.possible.duplicate.voices = possíveis vozes duplicadas

journal.window.facets.curation.suggestion.display.text.show.more = mostrar mais

journal.window.facets.curation.suggestion.display.text.this.suggestion.or.one.of.its = esta sugestão ou uma das correspondências dela não está mais disponível. atualize as sugestões.

journal.window.facets.curation.suggestions.accept = aceitar

journal.window.facets.curation.suggestions.account.attributed.agent = seu relato, como { $agent_name } o escreveu

journal.window.facets.curation.suggestions.basis.agent.journal.shows = { $agent_name } diz que notou isto no seu diário

journal.window.facets.curation.suggestions.basis.agent.my.own.work = { $agent_name } diz que sabe disto em primeira mão

journal.window.facets.curation.suggestions.basis.agent.outside.source = { $agent_name } diz que encontrou isto fora do seu diário

journal.window.facets.curation.suggestions.basis.agent.owner.said = { $agent_name } diz que foi você quem contou

journal.window.facets.curation.suggestions.cancel = cancelar

journal.window.facets.curation.suggestions.dismiss = dispensar

journal.window.facets.curation.suggestions.earlier.accepted = você aceitou

journal.window.facets.curation.suggestions.earlier.agent = um agente anterior

journal.window.facets.curation.suggestions.earlier.dismissed = você dispensou

journal.window.facets.curation.suggestions.earlier.in.duplicates = em possíveis duplicatas

journal.window.facets.curation.suggestions.earlier.not.accepted = não aceita

journal.window.facets.curation.suggestions.earlier.stale = já mudou

journal.window.facets.curation.suggestions.edit = editar

journal.window.facets.curation.suggestions.edit.name.label = nome

journal.window.facets.curation.suggestions.filter.empty.agent = não há nada de { $agent_name } aguardando.

journal.window.facets.curation.suggestions.filter.only.agent = somente de { $agent_name }.

journal.window.facets.curation.suggestions.group = dos seus agentes

journal.window.facets.curation.suggestions.keep.name = nome a usar

journal.window.facets.curation.suggestions.kind.name = um nome

journal.window.facets.curation.suggestions.kind.same.person = a mesma pessoa

journal.window.facets.curation.suggestions.kind.what.happened = o que realmente aconteceu

journal.window.facets.curation.suggestions.kind.who.said.it = quem disse isso

journal.window.facets.curation.suggestions.lines.assigned.named = { $quantity ->
        [one] esta fala foi dita por { $speaker }
        [many] estas { $count } de falas foram ditas por { $speaker }
       *[other] estas { $count } falas foram ditas por { $speaker }
    }

journal.window.facets.curation.suggestions.lines.assigned.owner = { $quantity ->
        [one] esta fala foi dita por { $speaker_start }você{ $speaker_end }
        [many] estas { $count } de falas foram ditas por { $speaker_start }você{ $speaker_end }
       *[other] estas { $count } falas foram ditas por { $speaker_start }você{ $speaker_end }
    }

journal.window.facets.curation.suggestions.lines.assigned.unknown = { $quantity ->
        [one] esta fala foi dita por { $speaker_start }alguém que você não conhece{ $speaker_end }
        [many] estas { $count } de falas foram ditas por { $speaker_start }alguém que você não conhece{ $speaker_end }
       *[other] estas { $count } falas foram ditas por { $speaker_start }alguém que você não conhece{ $speaker_end }
    }

journal.window.facets.curation.suggestions.name.alias = { $former_name }, que também se chama { $new_name }

journal.window.facets.curation.suggestions.name.change = { $former_name } → { $new_name }

journal.window.facets.curation.suggestions.now = seu diário diz

journal.window.facets.curation.suggestions.now.people = seu diário tem

journal.window.facets.curation.suggestions.ok = ok

journal.window.facets.curation.suggestions.open = abrir

journal.window.facets.curation.suggestions.open.activity = abrir a atividade

journal.window.facets.curation.suggestions.open.duplicates = abrir possíveis duplicatas

journal.window.facets.curation.suggestions.open.lines = abrir as falas

journal.window.facets.curation.suggestions.open.person.name = abrir { $person_name }

journal.window.facets.curation.suggestions.person.facet.membership = em { $facet_list }

journal.window.facets.curation.suggestions.person.notes.count = { $quantity ->
        [one] { $count } nota
        [many] { $count } de notas
       *[other] { $count } notas
    }

journal.window.facets.curation.suggestions.person.voice.samples.count = { $quantity ->
        [one] { $count } amostra de voz
        [many] { $count } de amostras de voz
       *[other] { $count } amostras de voz
    }

journal.window.facets.curation.suggestions.receipt.accepted.alias = sugestão de { $agent_name } aceita. agora { $former_name } também se chama { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.ask = sugestão de { $agent_name } aceita. seu diário vai pensar nisto de novo.

journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed = sugestão de { $agent_name } aceita e salva, mas seu diário não conseguiu confirmar que vai pensar nisto de novo.

journal.window.facets.curation.suggestions.receipt.accepted.merged.people = sugestão de { $agent_name } aceita. agora { $merged_name } e { $kept_name } são uma só pessoa, com o nome { $kept_name }.

journal.window.facets.curation.suggestions.receipt.accepted.partial = sugestão de { $agent_name } aceita para esta atividade. não foi possível atualizar algumas outras atividades.

journal.window.facets.curation.suggestions.receipt.accepted.rename = sugestão de { $agent_name } aceita. agora { $former_name } é { $new_name }.

journal.window.facets.curation.suggestions.receipt.accepted.simple = sugestão de { $agent_name } aceita.

journal.window.facets.curation.suggestions.receipt.dismissed.agent = dispensada. se { $agent_name } sugerir isto de novo, { $agent_name } recebe o aviso de que você já disse não.

journal.window.facets.curation.suggestions.receipt.undone.alias = desfeito. { $new_name } não é mais outro nome de { $former_name }.

journal.window.facets.curation.suggestions.receipt.undone.rename = desfeito. { $new_name } voltou a ser { $former_name }.

journal.window.facets.curation.suggestions.retry = tentar novamente

journal.window.facets.curation.suggestions.same.person.merge.action = mesclar em "{ $kept_name }"

journal.window.facets.curation.suggestions.show.all = mostrar todos os agentes

journal.window.facets.curation.suggestions.show.more = mostrar mais

journal.window.facets.curation.suggestions.stale.changed.after.agent = isto mudou depois que { $agent_name } fez a sugestão, então não há nada para aceitar. veja como está agora:

journal.window.facets.curation.suggestions.stale.chip = já mudou

journal.window.facets.curation.suggestions.stale.pair.changed.after.agent = { $first_name } ou { $second_name } mudou depois que { $agent_name } sugeriu isto, então não há nada para aceitar.

journal.window.facets.curation.suggestions.stale.pair.journal.candidate = seu diário já está perguntando se { $first_name } e { $second_name } são a mesma pessoa. você pode responder em possíveis duplicatas.

journal.window.facets.curation.suggestions.stale.pair.journal.question = seu diário tem a própria pergunta sobre { $first_name } e { $second_name }, então não há nada para aceitar aqui.

journal.window.facets.curation.suggestions.stale.pair.owner.answered = você já manteve { $first_name } e { $second_name } como pessoas separadas, então não há nada para aceitar.

journal.window.facets.curation.suggestions.suggested = sugerido

journal.window.facets.curation.suggestions.then = se você aceitar

journal.window.facets.curation.suggestions.then.account.days = seu diário volta a pensar nesta atividade, com o seu relato, e em { $affected_days }.

journal.window.facets.curation.suggestions.then.activities.days = { $quantity ->
        [one] seu diário volta a pensar nesta atividade e em { $affected_days }.
        [many] seu diário volta a pensar nestas { $count } de atividades e em { $affected_days }.
       *[other] seu diário volta a pensar nestas { $count } atividades e em { $affected_days }.
    }

journal.window.facets.curation.suggestions.then.alias.name = seu diário também chama essa pessoa de { $new_name }. a versão anterior fica no histórico de versões, onde você pode restaurá-la.

journal.window.facets.curation.suggestions.then.merge.people = seu diário mantém uma só pessoa, com o nome { $kept_name } e também chamada { $merged_name }, e passa para ela tudo o que estava associado a { $merged_name }. não é possível desfazer uma mesclagem.

journal.window.facets.curation.suggestions.then.retain.previous.name = daqui em diante, seu diário chama essa pessoa de { $new_name }. { $former_name } fica no histórico de versões, onde você pode restaurar esse nome.

journal.window.facets.curation.suggestions.undo = desfazer

journal.window.facets.curation.suggestions.undone.plain = desfeito.

journal.window.facets.curation.suggestions.updating = atualizando…

journal.window.facets.curation.suggestions.why = por quê

journal.window.facets.curation.text.loading.suggestions = carregando sugestões…

journal.window.facets.curation.visible.text.cluster = agrupamento:

journal.window.facets.curation.visible.text.could.not.load.suggestions = não foi possível carregar as sugestões.

journal.window.facets.curation.visible.text.day = dia:

journal.window.facets.curation.visible.text.loading.suggestions = carregando sugestões…

journal.window.facets.curation.visible.text.segment = segmento:

journal.window.facets.curation.visible.text.source = fonte:

journal.window.facets.curation.visible.text.stream = fluxo:

journal.window.facets.curation.window.explanation.a.close.spelling.match.was.chosen = uma grafia parecida foi escolhida automaticamente

journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing = não foi possível aceitar isso, então nada mudou. tente novamente em instantes.

journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents = não foi possível carregar o que seus agentes sugeriram.

journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you = não foi possível desfazer isso, porque você fez alterações desde então. sua alteração permanece.

journal.window.facets.curation.window.explanation.earlier.from.your.agents = anteriores dos seus agentes

journal.window.facets.curation.window.explanation.merge.them.into.one.person = mesclar em uma só pessoa

journal.window.facets.curation.window.explanation.possible.duplicate.speaker.names = possíveis nomes duplicados de quem falou

journal.window.facets.curation.window.explanation.saved.for.some.activities = salvo em algumas atividades

journal.window.facets.curation.window.explanation.that.didn.t.go.through.try = não foi possível concluir isso. tente novamente.

journal.window.facets.curation.window.explanation.the.names.have.little.in.common = os nomes têm pouco em comum

journal.window.facets.curation.window.explanation.the.suggested.entity.is.no.longer = a entidade sugerida não está mais aqui

journal.window.facets.curation.window.explanation.the.suggested.entity.is.not.a = a entidade sugerida não é uma pessoa

journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right = não é possível aceitar isto agora.

journal.window.facets.curation.window.explanation.this.was.a.recording.or.video = era uma gravação ou um vídeo sendo reproduzido

journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t = desfeito, mas seu diário não conseguiu confirmar que vai pensar nisto de novo.

journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about = desfeito. seu diário vai pensar nisto de novo sem essa alteração.

journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as = o que você aceita fica guardado como seu próprio relato.

journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it = você aceitou e depois desfez

journal.window.facets.curation.window.explanation.you.kept.them.separate = você manteve separadas

journal.window.facets.curation.window.explanation.your.account.of.it = seu relato disso

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so = seu diário não respondeu, então isto talvez já tenha sido feito. tentar novamente não vai fazer duas vezes.

journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2 = seu diário não respondeu, então isto talvez já tenha sido aceito. tentar novamente não vai aceitar duas vezes.

journal.window.facets.curation.window.explanation.your.journal.will.think.this.through = seu diário vai repensar isto como algo que você assistiu ou ouviu, sem a participação de mais ninguém.

journal.window.facets.experiences.action.add = adicionar

journal.window.facets.experiences.action.back.to.list = voltar à lista

journal.window.facets.experiences.action.cancel = cancelar

journal.window.facets.experiences.action.done = concluído

journal.window.facets.experiences.action.edit = editar

journal.window.facets.experiences.action.edit.activities = adicionar ou remover atividades

journal.window.facets.experiences.action.hide = ocultar

journal.window.facets.experiences.action.load.more = carregar vivências anteriores

journal.window.facets.experiences.action.new = nova vivência

journal.window.facets.experiences.action.open.in.activities = abrir em atividades

journal.window.facets.experiences.action.open.photo = abrir foto

journal.window.facets.experiences.action.open.transcripts = abrir em lembranças

journal.window.facets.experiences.action.remove = remover

journal.window.facets.experiences.action.save.changes = salvar alterações

journal.window.facets.experiences.action.share = compartilhar

journal.window.facets.experiences.action.show.hidden = mostrar ocultas

journal.window.facets.experiences.action.stop.showing.hidden = parar de mostrar ocultas

journal.window.facets.experiences.action.undo = desfazer

journal.window.facets.experiences.action.unhide = mostrar de novo

journal.window.facets.experiences.activities.alike = algumas dessas atividades parecem iguais, então não dá para removê-las aqui. confira o dia para ver o que há nele.

journal.window.facets.experiences.activities.cross.helper = mostra atividades próximas de outras facetas. esta vivência continua em { $facet_name }.

journal.window.facets.experiences.activities.cross.toggle = incluir atividades de outras facetas

journal.window.facets.experiences.activities.heading = atividades nesta vivência

journal.window.facets.experiences.activities.included = incluídas

journal.window.facets.experiences.activities.nearby.cross = atividades próximas nas suas facetas

journal.window.facets.experiences.activities.nearby.empty.cross = não há outras atividades próximas nas suas facetas.

journal.window.facets.experiences.activities.nearby.empty.facet = não há outras atividades próximas em { $facet_name }.

journal.window.facets.experiences.activities.nearby.facet = atividades próximas em { $facet_name }

journal.window.facets.experiences.activities.remove.note = remover uma atividade impede que seu diário a adicione de volta automaticamente.

journal.window.facets.experiences.detail.not.found = não foi possível encontrar esta vivência no seu diário. você pode escolher outra na lista.

journal.window.facets.experiences.activities.update.error = não foi possível atualizar as atividades. nada mudou.

journal.window.facets.experiences.create.day = dia

journal.window.facets.experiences.create.error = não foi possível criar esta vivência. nada mudou.

journal.window.facets.experiences.create.facet = faceta

journal.window.facets.experiences.create.fold.summary = { $quantity ->
        [one] { $count } atividade de { $source }, de { $start } a { $end }
        [many] { $count } de atividades de { $source }, de { $start } a { $end }
       *[other] { $count } atividades de { $source }, de { $start } a { $end }
    }

journal.window.facets.experiences.create.heading = nova vivência

journal.window.facets.experiences.create.no.activities = nenhuma atividade encontrada neste dia.

journal.window.facets.experiences.create.optional.placeholder = deixe em branco para seu diário escrever

journal.window.facets.experiences.create.pick.activities = escolha atividades para agrupar

journal.window.facets.experiences.create.submit = criar vivência

journal.window.facets.experiences.create.summary.optional = resumo (opcional)

journal.window.facets.experiences.create.title.optional = título (opcional)

journal.window.facets.experiences.create.validation.pick = escolha pelo menos uma atividade para começar uma vivência.

journal.window.facets.experiences.cue.edited = você editou

journal.window.facets.experiences.cue.hidden = oculta

journal.window.facets.experiences.cue.shared.by = compartilhada por { $name }

journal.window.facets.experiences.day.show.all = mostrar todos os dias

journal.window.facets.experiences.detail.placeholder = escolha uma vivência para ler os momentos e as atividades que a formam.

journal.window.facets.experiences.edit.helper = os campos que você edita ficam como você os escreveu enquanto as atividades deles continuarem nesta vivência.

journal.window.facets.experiences.edit.save.error = não foi possível salvar suas alterações. nada mudou.

journal.window.facets.experiences.empty.all.body = seu diário agrupa momentos que vale guardar depois que o dia termina, ou você pode agrupar qualquer uma das suas atividades em uma vivência por conta própria.

journal.window.facets.experiences.empty.all.heading = nenhuma vivência ainda

journal.window.facets.experiences.empty.day.create = criar uma a partir das atividades deste dia

journal.window.facets.experiences.empty.day.heading = nenhuma vivência deste dia

journal.window.facets.experiences.empty.day.none.body = quando chegarem atividades deste dia, os momentos que vale guardar vão aparecer aqui.

journal.window.facets.experiences.empty.day.none.heading = nenhuma vivência nem atividade neste dia

journal.window.facets.experiences.empty.day.today = os momentos que vale guardar de hoje aparecem depois que o dia termina, ou você pode começar uma vivência por conta própria.

journal.window.facets.experiences.empty.day.today.heading = nenhuma vivência de hoje ainda

journal.window.facets.experiences.empty.day.view.activities = ver atividades

journal.window.facets.experiences.empty.day.with.activities = { $quantity ->
        [one] { $count } atividade ficou em atividades. seu diário só transforma momentos que vale guardar em vivências, ou você pode começar uma por conta própria.
        [many] { $count } de atividades ficaram em atividades. seu diário só transforma momentos que vale guardar em vivências, ou você pode começar uma por conta própria.
       *[other] { $count } atividades ficaram em atividades. seu diário só transforma momentos que vale guardar em vivências, ou você pode começar uma por conta própria.
    }

journal.window.facets.experiences.empty.facet.body = outras facetas têm vivências que você pode explorar.

journal.window.facets.experiences.empty.facet.heading = nenhuma vivência em { $facet_name }

journal.window.facets.experiences.empty.facet.show.all = mostrar todas as facetas

journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group = o acesso dessa pessoa foi removido. seu diário não conseguiu confirmar que as lembranças compartilhadas dela saíram do grupo. escolha remover de novo para concluir.

journal.window.facets.experiences.error.account.cant.make.change.space = esta conta não pode fazer essa alteração neste espaço.

journal.window.facets.experiences.error.account.host.returned.different.photo = seu diário não conseguiu verificar a foto com o servidor da sua conta Atmosphere.

journal.window.facets.experiences.error.account.member.space = sua conta não é membro deste espaço.

journal.window.facets.experiences.error.another.sharing.change.still.progress = outra alteração de compartilhamento ainda está em andamento.

journal.window.facets.experiences.error.check.experience.being.updated = seu diário não conseguiu verificar se a vivência está sendo atualizada.

journal.window.facets.experiences.error.choose.between.one.people = escolha entre uma e 100 pessoas.

journal.window.facets.experiences.error.choose.group.name.characters.or.fewer = escolha um nome de grupo com 120 caracteres ou menos.

journal.window.facets.experiences.error.choose.much.experience.share = escolha quanto da vivência compartilhar.

journal.window.facets.experiences.error.choose.one.person.or.give.group.name = escolha uma pessoa ou dê um nome ao grupo.

journal.window.facets.experiences.error.choose.someone.other.than.own.account = escolha alguém que não seja a sua própria conta.

journal.window.facets.experiences.error.choose.someone.remove = escolha alguém para remover.

journal.window.facets.experiences.error.confirm.access.space = seu diário não conseguiu confirmar quem tem acesso a este espaço.

journal.window.facets.experiences.error.confirm.change.account.host = seu diário não conseguiu confirmar a alteração com o servidor da sua conta.

journal.window.facets.experiences.error.confirm.photo.reached.account.host = seu diário não conseguiu confirmar que a foto chegou ao servidor da sua conta.

journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here = seu diário não conseguiu confirmar que suas lembranças compartilhadas foram removidas. a associação continua aqui.

journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking = seu diário não conseguiu confirmar se o espaço foi criado. tente novamente para concluir a associação.

journal.window.facets.experiences.error.experience.changed.being.shared = a vivência mudou enquanto estava sendo compartilhada.

journal.window.facets.experiences.error.experience.no.visible.activities.share = esta vivência não tem atividades visíveis para compartilhar.

journal.window.facets.experiences.error.find.account = seu diário não conseguiu encontrar essa conta.

journal.window.facets.experiences.error.find.experience = seu diário não conseguiu encontrar essa vivência.

journal.window.facets.experiences.error.find.group.member = seu diário não conseguiu encontrar esse membro do grupo.

journal.window.facets.experiences.error.find.link = seu diário não conseguiu encontrar essa associação.

journal.window.facets.experiences.error.find.shared.memory = seu diário não conseguiu encontrar essa lembrança compartilhada.

journal.window.facets.experiences.error.finish.request = seu diário não conseguiu concluir a solicitação.

journal.window.facets.experiences.error.finish.signing.out = seu diário não conseguiu concluir a saída da conta.

journal.window.facets.experiences.error.forget.sign = seu diário não conseguiu esquecer seu acesso.

journal.window.facets.experiences.error.group.choose.space = este grupo lista mais de um espaço de lembranças compartilhadas. use o link do espaço que você quer.

journal.window.facets.experiences.error.group.no.listing = este grupo ainda não listou um espaço de lembranças compartilhadas.

journal.window.facets.experiences.error.group.sign.in = entre na Atmosphere novamente para que seu diário possa verificar quem pode ler as lembranças deste grupo.

journal.window.facets.experiences.error.invalid.experience.time = horário da vivência inválido.

journal.window.facets.experiences.error.invalid.experience.time.range = intervalo de horário da vivência inválido.

journal.window.facets.experiences.error.invite.name.shared.memory.space = este convite não indica um espaço de lembranças compartilhadas.

journal.window.facets.experiences.error.invite.valid.space.address = este convite não tem um endereço de espaço válido.

journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again = um item desta vivência mudou. abra o menu de compartilhamento de novo.

journal.window.facets.experiences.error.link.sharing.access = esta associação não tem acesso para compartilhar.

journal.window.facets.experiences.error.only.person.started.group.change.members = só quem começou este grupo pode alterar os membros dele.

journal.window.facets.experiences.error.open.connection = seu diário não conseguiu abrir a própria conexão.

journal.window.facets.experiences.error.open.sharing.settings = seu diário não conseguiu abrir as próprias configurações de compartilhamento.

journal.window.facets.experiences.error.open.sign.callback = não foi possível iniciar o acesso. tente entrar novamente.

journal.window.facets.experiences.error.page.shared.memories.no.longer.available = esta página de lembranças compartilhadas não está mais disponível.

journal.window.facets.experiences.error.photo.available = esta foto não está disponível no seu diário.

journal.window.facets.experiences.error.prepare.photo.sharing = seu diário não conseguiu preparar esta foto para compartilhar.

journal.window.facets.experiences.error.read.experience = seu diário não conseguiu ler essa vivência.

journal.window.facets.experiences.error.read.or.save.sharing.settings = seu diário não conseguiu ler nem salvar suas configurações de compartilhamento.

journal.window.facets.experiences.error.read.received.memories = seu diário não conseguiu ler as lembranças que recebeu.

journal.window.facets.experiences.error.read.selected.photo = seu diário não conseguiu ler a foto selecionada.

journal.window.facets.experiences.error.read.share.date = seu diário não conseguiu ler a data de compartilhamento.

journal.window.facets.experiences.error.read.share.settings = seu diário não conseguiu ler as configurações de compartilhamento.

journal.window.facets.experiences.error.read.sign = seu diário não conseguiu ler seu acesso.

journal.window.facets.experiences.error.received.photo.match.shared.memory = uma foto recebida não correspondia à lembrança compartilhada.

journal.window.facets.experiences.error.remove.received.copy = seu diário não conseguiu remover a cópia que recebeu.

journal.window.facets.experiences.error.renew.sign.account.host = seu diário não conseguiu renovar seu acesso com o servidor da sua conta.

journal.window.facets.experiences.error.save.received.memory = seu diário não conseguiu salvar uma lembrança recebida.

journal.window.facets.experiences.error.save.received.photo = seu diário não conseguiu salvar uma foto recebida.

journal.window.facets.experiences.error.sign.account.you.used.link = entre na conta que você usou para esta associação.

journal.window.facets.experiences.error.sign.atmosphere.account.make.change = entre na sua conta Atmosphere para fazer essa alteração.

journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy = entre na conta Atmosphere que você usou para esta associação, para que seu diário possa terminar de remover a cópia compartilhada.

journal.window.facets.experiences.error.space.exists.confirm.access = o espaço existe. seu diário não conseguiu confirmar quem tem acesso. tente novamente com as mesmas pessoas para concluir a associação.

journal.window.facets.experiences.error.space.exists.confirm.group.name = o espaço existe. seu diário não conseguiu confirmar o nome do grupo. tente novamente com o mesmo nome e as mesmas pessoas para terminar de configurar o grupo.

journal.window.facets.experiences.error.space.host.different.access.settings = o espaço no seu servidor tem configurações de acesso diferentes.

journal.window.facets.experiences.error.space.publish.access.settings = este espaço não publica as próprias configurações de acesso.

journal.window.facets.experiences.error.start.sign = seu diário não conseguiu iniciar o acesso.

journal.window.facets.experiences.error.start.sign.account.host = seu diário não conseguiu iniciar o acesso com esse servidor da conta.

journal.window.facets.experiences.error.verify.account = seu diário não conseguiu verificar essa conta.

journal.window.facets.experiences.error.verify.member.space = seu diário não conseguiu verificar um membro deste espaço.

journal.window.facets.experiences.error.verify.person.started.space = seu diário não conseguiu verificar quem começou este espaço.

journal.window.facets.experiences.error.verify.read.space = seu diário não conseguiu verificar quem pode ler este espaço.

journal.window.facets.experiences.error.verify.senders.account.name = seu diário não conseguiu verificar o nome da conta de quem enviou.

journal.window.facets.experiences.error.verify.shared.memory = seu diário não conseguiu verificar quem compartilhou esta lembrança.

journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed = seu diário não conseguiu confirmar a remoção. ele vai tentar novamente.

journal.window.facets.experiences.field.moments = momentos

journal.window.facets.experiences.field.summary = resumo

journal.window.facets.experiences.field.time = horário

journal.window.facets.experiences.field.time.end = horário de término

journal.window.facets.experiences.field.title = título

journal.window.facets.experiences.field.what.happened = o que aconteceu

journal.window.facets.experiences.group.add = adicionar pessoas pelo nome de usuário na Atmosphere

journal.window.facets.experiences.group.name = nome do grupo

journal.window.facets.experiences.group.name.help = todo mundo no grupo vê este nome.

journal.window.facets.experiences.group.roster.note = todo mundo no grupo pode ver quem mais está nele e pode compartilhar as próprias vivências aqui.

journal.window.facets.experiences.group.submit = começar o grupo

journal.window.facets.experiences.group.title = começar um grupo

journal.window.facets.experiences.heading = vivências

journal.window.facets.experiences.heading.moments = momentos

journal.window.facets.experiences.hidden.footer.count = { $quantity ->
        [one] { $count } oculta
        [many] { $count } ocultas
       *[other] { $count } ocultas
    }

journal.window.facets.experiences.hidden.showing.count = { $quantity ->
        [one] mostrando { $count } oculta
        [many] mostrando { $count } ocultas
       *[other] mostrando { $count } ocultas
    }

journal.window.facets.experiences.hide.error = não foi possível ocultar esta vivência. nada mudou.

journal.window.facets.experiences.hold.kept = mantido como você escreveu

journal.window.facets.experiences.hold.release = deixar seu diário reescrever

journal.window.facets.experiences.hold.release.confirm.action.moment = reescrever o momento salvo

journal.window.facets.experiences.hold.release.confirm.action.summary = reescrever o resumo salvo

journal.window.facets.experiences.hold.release.confirm.action.title = reescrever o título salvo

journal.window.facets.experiences.hold.release.confirm.body.moment = isto substitui o texto do momento que você salvou por uma versão nova do seu diário. não é possível desfazer a reescrita.

journal.window.facets.experiences.hold.release.confirm.body.summary = isto substitui o texto do resumo que você salvou por um resumo novo do seu diário. não é possível desfazer a reescrita.

journal.window.facets.experiences.hold.release.confirm.body.title = isto substitui o título que você salvou por um título novo do seu diário. não é possível desfazer a reescrita.

journal.window.facets.experiences.hold.release.confirm.cancel = manter meu texto

journal.window.facets.experiences.hold.release.confirm.title.moment = deixar seu diário reescrever este momento?

journal.window.facets.experiences.hold.release.confirm.title.summary = deixar seu diário reescrever este resumo?

journal.window.facets.experiences.hold.release.confirm.title.title = deixar seu diário reescrever este título?

journal.window.facets.experiences.hold.release.receipt.moment = um momento novo entrou na fila. ele é atualizado em segundo plano.

journal.window.facets.experiences.hold.release.receipt.summary = um resumo novo entrou na fila. ele é atualizado em segundo plano.

journal.window.facets.experiences.hold.release.receipt.title = um título novo entrou na fila. ele é atualizado em segundo plano.

journal.window.facets.experiences.invite.back = voltar ao compartilhamento de { $title }

journal.window.facets.experiences.invite.body = envie do jeito que vocês dois costumam conversar. ele abre no diário da outra pessoa, ou em qualquer app que leia lembranças compartilhadas.

journal.window.facets.experiences.invite.copy = copiar link

journal.window.facets.experiences.invite.heading = envie este link para { $name }

journal.window.facets.experiences.invite.more = outras formas de abrir

journal.window.facets.experiences.invite.more.body = este é o endereço do próprio espaço. qualquer diário ou app que leia lembranças compartilhadas pode abri-lo a partir daqui.

journal.window.facets.experiences.invite.privacy = o link abre uma página em solstone.app, mas a parte que identifica o seu espaço fica no navegador da outra pessoa, então sol pbc nunca fica sabendo dela.

journal.window.facets.experiences.join.action = participar

journal.window.facets.experiences.join.body = você vai ver o que { $name } compartilha em compartilhado com você. participar não compartilha nenhuma das suas vivências.

journal.window.facets.experiences.join.body.someone = você vai ver o que a pessoa compartilha em compartilhado com você. participar não compartilha nenhuma das suas vivências.

journal.window.facets.experiences.join.done = pronto, você entrou. o que { $name } compartilha aparece em compartilhado com você.

journal.window.facets.experiences.join.from = este convite é de { $account }.

journal.window.facets.experiences.join.later = agora não

journal.window.facets.experiences.join.open = abrir compartilhado com você

journal.window.facets.experiences.join.paste.help = cole o que você recebeu: um link de convite começando com { $invite_prefix }, um endereço de espaço começando com { $space_prefix } ou o nome de usuário ou DID de um grupo.

journal.window.facets.experiences.join.paste.invalid = isso não é um link de convite, um endereço de espaço, nem o nome de usuário ou DID de um grupo. confira o que você recebeu.

journal.window.facets.experiences.join.paste.label = o link de convite, o endereço do espaço ou o nome de usuário do grupo

journal.window.facets.experiences.join.paste.open = abrir o convite

journal.window.facets.experiences.join.shareback = você também pode compartilhar suas vivências com { $name } aqui, quando quiser.

journal.window.facets.experiences.join.signin = para participar, primeiro entre com sua conta Atmosphere.

journal.window.facets.experiences.join.title = { $name } quer compartilhar vivências com você

journal.window.facets.experiences.join.title.someone = alguém quer compartilhar vivências com você

journal.window.facets.experiences.join.who = neste espaço

journal.window.facets.experiences.link.close.group = fechar este grupo

journal.window.facets.experiences.link.close.group.body = tudo o que você compartilhou sai dele, e ninguém pode adicionar mais nada. as cópias que as pessoas já têm ficam com elas.

journal.window.facets.experiences.link.handle = nome de usuário da pessoa na Atmosphere

journal.window.facets.experiences.link.handle.help = peça à pessoa. ele se parece com um endereço da web.

journal.window.facets.experiences.link.handle.placeholder = por exemplo, rosaline.verona.example

journal.window.facets.experiences.link.leave.group = sair deste grupo

journal.window.facets.experiences.link.leave.group.body = suas vivências saem dele, e você deixa de receber as das outras pessoas. as cópias que as pessoas já têm ficam com elas.

journal.window.facets.experiences.link.notfound = não foi possível encontrar { $handle }. confira a grafia com a pessoa.

journal.window.facets.experiences.link.shareback = deixar que a pessoa também compartilhe as vivências dela aqui

journal.window.facets.experiences.link.shareback.help = o diário ou app dessa pessoa pode adicionar coisas a este espaço, então você vê o que ela compartilha.

journal.window.facets.experiences.link.shared.list = o que você compartilhou aqui

journal.window.facets.experiences.link.shared.none = nada ainda.

journal.window.facets.experiences.link.title = associar alguém

journal.window.facets.experiences.link.unlink = desassociar { $name }

journal.window.facets.experiences.link.unlink.body = tudo o que você compartilhou com { $name } sai do seu espaço. as cópias que a pessoa já tem ficam com ela.

journal.window.facets.experiences.load.error = não foi possível carregar as vivências. recarregue para tentar novamente.

journal.window.facets.experiences.loading = carregando vivências...

journal.window.facets.experiences.loading.more = carregando vivências anteriores...

journal.window.facets.experiences.media.photo.alt = foto deste momento

journal.window.facets.experiences.member.add = adicionar alguém

journal.window.facets.experiences.member.add.help = quem você adicionar pode ver tudo o que já foi compartilhado aqui.

journal.window.facets.experiences.member.can.see = pode ver

journal.window.facets.experiences.member.can.share = pode ver e compartilhar

journal.window.facets.experiences.member.heading = neste espaço

journal.window.facets.experiences.member.remove = remover

journal.window.facets.experiences.member.remove.body = a pessoa deixa de receber vivências novas e atualizadas deste grupo. o que ela já tem fica com ela.

journal.window.facets.experiences.member.remove.title = remover { $name } de { $group }?

journal.window.facets.experiences.member.you = você

journal.window.facets.experiences.meta.moments.count = { $quantity ->
        [one] { $count } momento
        [many] { $count } de momentos
       *[other] { $count } momentos
    }

journal.window.facets.experiences.meta.photos.count = { $quantity ->
        [one] { $count } foto
        [many] { $count } de fotos
       *[other] { $count } fotos
    }

journal.window.facets.experiences.meta.about = sobre { $names }

journal.window.facets.experiences.meta.with = com { $people }

journal.window.facets.experiences.moment.add = adicionar um momento

journal.window.facets.experiences.moment.from = de { $activity }

journal.window.facets.experiences.moment.move.down = mover o momento para baixo

journal.window.facets.experiences.moment.move.up = mover o momento para cima

journal.window.facets.experiences.moment.photo.attach = anexar

journal.window.facets.experiences.moment.photo.attached = anexada

journal.window.facets.experiences.moment.photos.empty = nenhuma foto anexada às atividades desta vivência.

journal.window.facets.experiences.moment.photos.label = fotos neste momento

journal.window.facets.experiences.moment.remove = remover momento

journal.window.facets.experiences.people.account = sua conta Atmosphere

journal.window.facets.experiences.people.account.none = o compartilhamento usa sua conta Atmosphere. entre por aqui e seu diário guarda o acesso.

journal.window.facets.experiences.people.account.renew = entre novamente até { $date } para continuar compartilhando.

journal.window.facets.experiences.people.account.signed = sessão aberta como { $handle }

journal.window.facets.experiences.people.account.signin = entrar com Atmosphere

journal.window.facets.experiences.people.account.signout = sair

journal.window.facets.experiences.people.detail.placeholder = escolha uma pessoa ou um grupo para ver o que você compartilha.

journal.window.facets.experiences.people.empty.detail = quando você se associar a alguém ou começar um grupo, o que você compartilhar aparece aqui.

journal.window.facets.experiences.people.empty.groups = nenhum grupo ainda.

journal.window.facets.experiences.people.empty.people = ninguém associado ainda.

journal.window.facets.experiences.people.groups = grupos

journal.window.facets.experiences.people.join.invite = participar a partir de um convite

journal.window.facets.experiences.people.link.person = associar alguém

journal.window.facets.experiences.people.people = pessoas

journal.window.facets.experiences.people.row.invited = convite em { $date }

journal.window.facets.experiences.people.signin.required = entre com Atmosphere acima para associar alguém ou começar um grupo.

journal.window.facets.experiences.people.start.group = começar um grupo

journal.window.facets.experiences.people.unbuilt = pessoas e grupos ainda não estão neste build.

journal.window.facets.experiences.preview.made.from = formado a partir de

journal.window.facets.experiences.preview.parts = { $quantity ->
        [one] { $count } segmento
        [many] { $count } de segmentos
       *[other] { $count } segmentos
    }

journal.window.facets.experiences.preview.with = com { $names }

journal.window.facets.experiences.prov.parts.hide = { $quantity ->
        [one] ocultar o segmento
        [many] ocultar os segmentos
       *[other] ocultar os segmentos
    }

journal.window.facets.experiences.prov.parts.show = { $quantity ->
        [one] mostrar o segmento
        [many] mostrar os { $count } de segmentos
       *[other] mostrar os { $count } segmentos
    }

journal.window.facets.experiences.provenance.helper = abra uma atividade para ver todos os detalhes ou vá direto a um segmento da transcrição.

journal.window.facets.experiences.provenance.summary = { $quantity ->
        [one] com base em { $count } atividade
        [many] com base em { $count } de atividades
       *[other] com base em { $count } atividades
    }

journal.window.facets.experiences.receipt.copied = link copiado.

journal.window.facets.experiences.receipt.linked = associação feita com { $name }. envie o link à pessoa para que ela encontre o que você compartilha.

journal.window.facets.experiences.receipt.photos.omitted = { $count ->
        [one] compartilhada com { $name } sem { $count } das fotos que você escolheu.
        [many] compartilhada com { $name } sem { $count } das fotos que você escolheu.
       *[other] compartilhada com { $name } sem { $count } das fotos que você escolheu.
    }

journal.window.facets.experiences.receipt.saved = salvo. { $name } recebe a nova versão.

journal.window.facets.experiences.receipt.shared = compartilhada com { $name }. quando esta vivência mudar, a cópia da pessoa também é atualizada.

journal.window.facets.experiences.receipt.unshared = você parou de compartilhar com { $name }.

journal.window.facets.experiences.received.empty.body = quando uma pessoa que você associou compartilhar uma vivência, ela aparece aqui, marcada com quem compartilhou.

journal.window.facets.experiences.received.empty.heading = nada compartilhado com você ainda

journal.window.facets.experiences.received.footer = { $name } compartilhou isto. é atualizado quando a pessoa faz alterações.

journal.window.facets.experiences.received.from.group = em { $group }

journal.window.facets.experiences.received.lost = você não está mais no espaço de { $name }. o que você já tinha continua aqui.

journal.window.facets.experiences.received.made.from.help = { $name } compartilhou quando elas aconteceram, não o que dizem.

journal.window.facets.experiences.received.no.reshare = vivências compartilhadas com você não podem ser repassadas a partir do seu diário.

journal.window.facets.experiences.received.private = fica fora das suas próprias vivências.

journal.window.facets.experiences.received.unbuilt = vivências compartilhadas com você ainda não estão neste build.

journal.window.facets.experiences.review.activities = { $quantity ->
        [one] { $count } atividade
        [many] { $count } de atividades
       *[other] { $count } atividades
    }

journal.window.facets.experiences.scope.activities = { $quantity ->
        [one] { $count } título de atividade com os horários
        [many] { $count } de títulos de atividades com os horários
       *[other] { $count } títulos de atividades com os horários
    }

journal.window.facets.experiences.scope.all = todas as facetas

journal.window.facets.experiences.scope.facet = mostrando { $facet_name }

journal.window.facets.experiences.scope.moments = { $quantity ->
        [one] { $count } momento
        [many] { $count } de momentos
       *[other] { $count } momentos
    }

journal.window.facets.experiences.scope.people = { $quantity ->
        [one] { $count } pessoa
        [many] { $count } de pessoas
       *[other] { $count } pessoas
    }

journal.window.facets.experiences.scope.photos = { $quantity ->
        [one] { $count } foto
        [many] { $count } de fotos
       *[other] { $count } fotos
    }

journal.window.facets.experiences.scope.places = { $quantity ->
        [one] { $count } lugar
        [many] { $count } de lugares
       *[other] { $count } lugares
    }

journal.window.facets.experiences.shared.action.another = compartilhar com outra pessoa

journal.window.facets.experiences.shared.action.change = alterar

journal.window.facets.experiences.shared.action.review = revisar

journal.window.facets.experiences.shared.action.unshare = parar de compartilhar

journal.window.facets.experiences.shared.heading = compartilhada com

journal.window.facets.experiences.shared.left.out = { $quantity ->
        [one] { $count } de fora
        [many] { $count } de fora
       *[other] { $count } de fora
    }

journal.window.facets.experiences.shared.state.ok = em dia

journal.window.facets.experiences.shared.state.review = aguardando sua revisão

journal.window.facets.experiences.shared.state.review.body = parte desta vivência está aguardando: { $parts }. nada dessa parte vai para { $name } até você revisar.

journal.window.facets.experiences.shared.state.signin = entrar novamente

journal.window.facets.experiences.shared.state.signin.body = entre na conta Atmosphere que você usou para esta associação para concluir o compartilhamento.

journal.window.facets.experiences.shared.state.updating = atualizando

journal.window.facets.experiences.shared.state.updating.body = seu diário está reescrevendo partes desta vivência. { $name } recebe a nova versão quando ele terminar.

journal.window.facets.experiences.shared.state.waiting = aguardando envio

journal.window.facets.experiences.shared.state.waiting.body = suas escolhas estão salvas. seu diário vai tentar novamente.

journal.window.facets.experiences.shared.tier.full = visão geral, momentos, fotos e atividades

journal.window.facets.experiences.shared.tier.moments = visão geral, momentos e fotos

journal.window.facets.experiences.shared.tier.overview = somente a visão geral

journal.window.facets.experiences.sheet.act.goes = vai para { $name }

journal.window.facets.experiences.sheet.act.goes.heading = o título, "{ $title }"

journal.window.facets.experiences.sheet.act.goes.parts = { $quantity ->
        [one] quando o segmento começou e terminou
        [many] quando cada um dos { $count } de segmentos começou e terminou
       *[other] quando cada um dos { $count } segmentos começou e terminou
    }

journal.window.facets.experiences.sheet.act.goes.times = quando aconteceu, { $time }

journal.window.facets.experiences.sheet.act.hide = ocultar o que vai

journal.window.facets.experiences.sheet.act.show = mostrar o que vai

journal.window.facets.experiences.sheet.act.stays = fica no seu diário

journal.window.facets.experiences.sheet.action.retry = tentar novamente

journal.window.facets.experiences.sheet.custody = vai do seu diário para a sua conta Atmosphere, em um espaço para as pessoas que você deixar entrar. sol pbc nunca vê isso.

journal.window.facets.experiences.sheet.custody.hosts = os espaços não têm criptografia de ponta a ponta. quem administra o servidor da sua conta Atmosphere, e os servidores das pessoas com quem você compartilha, pode ler o que está guardado lá, assim como pode ler seus posts.

journal.window.facets.experiences.sheet.custody.more = como isso funciona

journal.window.facets.experiences.sheet.custody.signed = o próprio diário grava o item, com o seu acesso. nada passa por sol pbc no caminho.

journal.window.facets.experiences.sheet.custody.unshare = quando você para de compartilhar, o item sai do espaço e os apps das pessoas o removem na próxima verificação. uma cópia que alguém já tenha pode continuar com essa pessoa.

journal.window.facets.experiences.sheet.edit.words = quer outras palavras? { $edit_start }edite a vivência{ $edit_end }. as alterações chegam a todas as pessoas com quem ela é compartilhada.

journal.window.facets.experiences.sheet.error.send = não foi possível confirmar se a alteração chegou à sua conta Atmosphere. suas escolhas continuam aqui. tente novamente.

journal.window.facets.experiences.sheet.group.activities = atividades

journal.window.facets.experiences.sheet.group.members = { $quantity ->
        [one] { $count } pessoa
        [many] { $count } de pessoas
       *[other] { $count } pessoas
    }

journal.window.facets.experiences.sheet.group.moments = momentos

journal.window.facets.experiences.sheet.group.about = sobre

journal.window.facets.experiences.sheet.group.people = pessoas

journal.window.facets.experiences.sheet.group.photos = fotos

journal.window.facets.experiences.sheet.group.places = lugares

journal.window.facets.experiences.sheet.named = o nome { $first } ainda aparece aqui: { $where }.

journal.window.facets.experiences.sheet.named.fix.activity = para deixar o nome fora das atividades, deixe essa atividade de fora.

journal.window.facets.experiences.sheet.named.fix.words = para mudar as palavras, edite a vivência.

journal.window.facets.experiences.sheet.pane.choose = escolher

journal.window.facets.experiences.sheet.pane.preview = prévia

journal.window.facets.experiences.sheet.photo.help = as fotos vão sem a localização nem os dados da câmera.

journal.window.facets.experiences.sheet.place.help = vai como o nome, não como um ponto no mapa.

journal.window.facets.experiences.sheet.preview = o que { $name } vai ver

journal.window.facets.experiences.sheet.preview.help = isto é o que vai para { $name }, além de detalhes no item abaixo, como nomes completos, horários exatos e seu fuso horário. o app dessa pessoa decide como aparece.

journal.window.facets.experiences.sheet.preview.none = o que a pessoa vai ver

journal.window.facets.experiences.sheet.preview.record = ver o próprio item

journal.window.facets.experiences.sheet.review.heading = aguardando sua revisão

journal.window.facets.experiences.sheet.review.help = escolha o que compartilhar com { $name }. o que você deixar sem marcar fica de fora.

journal.window.facets.experiences.sheet.scope = vai para { $name }: o título, o resumo e quando aconteceu, além de { $parts }.

journal.window.facets.experiences.sheet.scope.left = { $quantity ->
        [one] { $count } de fora.
        [many] { $count } de fora.
       *[other] { $count } de fora.
    }

journal.window.facets.experiences.sheet.scope.only = vai para { $name }: o título, o resumo e quando aconteceu.

journal.window.facets.experiences.sheet.signin.action = entrar com Atmosphere

journal.window.facets.experiences.sheet.signin.body = entre com uma conta Bluesky ou outra conta Atmosphere compatível para compartilhar vivências. seu diário entra diretamente e guarda o acesso.

journal.window.facets.experiences.sheet.signin.heading = entre para compartilhar

journal.window.facets.experiences.sheet.submit = compartilhar com { $name }

journal.window.facets.experiences.sheet.submit.none = compartilhar

journal.window.facets.experiences.sheet.submit.update = salvar para { $name }

journal.window.facets.experiences.sheet.them = a pessoa

journal.window.facets.experiences.sheet.tier = quanto

journal.window.facets.experiences.sheet.tier.full = visão geral, momentos, fotos e atividades

journal.window.facets.experiences.sheet.tier.full.help.times = adiciona as atividades que a formaram: o título de cada uma e quando ela e os segmentos dela começaram e terminaram. o que elas dizem fica no seu diário.

journal.window.facets.experiences.sheet.tier.moments = visão geral, momentos e fotos

journal.window.facets.experiences.sheet.tier.moments.help = adiciona cada momento e as fotos que você escolheu para ele.

journal.window.facets.experiences.sheet.tier.overview = somente a visão geral

journal.window.facets.experiences.sheet.tier.overview.help = o título, o resumo e quando aconteceu, além das pessoas e dos lugares que você mantiver.

journal.window.facets.experiences.sheet.title = compartilhar esta vivência

journal.window.facets.experiences.sheet.validation.pick = primeiro, escolha com quem compartilhar.

journal.window.facets.experiences.sheet.whats.in = o que ela contém

journal.window.facets.experiences.sheet.whats.in.help = o que você deixar de fora continua de fora, mesmo quando esta vivência for atualizada.

journal.window.facets.experiences.sheet.with = com

journal.window.facets.experiences.sheet.with.already = já compartilhada

journal.window.facets.experiences.sheet.with.empty = você ainda não associou ninguém. associe uma pessoa ou comece um grupo e depois compartilhe aqui.

journal.window.facets.experiences.sheet.with.link = associar alguém

journal.window.facets.experiences.sheet.with.unbuilt = associar pessoas e grupos ainda não está neste build. você já pode escolher o que vai e ver a prévia.

journal.window.facets.experiences.signin.failed = a entrada não terminou. tente novamente ou confira seu nome de usuário ou servidor.

journal.window.facets.experiences.signin.open = abrir a página de acesso novamente

journal.window.facets.experiences.signin.paste.body = se o seu navegador estiver em outro computador, copie o endereço em que ele parou depois que você entrou, mesmo que essa página não carregue, e cole aqui.

journal.window.facets.experiences.signin.paste.label = o endereço para onde o navegador voltou

journal.window.facets.experiences.signin.paste.more = seu navegador está em outro computador?

journal.window.facets.experiences.signin.paste.submit = concluir a entrada

journal.window.facets.experiences.signin.waiting = conclua a entrada na página que abriu. esta tela continua sozinha quando você terminar.

journal.window.facets.experiences.signin.where.help = opcional. deixe em branco para entrar em { $default_host } ou digite seu nome de usuário ou o endereço do seu servidor pessoal.

journal.window.facets.experiences.signin.where.label = seu nome de usuário ou servidor

journal.window.facets.experiences.social.error = não foi possível acessar sua conta Atmosphere. tente novamente em instantes.

journal.window.facets.experiences.source.unknown = uma fonte desconhecida

journal.window.facets.experiences.tab.people = pessoas e grupos

journal.window.facets.experiences.tab.received = compartilhado com você

journal.window.facets.experiences.tab.yours = suas

journal.window.facets.experiences.tip.body = uma vivência reúne uma ou mais atividades de uma conversa, um passeio ou um período de trabalho que vale guardar. as outras atividades ficam em atividades, ou você pode agrupar qualquer uma delas em uma vivência por conta própria.

journal.window.facets.experiences.tip.dismiss = entendi

journal.window.facets.experiences.tip.heading = o que são vivências

journal.window.facets.experiences.tip.schematic.activities = atividades (períodos individuais em uma faceta)

journal.window.facets.experiences.tip.schematic.ex1 = 17:40 · compras no mercado

journal.window.facets.experiences.tip.schematic.ex2 = 19:15 · conversa no jantar

journal.window.facets.experiences.tip.schematic.ex3 = 19:20 · foto da mesa

journal.window.facets.experiences.tip.schematic.exp.meta = 2 momentos · 1 foto

journal.window.facets.experiences.tip.schematic.exp.title = jantar com vizinhos

journal.window.facets.experiences.tip.schematic.experience = vivência

journal.window.facets.experiences.unhide.error = não foi possível mostrar esta vivência de novo. nada mudou.

journal.window.facets.experiences.unshare.body = ela sai do seu espaço, e o app da pessoa a remove na próxima verificação. uma cópia que a pessoa já tenha pode continuar com ela.

journal.window.facets.experiences.unshare.confirm = parar de compartilhar

journal.window.facets.experiences.unshare.keep = continuar compartilhando

journal.window.facets.experiences.unshare.title = parar de compartilhar com { $name }?

journal.window.facets.experiences.updating.create = escrevendo um primeiro rascunho a partir das atividades que você escolheu.

journal.window.facets.experiences.updating.plain = atualizando esta vivência a partir das atividades dela.

journal.window.facets.experiences.updating.with.holds = atualizando as partes não editadas a partir das atividades dela. suas edições ficam enquanto as atividades delas continuarem.

journal.window.facets.experiences.where.activity = uma atividade

journal.window.facets.experiences.where.moment = um momento

journal.window.facets.experiences.where.summary = o resumo

journal.window.facets.experiences.where.title = o título

journal.window.link.absent = isso não está no seu diário.

journal.window.link.back = ← voltar

journal.window.link.heading = não é possível abrir esta fonte

journal.window.link.invalid = seu diário não vai seguir este link.

journal.window.link.open.journal = abrir seu diário

journal.window.link.read.error = seu diário não conseguiu verificar esta fonte.

journal.window.link.try.again = tentar novamente

journal.window.link.unsupported = seu diário não pode mostrar este tipo de fonte.

journal.window.link.wrong.journal.detail = pode ser de outro diário, ou o link pode ter mudado.

journal.window.link.wrong.journal.heading = não é possível abrir este link aqui.

journal.window.notes.transcript.edited = editada

journal.window.notes.transcript.removed = não está mais no cofre

journal.window.notes.transcript.removed.folder = não está mais na pasta

journal.window.notes.transcript.removed.words = { $quantity ->
        [one] { $count } palavra removida.
        [many] { $count } de palavras removidas.
       *[other] { $count } palavras removidas.
    }

journal.window.notes.transcript.renamed = renomeada de { $path }

journal.window.notes.transcript.source = Fonte: { $path }

journal.window.shared.api.authentication.required = Autenticação necessária

journal.window.shared.api.malformed.response = Resposta do servidor malformada

journal.window.shared.api.request.failed = isso não funcionou. tente novamente em instantes.

journal.window.shared.api.request.failed.http = A solicitação falhou (HTTP{ $slot1 }{ $http_status })

journal.window.shared.api.window.explanation.couldn.t.finish.that.request = não foi possível concluir essa solicitação.

journal.window.shared.app.disclosure.label.show.details = mostrar detalhes

journal.window.shared.app.label.disable = desativar

journal.window.shared.app.label.try.now = Tentar agora

journal.window.shared.app.notice.background.task = { $app_name }:{ $slot1 }tarefa em segundo plano

journal.window.shared.app.notification.segments = { $count }{ $slot1 }segmentos

journal.window.shared.app.notification.title = Notificação

journal.window.shared.app.request.failed = isso não funcionou. tente novamente em instantes.

journal.window.shared.write.unconfirmed = não foi possível confirmar uma alteração que você fez. talvez ela já tenha sido feita, então verifique antes de tentar novamente.

journal.window.shared.write.not.sent = uma alteração que você fez não foi salva. tente novamente.

journal.window.shared.write.again.question = talvez uma alteração anterior aqui já tenha sido feita ou ainda seja feita. fazer a nova alteração mesmo assim?

journal.window.shared.write.again.action = fazer a nova alteração

journal.window.shared.app.visible.text.click.to.copy = (clique para copiar)

journal.window.shared.app.visible.text.copied = (copiado)

journal.window.shared.app.visible.text.reason.code = código do motivo:

journal.window.shared.app.visible.text.reference = referência:

journal.window.shared.app.visible.text.server.reason = Motivo do servidor:

journal.window.shared.app.visible.text.still.working = ainda em andamento…

journal.window.shared.app.visible.text.time = horário:

journal.window.shared.app.window.explanation.also.remove.it.from.your.backups = também remover este item dos seus backups

journal.window.shared.app.window.explanation.also.remove.them.from.your.backups = também remover estes itens dos seus backups

journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens = o backup está em pausa, então isso acontece quando você o retomar.

journal.window.shared.app.window.explanation.couldn.t.load.this.section = não foi possível carregar esta seção

journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some = não foi possível conectar ao seu diário. algumas atualizações em segundo plano estão em pausa.

journal.window.shared.app.window.explanation.reload.to.try.again = recarregue para tentar novamente.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.next = em seguida, isso será removido dos seus backups.

journal.window.shared.app.window.explanation.removing.it.from.your.backups.once = isso será removido dos seus backups quando você retomar o backup.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.next = em seguida, esses itens serão removidos dos seus backups.

journal.window.shared.app.window.explanation.removing.them.from.your.backups.once = esses itens serão removidos dos seus backups quando você retomar o backup.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a = depois disso, restaurar seu diário de um backup não vai trazer isso de volta. seus backups continuam lá, com todo o resto que há neles.

journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2 = depois disso, restaurar seu diário de um backup não vai trazer esses itens de volta. seus backups continuam lá, com todo o resto que há neles.

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your = seu diário não conseguiu verificar seus backups agora há pouco, então isto os deixa como estão. para remover isto dos seus backups também, espere e apague depois.

journal.window.shared.console.link.message.count = { $quantity ->
        [one] mensagens do sistema ({ $count })
        [many] mensagens do sistema ({ $count })
       *[other] mensagens do sistema ({ $count })
    }

journal.window.shared.console.link.unread.count = { $quantity ->
        [one] mensagens do sistema, { $count } não lida
        [many] mensagens do sistema, { $count } não lidas
       *[other] mensagens do sistema, { $count } não lidas
    }

journal.window.shared.console.snapshot.message.count = { $quantity ->
        [one] cópia instantânea de { $count } mensagem do sistema
        [many] cópia instantânea de { $count } de mensagens do sistema
       *[other] cópia instantânea de { $count } mensagens do sistema
    }

journal.window.shared.date.format.day.time = { $day },{ $slot1 }{ $time }

journal.window.shared.date.format.duration.hour.and.minute.count = { $quantity ->
        [one] { $hours } h { $minutes_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
        [many] { $hours } h { $minutes_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
       *[other] { $hours } h { $minutes_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
    }

journal.window.shared.date.format.duration.hour.count = { $quantity ->
        [one] { $hours } h
        [many] { $hours } h
       *[other] { $hours } h
    }

journal.window.shared.date.format.duration.minute.and.second.count = { $quantity ->
        [one] { $minutes } min { $seconds_quantity ->
            [one] { $seconds } s
            [many] { $seconds } s
           *[other] { $seconds } s
        }
        [many] { $minutes } min { $seconds_quantity ->
            [one] { $seconds } s
            [many] { $seconds } s
           *[other] { $seconds } s
        }
       *[other] { $minutes } min { $seconds_quantity ->
            [one] { $seconds } s
            [many] { $seconds } s
           *[other] { $seconds } s
        }
    }

journal.window.shared.date.format.duration.minute.count = { $quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }

journal.window.shared.date.format.duration.second.count = { $quantity ->
        [one] { $seconds } s
        [many] { $seconds } s
       *[other] { $seconds } s
    }

journal.window.shared.date.format.duration.unavailable = duração indisponível

journal.window.shared.date.format.import.audio = áudio

journal.window.shared.date.format.import.document = documentos

journal.window.shared.date.format.import.ics = calendário

journal.window.shared.date.format.import.image = imagens

journal.window.shared.date.format.import.journal.archive = outro diário

journal.window.shared.date.format.import.obsidian = notas

journal.window.shared.date.format.imported.source.label = { $source_name }{ $slot1 }· importado

journal.window.shared.date.format.lane.byo = seu próprio modelo

journal.window.shared.date.format.lane.default = processamento

journal.window.shared.date.format.lane.local = pensamento local

journal.window.shared.date.format.lane.spp = processamento confidencial

journal.window.shared.date.format.months.since.apr = abr

journal.window.shared.date.format.months.since.aug = ago

journal.window.shared.date.format.months.since.dec = dez

journal.window.shared.date.format.months.since.feb = fev

journal.window.shared.date.format.months.since.jan = jan

journal.window.shared.date.format.months.since.jul = jul

journal.window.shared.date.format.months.since.jun = jun

journal.window.shared.date.format.months.since.mar = mar

journal.window.shared.date.format.months.since.may = mai

journal.window.shared.date.format.months.since.nov = nov

journal.window.shared.date.format.months.since.oct = out

journal.window.shared.date.format.months.since.sep = set

journal.window.shared.date.format.source.browser = seu navegador

journal.window.shared.date.format.source.phone = seu celular

journal.window.shared.date.format.source.terminal = seu terminal

journal.window.shared.date.format.source.unknown = fonte desconhecida

journal.window.shared.date.format.source.watch = seu relógio

journal.window.shared.date.format.time.unavailable = horário indisponível

journal.window.shared.date.nav.accessible.name.change.date.level = mudar o nível de data

journal.window.shared.date.nav.accessible.name.go.to.today = ir para hoje

journal.window.shared.date.nav.accessible.name.next = próximo

journal.window.shared.date.nav.accessible.name.next.day = próximo dia

journal.window.shared.date.nav.accessible.name.previous = anterior

journal.window.shared.date.nav.accessible.name.previous.day = dia anterior

journal.window.shared.date.nav.cell.date.and.count = { $day_label }, { $quantity_label }

journal.window.shared.date.nav.cell.selected = { $day_label }, selecionado

journal.window.shared.date.nav.days.counting = ainda contando os dias…

journal.window.shared.date.nav.days.loading = carregando dias…

journal.window.shared.date.nav.index.failed.day.count = { $quantity ->
        [one] não foi possível contar { $count } dia. ainda tentando.
        [many] não foi possível contar { $count } de dias. ainda tentando.
       *[other] não foi possível contar { $count } dias. ainda tentando.
    }

journal.window.shared.date.nav.months.label.april = abril

journal.window.shared.date.nav.months.label.august = agosto

journal.window.shared.date.nav.months.label.december = dezembro

journal.window.shared.date.nav.months.label.february = fevereiro

journal.window.shared.date.nav.months.label.january = janeiro

journal.window.shared.date.nav.months.label.july = julho

journal.window.shared.date.nav.months.label.june = junho

journal.window.shared.date.nav.months.label.march = março

journal.window.shared.date.nav.months.label.may = maio

journal.window.shared.date.nav.months.label.november = novembro

journal.window.shared.date.nav.months.label.october = outubro

journal.window.shared.date.nav.months.label.september = setembro

journal.window.shared.date.nav.months.loading = carregando meses…

journal.window.shared.date.nav.visible.text.pick.a.day = escolha um dia

journal.window.shared.date.nav.visible.text.today = hoje

journal.window.shared.date.nav.visible.text.try.again = tentar novamente

journal.window.shared.date.nav.week.current = Esta semana

journal.window.shared.date.nav.week.headline.month.day = semana de{ $slot1 }{ $day }{ $slot2 }de { $month }

journal.window.shared.date.nav.week.option.month.day = semana de{ $slot1 }{ $day }{ $slot2 }de { $month }

journal.window.shared.date.nav.week.previous = Semana passada

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have = não foi possível carregar quais dias têm material.

journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have = não foi possível carregar quais meses têm material.

journal.window.shared.day.grid.calendar.year = calendário de{ $slot1 }{ $year }

journal.window.shared.day.grid.cell.date.and.count = { $day_label }: { $quantity_label }

journal.window.shared.day.grid.cell.date.and.pending.count = { $day_label }: { $quantity_label }, consolidação pendente

journal.window.shared.day.grid.range.cleared = intervalo limpo

journal.window.shared.day.grid.visible.text.less = menos

journal.window.shared.day.grid.visible.text.more = mais

journal.window.shared.day.grid.visible.text.none = nenhum

journal.window.shared.day.grid.visible.text.open = abrir →

journal.window.shared.day.grid.visible.text.pending.rollup = consolidação pendente

journal.window.shared.day.grid.visible.text.yes = sim

journal.window.shared.diagnostic.console.reason.code = código do motivo

journal.window.shared.diagnostic.console.server.reason = Motivo do servidor

journal.window.shared.diagnostic.console.visible.text.http = · HTTP

journal.window.shared.error.handler.window.explanation.couldn.t.load.part.of.this = não foi possível carregar parte desta página.

journal.window.shared.error.handler.window.explanation.navigation.aborted.a.read = a navegação interrompeu uma leitura:

journal.window.shared.error.handler.window.explanation.something.on.this.page.didn.t = algo nesta página não funcionou.

journal.window.shared.gate.drawer.audio.recordings.count = { $quantity ->
        [one] gravações com áudio: { $count }
        [many] gravações com áudio: { $count }
       *[other] gravações com áudio: { $count }
    }

journal.window.shared.gate.drawer.manual.tags.count = { $quantity ->
        [one] falas que você ensinou: { $count }
        [many] falas que você ensinou: { $count }
       *[other] falas que você ensinou: { $count }
    }

journal.window.shared.gate.drawer.median.length = duração mediana

journal.window.shared.gate.drawer.open.label = por que ainda não?

journal.window.shared.gate.drawer.statement.median.required.seconds = duração mediana das falas: { $observed } s, precisa de { $minimum } s

journal.window.shared.gate.drawer.statement.median.seconds = duração mediana das falas: { $observed } s

journal.window.shared.gate.drawer.statement.median.unavailable = duração mediana das falas: n/d

journal.window.shared.gate.drawer.statement.median.unavailable.required.seconds = duração mediana das falas: n/d, precisa de { $minimum } s

journal.window.shared.gate.drawer.statements.observed.and.required.count = { $quantity ->
        [one] { $observed } fala mais longa até agora, precisa de { $minimum_quantity ->
            [one] { $minimum }
            [many] { $minimum }
           *[other] { $minimum }
        }
        [many] { $observed } de falas mais longas até agora, precisa de { $minimum_quantity ->
            [one] { $minimum }
            [many] { $minimum }
           *[other] { $minimum }
        }
       *[other] { $observed } falas mais longas até agora, precisa de { $minimum_quantity ->
            [one] { $minimum }
            [many] { $minimum }
           *[other] { $minimum }
        }
    }

journal.window.shared.gate.drawer.statements.observed.count = { $quantity ->
        [one] { $observed } fala mais longa até agora
        [many] { $observed } de falas mais longas até agora
       *[other] { $observed } falas mais longas até agora
    }

journal.window.shared.gate.drawer.threshold = precisa de { $threshold }

journal.window.shared.gate.drawer.window.explanation.pick.longer.statements.when.you.teach = ao ensinar sua voz, escolha falas mais longas.

journal.window.shared.gate.drawer.window.explanation.pick.statements.where.only.you.are = escolha falas em que só você esteja falando.

journal.window.shared.gate.drawer.window.explanation.teach.a.few.more.of.your = ensine mais algumas das suas falas mais longas.

journal.window.shared.gate.drawer.window.explanation.voice.pattern.is.still.too.spread = o padrão de voz ainda está muito disperso

journal.window.shared.gate.drawer.window.explanation.you.ve.taught.enough.to.save = você já ensinou o bastante para salvar sua voz.

journal.window.shared.import.item.dated.label = { $label } · { $date }

journal.window.shared.entity.type.person = pessoa

journal.window.shared.entity.type.company = organização

journal.window.shared.entity.type.project = projeto

journal.window.shared.entity.type.tool = ferramenta

journal.window.shared.entity.type.place = lugar

journal.window.shared.entity.type.other = outro

journal.window.shared.import.item.kind.conversation = conversa

journal.window.shared.import.item.kind.document = documento

journal.window.shared.import.item.kind.message = mensagem

journal.window.shared.import.item.kind.messages = mensagens

journal.window.shared.import.item.kind.note = nota

journal.window.shared.import.item.kind.photo = foto

journal.window.shared.import.item.kind.screenshot = captura de tela

journal.window.shared.import.item.kind.social = redes sociais

journal.window.shared.import.item.kind.transcript = transcrição

journal.window.shared.import.item.label = { $kind } · { $source }

journal.window.shared.import.item.source.apple.journal = Diário da Apple

journal.window.shared.import.item.source.apple.notes = Notas

journal.window.shared.import.item.source.chatgpt = ChatGPT

journal.window.shared.import.item.source.claude = Claude

journal.window.shared.import.item.source.day.one = Day One

journal.window.shared.import.item.source.daylio = Daylio

journal.window.shared.import.item.source.email = e-mail

journal.window.shared.import.item.source.evernote = Evernote

journal.window.shared.import.item.source.facebook = Facebook

journal.window.shared.import.item.source.gemini = Gemini

journal.window.shared.import.item.source.google.keep = Google Keep

journal.window.shared.import.item.source.imported = arquivo importado

journal.window.shared.import.item.source.linkedin = LinkedIn

journal.window.shared.import.item.source.mem = Mem

journal.window.shared.import.item.source.obsidian = Obsidian

journal.window.shared.import.item.source.old.blogs = blogs antigos

journal.window.shared.import.item.source.pdf = PDF

journal.window.shared.import.item.text.unavailable = nenhum texto disponível

journal.window.shared.list.next = { $items }, { $next }

journal.window.shared.list.and = { $leading } e { $last }

journal.window.shared.mount.workspace.button.label.try.again = tentar novamente

journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section = não foi possível carregar esta seção

journal.window.shared.move.opening.view = abrindo a tela “{ $view }”…

journal.window.shared.move.opening.place = abrindo { $place }…

journal.window.shared.move.failed.view = não foi possível abrir a tela “{ $view }”

journal.window.shared.move.failed.place = não foi possível abrir { $place }

journal.window.shared.move.reload.question = seu diário foi atualizado, então abrir isto recarrega a página. tudo o que não estiver salvo aqui será perdido. abrir mesmo assim?

journal.window.shared.move.reload.action = abrir

journal.window.shared.change.not.saved = isso não foi concluído. faça de novo quando seu diário estiver conectado.

journal.window.shared.question.visible.text.cancel = cancelar

journal.window.shared.question.visible.text.name = nome

journal.window.shared.report.error.journal.version = diário{ $slot1 }{ $version }

journal.window.shared.report.error.status.text.your.versions = suas versões

journal.window.shared.report.error.window.explanation.nothing.leaves.this.journal.until.you = nada sai deste diário até você enviar o formulário no site de suporte.

journal.window.shared.shell.boot.accessible.name.about = sobre

journal.window.shared.shell.boot.accessible.name.connecting = conectando

journal.window.shared.shell.boot.button.label.try.again = tentar novamente

journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section = não foi possível carregar esta seção

journal.window.shared.shell.boot.tooltip.connecting = conectando

journal.window.shared.shell.boot.visible.text.more = mais

journal.window.shared.shell.boot.visible.text.reload.to.try.again = recarregue para tentar novamente.

journal.window.shared.shell.boot.window.explanation.no.system.messages.this.session = nenhuma mensagem do sistema nesta sessão.

journal.window.shared.shell.boot.window.explanation.sending.reports.is.off = o envio de relatórios está desativado.

journal.window.shared.status.pane.accessible.label.browser.notifications.enabled = notificações do navegador ativadas

journal.window.shared.status.pane.accessible.label.enable.browser.notifications = ativar notificações do navegador

journal.window.shared.status.pane.accessible.label.notifications.blocked.update.in.browser.settings = notificações bloqueadas. altere nas configurações do navegador

journal.window.shared.status.pane.age.elapsed.day = { $quantity ->
        [one] há { $count } dia
        [many] há { $count } de dias
       *[other] há { $count } dias
    }

journal.window.shared.status.pane.age.elapsed.hour = { $quantity ->
        [one] há { $count } hora
        [many] há { $count } de horas
       *[other] há { $count } horas
    }

journal.window.shared.status.pane.age.elapsed.minute = { $quantity ->
        [one] há { $count } minuto
        [many] há { $count } de minutos
       *[other] há { $count } minutos
    }

journal.window.shared.status.pane.age.elapsed.month = { $quantity ->
        [one] há { $count } mês
        [many] há { $count } de meses
       *[other] há { $count } meses
    }

journal.window.shared.status.pane.age.elapsed.second = { $quantity ->
        [one] há { $count } segundo
        [many] há { $count } de segundos
       *[other] há { $count } segundos
    }

journal.window.shared.status.pane.age.elapsed.week = { $quantity ->
        [one] há { $count } semana
        [many] há { $count } de semanas
       *[other] há { $count } semanas
    }

journal.window.shared.status.pane.automatic.decline = não quero

journal.window.shared.status.pane.automatic.enable = ativar

journal.window.shared.status.pane.automatic.held = as atualizações estão retidas

journal.window.shared.status.pane.automatic.installs = instala automaticamente

journal.window.shared.status.pane.automatic.paused = as atualizações automáticas pararam depois de duas tentativas que não deram certo.

journal.window.shared.status.pane.automatic.retry = tentar novamente

journal.window.shared.status.pane.automatic.updates = atualiza automaticamente

journal.window.shared.status.pane.capture.device.attention = { $device } precisa de atenção

journal.window.shared.status.pane.capture.last.reached.day = o que ele adiciona não chega ao seu diário desde { $since_day }.

journal.window.shared.status.pane.capture.more.need.attention = { $quantity ->
        [one] e mais { $count } precisa de atenção
        [many] e mais { $count } precisam de atenção
       *[other] e mais { $count } precisam de atenção
    }

journal.window.shared.status.pane.capture.rejected.upload.count = { $quantity ->
        [one] { $count } envio recusado.
        [many] { $count } de envios recusados.
       *[other] { $count } envios recusados.
    }

journal.window.shared.status.pane.connected.elapsed.day = { $quantity ->
        [one] conectado há { $count } dia
        [many] conectado há { $count } de dias
       *[other] conectado há { $count } dias
    }

journal.window.shared.status.pane.connected.elapsed.hour = { $quantity ->
        [one] conectado há { $count } hora
        [many] conectado há { $count } de horas
       *[other] conectado há { $count } horas
    }

journal.window.shared.status.pane.connected.elapsed.minute = { $quantity ->
        [one] conectado há { $count } minuto
        [many] conectado há { $count } de minutos
       *[other] conectado há { $count } minutos
    }

journal.window.shared.status.pane.connected.elapsed.month = { $quantity ->
        [one] conectado há { $count } mês
        [many] conectado há { $count } de meses
       *[other] conectado há { $count } meses
    }

journal.window.shared.status.pane.connected.elapsed.second = { $quantity ->
        [one] conectado há { $count } segundo
        [many] conectado há { $count } de segundos
       *[other] conectado há { $count } segundos
    }

journal.window.shared.status.pane.connected.elapsed.week = { $quantity ->
        [one] conectado há { $count } semana
        [many] conectado há { $count } de semanas
       *[other] conectado há { $count } semanas
    }

journal.window.shared.status.pane.connection.just.now = conectado agora há pouco

journal.window.shared.status.pane.post.failed = não foi possível concluir essa ação. tente novamente.

journal.window.shared.status.pane.rejected.elapsed.day = { $quantity ->
        [one] última recusa há { $count } dia
        [many] última recusa há { $count } de dias
       *[other] última recusa há { $count } dias
    }

journal.window.shared.status.pane.rejected.elapsed.hour = { $quantity ->
        [one] última recusa há { $count } hora
        [many] última recusa há { $count } de horas
       *[other] última recusa há { $count } horas
    }

journal.window.shared.status.pane.rejected.elapsed.minute = { $quantity ->
        [one] última recusa há { $count } minuto
        [many] última recusa há { $count } de minutos
       *[other] última recusa há { $count } minutos
    }

journal.window.shared.status.pane.rejected.elapsed.month = { $quantity ->
        [one] última recusa há { $count } mês
        [many] última recusa há { $count } de meses
       *[other] última recusa há { $count } meses
    }

journal.window.shared.status.pane.rejected.elapsed.second = { $quantity ->
        [one] última recusa há { $count } segundo
        [many] última recusa há { $count } de segundos
       *[other] última recusa há { $count } segundos
    }

journal.window.shared.status.pane.rejected.elapsed.week = { $quantity ->
        [one] última recusa há { $count } semana
        [many] última recusa há { $count } de semanas
       *[other] última recusa há { $count } semanas
    }

journal.window.shared.status.pane.security.device.update.generic = o app solstone em { $device_name } está sem uma correção de segurança.

journal.window.shared.status.pane.security.device.update.version = o app solstone em { $device_name } está sem uma correção de segurança (atualize para { $fixed_version }).

journal.window.shared.status.pane.security.journal.update.generic = seu diário está sem uma correção de segurança.

journal.window.shared.status.pane.security.journal.update.version = seu diário está sem uma correção de segurança (atualize para { $fixed_version }).

journal.window.shared.status.pane.security.restart = reiniciar seu diário

journal.window.shared.status.pane.security.unnamed.device.update.generic = o app solstone em um dos seus dispositivos está sem uma correção de segurança.

journal.window.shared.status.pane.security.unnamed.device.update.version = o app solstone em um dos seus dispositivos está sem uma correção de segurança (atualize para { $fixed_version }).

journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your = um dispositivo não está conseguindo conectar ao seu diário.

journal.window.shared.status.pane.status.text.a.device.needs.attention = um dispositivo precisa de atenção

journal.window.shared.status.pane.status.text.update.or.restart.it.on.that = atualize ou reinicie nesse dispositivo; depois, um envio válido resolve este aviso.

journal.window.shared.status.pane.tooltip.browser.notifications.enabled = notificações do navegador ativadas

journal.window.shared.status.pane.tooltip.enable.browser.notifications = ativar notificações do navegador

journal.window.shared.status.pane.tooltip.notifications.blocked.update.in.browser.settings = notificações bloqueadas. altere nas configurações do navegador

journal.window.shared.status.pane.update.just.now = atualizado agora há pouco

journal.window.shared.status.pane.updated.elapsed.day = { $quantity ->
        [one] atualizado há { $count } dia
        [many] atualizado há { $count } de dias
       *[other] atualizado há { $count } dias
    }

journal.window.shared.status.pane.updated.elapsed.hour = { $quantity ->
        [one] atualizado há { $count } hora
        [many] atualizado há { $count } de horas
       *[other] atualizado há { $count } horas
    }

journal.window.shared.status.pane.updated.elapsed.minute = { $quantity ->
        [one] atualizado há { $count } minuto
        [many] atualizado há { $count } de minutos
       *[other] atualizado há { $count } minutos
    }

journal.window.shared.status.pane.updated.elapsed.month = { $quantity ->
        [one] atualizado há { $count } mês
        [many] atualizado há { $count } de meses
       *[other] atualizado há { $count } meses
    }

journal.window.shared.status.pane.updated.elapsed.second = { $quantity ->
        [one] atualizado há { $count } segundo
        [many] atualizado há { $count } de segundos
       *[other] atualizado há { $count } segundos
    }

journal.window.shared.status.pane.updated.elapsed.week = { $quantity ->
        [one] atualizado há { $count } semana
        [many] atualizado há { $count } de semanas
       *[other] atualizado há { $count } semanas
    }

journal.window.shared.status.pane.version.current.up.to.date = v{ $current_version } · atualizado

journal.window.shared.status.pane.version.package.repository.link = instalado a partir de um pacote. para receber atualizações pelo atualizador do seu sistema, adicione o repositório solstone: { $repository_link }

journal.window.shared.status.pane.version.unknown.up.to.date = versão desconhecida · atualizado

journal.window.shared.status.pane.version.update.available = v{ $current_version } · { $notice_start }atualização disponível (v{ $available_version }){ $notice_end }

journal.window.shared.status.pane.version.update.installed = v{ $current_version } · a v{ $installed_version } está instalada e passa a valer na próxima vez que seu diário iniciar

journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart = uma atualização de segurança está instalada. reinicie seu diário para concluí-la.

journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates = não foi possível buscar atualizações de segurança.

journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now = o estado dos dispositivos está indisponível agora.

journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal = os dispositivos estão adicionando ao seu diário

journal.window.shared.status.pane.visible.text.hide.details = ocultar detalhes

journal.window.shared.status.pane.visible.text.just.now = agora há pouco

journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone = nenhum dispositivo está executando o app solstone ainda. configure um para começar seu diário.

journal.window.shared.status.pane.visible.text.no.messages.yet = nenhuma mensagem ainda

journal.window.shared.status.pane.visible.text.no.notifications.held.back = nenhuma notificação retida

journal.window.shared.status.pane.visible.text.no.notifications.yet = nenhuma notificação ainda

journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new = nada retido, nada novo

journal.window.shared.status.pane.visible.text.show.details = mostrar detalhes

journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages = solstone.app/install#linux-packages

journal.window.shared.status.pane.visible.text.under.a.minute = menos de um minuto

journal.window.shared.status.pane.visible.text.unknown = desconhecido

journal.window.shared.status.pane.visible.text.view.device.health = ver estado dos dispositivos →

journal.window.shared.status.pane.visible.text.view.device.status = ver estado dos dispositivos →

journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to = um dispositivo não adicionou nada ao seu diário recentemente.

journal.window.shared.status.pane.window.explanation.a.device.needs.attention = um dispositivo precisa de atenção

journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come = instalado a partir de um pacote. as atualizações vêm pelo atualizador do seu sistema.

journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn = instala quando a conexão não é limitada

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and = uma vez por dia, seu diário e o app solstone buscam uma versão nova e a instalam em segundo plano. seu diário nunca reinicia sozinho.

journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks = uma vez por dia, seu diário busca uma versão nova e a instala em segundo plano. ele nunca reinicia sozinho.

journal.window.shared.status.pane.window.explanation.update.your.journal.automatically = atualizar seu diário automaticamente?

journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching = o que ele adiciona não está chegando ao seu diário.

journal.window.shared.websocket.label.a.device.hasn.t.added.recently = um dispositivo não adicionou nada recentemente

journal.window.shared.websocket.label.a.device.needs.attention = um dispositivo precisa de atenção

journal.window.shared.websocket.label.attention = atenção

journal.window.shared.websocket.label.can.t.confirm = não é possível confirmar

journal.window.shared.websocket.label.connecting = conectando

journal.window.shared.websocket.label.disconnected = desconectado

journal.window.shared.websocket.label.going.in = entrando

journal.window.shared.websocket.label.no.devices.connected = nenhum dispositivo conectado

journal.window.shared.websocket.label.reconnect.now = Reconectar agora

journal.window.shared.websocket.label.show.details = Mostrar detalhes

journal.window.shared.websocket.message.last.reconnect.attempt.failed = a última tentativa de reconexão falhou.

journal.window.shared.websocket.message.live.updates.connected = atualizações ao vivo conectadas

journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed = reconectando. alguns recursos podem atrasar

journal.window.shared.websocket.modal.action.try.now = tentar agora

journal.window.shared.websocket.modal.action.trying = tentando…

journal.window.shared.websocket.modal.helper.long = ainda tentando. verifique se seu diário está em execução e se sua rede está ativa.

journal.window.shared.websocket.modal.offline.helper = vai tentar novamente de forma automática quando você voltar a ficar online.

journal.window.shared.websocket.modal.offline.status = este dispositivo está offline

journal.window.shared.websocket.modal.sr.lost = conexão perdida. reconectando ao seu diário.

journal.window.shared.websocket.modal.sr.offline = este dispositivo está offline. vai tentar novamente quando você voltar a ficar online.

journal.window.shared.websocket.modal.sr.reconnected = reconectado ao seu diário.

journal.window.shared.websocket.modal.sr.still.trying = ainda tentando reconectar ao seu diário.

journal.window.shared.websocket.modal.status.trying = tentando agora · tentativa { $attempt }

journal.window.shared.websocket.modal.status.waiting = { $quantity ->
        [one] nova tentativa em { $seconds } s · { $attempts } tentativa até agora
        [many] nova tentativa em { $seconds } s · { $attempts } de tentativas até agora
       *[other] nova tentativa em { $seconds } s · { $attempts } tentativas até agora
    }

journal.window.shared.websocket.modal.title = reconectando ao seu diário

journal.window.shared.websocket.reconnect.failed.history = a última tentativa de reconexão falhou. tentativas recentes: { $attempt_times }

journal.window.shared.websocket.reconnect.failed.no.history = a última tentativa de reconexão falhou. nenhuma tentativa de reconexão registrada ainda.

journal.window.shared.websocket.title.connection.lost = conexão perdida

journal.window.shared.websocket.title.reconnected = reconectado

journal.window.year.copy.days.days = dias

journal.window.year.copy.days.lede.location = cada quadrado é um dia, colorido pelo número de registros de localização que ele tem.

journal.window.year.copy.days.lede.activities = cada quadrado é um dia, colorido pelo número de atividades que ele tem.

journal.window.year.copy.days.lede.experiences = cada quadrado é um dia, colorido pelo número de vivências que ele tem.

journal.window.year.copy.empty.action.see.your.sources = ver suas fontes

journal.window.year.copy.empty.detail.once.your.journal.has.activities.places = quando seu diário tiver atividades, lugares ou nomes de um dia, o ano dele aparece aqui.

journal.window.year.copy.empty.nothing.here.yet = nada aqui ainda.

journal.window.year.copy.error.this.didn.t.load = isto não carregou.

journal.window.year.copy.find.find.a.place.or.a.name = buscar um lugar ou um nome

journal.window.year.copy.layer.label.what.to.count = o que contar

journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal = os nomes não estão listados: seu diário não conseguiu verificar quais deixar de fora.

journal.window.year.copy.other.names.other.names = outros nomes

journal.window.year.copy.peek.hint.choose.a.row.or.a.week = escolha uma linha, ou uma semana nela, para ver os dias.

journal.window.year.copy.places.places = lugares no seu mapa

journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place = os lugares não estão listados: não foi possível ler os nomes de lugares que vêm com seu diário.

journal.window.year.copy.retry.try.again = tentar novamente

journal.window.year.copy.step.label.other.years = outros anos

journal.window.year.copy.switch.label.how.to.see.this.year = como ver este ano

journal.window.year.copy.threads.lede.each.row.is.a.place.or = cada linha é um lugar ou um nome que seu diário encontrou, com os que têm mais dias primeiro. cada barra é uma semana, colorida por quantos dias dela têm esse lugar ou nome.

journal.window.year.copy.threads.threads = fios

journal.window.year.copy.title.year = ano

journal.window.year.copy.week.after.the.later.week.with.days.on = a semana posterior com dias nesta linha

journal.window.year.copy.week.before.the.earlier.week.with.days.on = a semana anterior com dias nesta linha

journal.window.year.days.empty = nada deste tipo em { $year }.

journal.window.year.days.scroll.earlier = role para a esquerda para ver meses anteriores

journal.window.year.months.label.apr = abr

journal.window.year.months.label.aug = ago

journal.window.year.months.label.dec = dez

journal.window.year.months.label.feb = fev

journal.window.year.months.label.jan = jan

journal.window.year.months.label.jul = jul

journal.window.year.months.label.jun = jun

journal.window.year.months.label.mar = mar

journal.window.year.months.label.may = mai

journal.window.year.months.label.nov = nov

journal.window.year.months.label.oct = out

journal.window.year.months.label.sep = set

journal.window.year.source.or.date.unit.label.activities = atividades

journal.window.year.source.or.date.unit.label.activity = atividade

journal.window.year.source.or.date.unit.label.experience = vivência

journal.window.year.source.or.date.unit.label.experiences = vivências

journal.window.year.source.or.date.unit.label.location = localização

journal.window.year.source.or.date.unit.label.no.activities = nenhuma atividade

journal.window.year.source.or.date.unit.label.no.experiences = nenhuma vivência

journal.window.year.source.or.date.unit.label.no.location = sem localização

journal.window.year.source.or.date.unit.label.record = item

journal.window.year.source.or.date.unit.label.records = itens

journal.window.year.thread.cell.week.days = { $days_quantity ->
        [one] { $thread_name }, semana de { $week_start }: { $days_count } dia
        [many] { $thread_name }, semana de { $week_start }: { $days_count } de dias
       *[other] { $thread_name }, semana de { $week_start }: { $days_count } dias
    }

journal.window.year.thread.days.in.year = { $days_quantity ->
        [one] { $days_count } dia em { $year }, { $first_day }.
        [many] { $days_count } de dias em { $year }, de { $first_day } a { $last_day }, ao longo de { $weeks_quantity ->
            [one] { $weeks_count } semana.
            [many] { $weeks_count } de semanas.
           *[other] { $weeks_count } semanas.
        }
       *[other] { $days_count } dias em { $year }, de { $first_day } a { $last_day }, ao longo de { $weeks_quantity ->
            [one] { $weeks_count } semana.
            [many] { $weeks_count } de semanas.
           *[other] { $weeks_count } semanas.
        }
    }

journal.window.year.thread.empty = nenhum lugar ou nome em { $year }.

journal.window.year.thread.find.empty = nada em { $year } tem esse nome.

journal.window.year.thread.group.name.count = { $total_quantity ->
        [one] { $total_count } nome
        [many] { $total_count } de nomes
       *[other] { $total_count } nomes
    }

journal.window.year.thread.group.place.count = { $total_quantity ->
        [one] { $total_count } lugar
        [many] { $total_count } de lugares
       *[other] { $total_count } lugares
    }

journal.window.year.thread.jump.to.first.day = começar em { $first_day }

journal.window.year.thread.list.empty = nada listado para { $year }.

journal.window.year.thread.week.day.links = { $days_quantity ->
        [one] { $days_count } dia desta semana: { $day_links }
        [many] { $days_count } de dias desta semana: { $day_links }
       *[other] { $days_count } dias desta semana: { $day_links }
    }

journal.window.year.thread.week.range = semana de { $start_day } a { $end_day }

journal.window.year.threads.show.more = mostrar mais (restantes: { $remaining })

journal.window.year.type.labels.organization.organizations = organizações

journal.window.year.type.labels.person.people = pessoas

journal.window.year.type.labels.place.named.places = lugares que aparecem no seu diário

journal.window.year.type.labels.project.projects = projetos

journal.window.year.type.labels.tool.tools = ferramentas

journal.window.year.view.empty = nada para mostrar aqui em { $year }.

journal.window.year.year.invalid = não foi possível usar esse ano.

journal.window.year.year.invalid.detail = Ano inválido, esperado YYYY

journal.setup.recovery.unfinished.storage = a restauração não terminou. digite sua chave de recuperação e as duas credenciais de armazenamento para continuar.

journal.window.year.thread.group.came.up.once = aparecem em um único dia

journal.window.year.thread.group.seen.once = visto uma vez

journal.window.facets.activities.place.device.then = { $device_name } naquele momento: { $place }

journal.window.facets.experiences.hide.activities.link = { $quantity ->
    [one] ver a atividade
    [many] ver as atividades
   *[other] ver as atividades
    }

journal.window.facets.experiences.hide.activities.none = esta vivência está oculta.

journal.window.facets.experiences.hide.activities.shown = { $quantity ->
    [one] esta vivência está oculta. { $count } atividade nela ainda aparece na busca e para agentes conectados. você também pode ocultá-la.
    [many] esta vivência está oculta. { $count } de atividades nela ainda aparecem na busca e para agentes conectados. você também pode ocultá-las.
   *[other] esta vivência está oculta. { $count } atividades nela ainda aparecem na busca e para agentes conectados. você também pode ocultá-las.
    }

journal.window.facets.experiences.people.row.counts.both = { $sent_quantity ->
    [one] { $sent } compartilhada · { $got_quantity ->
        [one] { $got } dessa pessoa
        [many] { $got } dessa pessoa
       *[other] { $got } dessa pessoa
    }
    [many] { $sent } compartilhadas · { $got_quantity ->
        [one] { $got } dessa pessoa
        [many] { $got } dessa pessoa
       *[other] { $got } dessa pessoa
    }
   *[other] { $sent } compartilhadas · { $got_quantity ->
        [one] { $got } dessa pessoa
        [many] { $got } dessa pessoa
       *[other] { $got } dessa pessoa
    }
    }

journal.window.facets.experiences.people.row.counts.members = { $people_quantity ->
    [one] { $people } pessoa · { $sent_quantity ->
        [one] { $sent } compartilhada
        [many] { $sent } compartilhadas
       *[other] { $sent } compartilhadas
    }
    [many] { $people } de pessoas · { $sent_quantity ->
        [one] { $sent } compartilhada
        [many] { $sent } compartilhadas
       *[other] { $sent } compartilhadas
    }
   *[other] { $people } pessoas · { $sent_quantity ->
        [one] { $sent } compartilhada
        [many] { $sent } compartilhadas
       *[other] { $sent } compartilhadas
    }
    }

journal.window.facets.experiences.story.none = não há relato aqui.

journal.window.facets.experiences.story.waiting = seu diário ainda não escreveu este relato.

journal.window.shared.day.grid.range.first = o intervalo começa { $start_day }. escolha o último dia.

journal.window.shared.day.grid.range.last = termina o intervalo iniciado { $start_day }

journal.window.shared.day.grid.range.shown = mostrando de { $first_day } a { $last_day }

journal.window.shared.diagnostic.console.context = contexto

journal.window.shared.diagnostic.console.reference = referência

journal.window.shared.diagnostic.console.time = horário

journal.window.shared.gate.drawer.not.measured = n/d

journal.window.shared.gate.drawer.seconds = { $seconds } s

journal.window.shared.gate.drawer.statements = falas

journal.window.shared.status.pane.visible.text.update.status.unknown = não dá para saber se há atualização

journal.window.facets.curation.ambiguity.apply = salvar

journal.window.facets.curation.ambiguity.no = não

journal.window.facets.curation.ambiguity.origins = onde apareceram

journal.window.facets.curation.ambiguity.origins.one = onde este nome apareceu

journal.window.facets.curation.ambiguity.same = "{ $ambiguous_name }" é a mesma coisa que { $candidate_name }?

journal.window.facets.curation.ambiguity.same.person = "{ $ambiguous_name }" é a mesma pessoa que { $candidate_name }?

journal.window.facets.curation.ambiguity.unticked = se você marcar alguns, os outros ficam aqui para depois.

journal.window.facets.curation.ambiguity.which.names = quais destes são { $candidate_name }?

journal.window.facets.curation.ambiguity.which.ticked = qual corresponde aos nomes que você marcar?

journal.window.facets.curation.ambiguity.yes = sim

journal.window.facets.curation.review.lead = as sugestões mais fortes do seu diário aparecem primeiro. as outras podem esperar, e nada deixa de funcionar se você nunca responder a elas.

journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many = seu diário não conseguiu verificar seus backups agora há pouco, então isto os deixa como estão. para remover estes itens dos seus backups também, espere e apague depois.

journal.window.facets.activities.media.fit = ajustar à janela
journal.window.facets.curation.answered.choice = você escolheu: { $choice }
journal.window.facets.curation.answered.merged = mesclado em { $name }.
journal.window.shared.app.timeout.stalled = a resposta começou e depois nada mais chegou por { $seconds } segundos.
journal.window.shared.app.timeout.waiting = nenhuma resposta chegou em { $seconds } segundos.
journal.window.shared.app.window.explanation.checking.the.trash.for.originals = verificando se há originais na lixeira…
journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for = não foi possível verificar se há originais na lixeira, então você ainda não pode apagar isto.
journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes = a remoção nos seus backups também inclui cópias dos originais danificados de antes de irem para a lixeira. essas cópias podem incluir a última cópia boa.
journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash = os originais danificados permanecem na lixeira até a data em que serão apagados. depois que o segmento deles for apagado, você não poderá recuperá-los.

journal.window.facets.curation.ambiguity.waiting = { $waiting_quantity ->
        [one] estes nomes são as correspondências mais próximas. mais { $waiting } vem a seguir.
        [many] estes nomes são as correspondências mais próximas. mais { $waiting } vêm a seguir.
        *[other] estes nomes são as correspondências mais próximas. mais { $waiting } vêm a seguir.
    }

journal.window.facets.experiences.edit.save.changed = esta vivência mudou enquanto você editava, então suas alterações não foram salvas. o que você escreveu continua aqui. copie o que quiser manter, depois cancele e edite de novo.

journal.window.facets.experiences.review.headings = { $quantity ->
        [one] { $count } título de atividade
        [many] { $count } de títulos de atividade
        *[other] { $count } títulos de atividade
    }

journal.window.facets.experiences.review.summary = o resumo

journal.window.facets.experiences.review.title = o título

journal.window.facets.experiences.shared.state.review.sent = uma versão anterior do seu diário talvez já tenha enviado parte disto para { $name }.

journal.window.facets.experiences.sheet.named.fix.photo = para deixar o nome fora da descrição de uma foto, deixe essa foto de fora.

journal.window.facets.experiences.sheet.photo.text = cada foto vai com a descrição ao lado. se seu diário mudar uma descrição depois, a foto vai sem ela até você salvar aqui de novo.

journal.window.facets.experiences.sheet.review.headings = o título de uma atividade vai para { $name } quando você salva. para mudá-lo primeiro, edite o título da atividade. para deixá-lo de fora, deixe a atividade de fora.

journal.window.facets.experiences.sheet.review.words = estas palavras vão para { $name } quando você salva. para mudá-las primeiro, edite a vivência.

journal.window.facets.experiences.where.photo = a descrição de uma foto

journal.window.shared.date.format.source.agent = seu agente

journal.window.shared.date.format.source.computer = seu computador

journal.window.shared.date.format.source.device = seu dispositivo

journal.window.shared.date.format.source.ipad = seu ipad

journal.window.shared.date.format.source.iphone = seu iphone

journal.window.shared.date.format.source.mac = seu mac

journal.window.shared.date.format.source.named = { $source } ({ $name })

journal.window.shared.date.format.source.obsidian.notes = notas do Obsidian

journal.window.shared.date.format.source.tablet = seu tablet

journal.window.shared.date.format.source.with.kind = { $source } · { $kind }

journal.window.activity.type.meeting = reunião

journal.window.activity.type.coding = programação

journal.window.activity.type.browsing = navegação

journal.window.activity.type.email = e-mail

journal.window.activity.type.messaging = mensagens

journal.window.activity.type.ai.conversation = conversa com IA

journal.window.activity.type.writing = escrita

journal.window.activity.type.reading = leitura

journal.window.activity.type.video = vídeo

journal.window.activity.type.media = mídia

journal.window.activity.type.gaming = jogos

journal.window.activity.type.social = redes sociais

journal.window.activity.type.planning = planejamento

journal.window.activity.type.productivity = produtividade

journal.window.activity.type.terminal = terminal

journal.window.activity.type.design = design

journal.window.activity.type.music = música

journal.window.activity.type.idle = inativo

journal.window.activity.type.workout = treino

journal.window.activity.type.sleep = sono

journal.window.activity.type.mindfulness = atenção plena

journal.window.activity.type.nap = cochilo

journal.window.facets.activities.journal.now = o diário agora diz: { $text }

journal.window.facets.activities.left.words = o que você digitou

journal.window.facets.activities.linked.day = ver o dia

journal.window.facets.activities.linked.missing = não foi possível encontrar esta atividade neste dia. ela pode ter mudado.

journal.window.facets.activities.linked.reason.facet = ela está em { $facet }, não na faceta que você está vendo

journal.window.facets.activities.linked.reason.muted = ela está em { $facet }, uma faceta que você pausou

journal.window.facets.activities.look.empty = nada mais foi escrito sobre esta atividade.

journal.window.facets.curation.gone = isto já foi respondido ou não é mais sugerido.

journal.window.facets.curation.gone.typed = o que você tinha digitado aqui: { $text }

journal.window.facets.curation.look.person = sobre { $person_name }

journal.window.facets.experiences.error.share.changed.review = este compartilhamento mudou. abra o menu de compartilhamento de novo para revisá-lo.

journal.window.facets.experiences.error.share.updated.page = seu diário foi atualizado. recarregue a página e escolha o que você quer compartilhar.

journal.window.facets.experiences.shared.state.review.body.more = parte desta vivência está aguardando: { $parts }. nada mais desta parte vai para { $name } até você revisar.

journal.window.facets.experiences.shared.state.review.deleted = parte desta vivência pode ter vindo de algo que foi excluído: { $parts }. agora seu diário deixa isso de fora do que { $name } recebe, até reescrever a vivência sem o que foi excluído ou até você revisar isto.

journal.window.facets.experiences.shared.state.review.deleted.unsent = parte desta vivência pode ter vindo de algo que foi excluído: { $parts }. a cópia que { $name } tem ainda pode incluir isso, até que seu diário possa enviar de novo.

journal.window.facets.experiences.sheet.changed.meanwhile = esta vivência mudou enquanto você associava alguém. tudo o que for novo ou reescrito começa desmarcado. o título e o resumo sempre vão, então leia-os de novo.

journal.window.facets.experiences.sheet.deleted.heading = pode ter vindo do que foi excluído

journal.window.facets.experiences.sheet.deleted.title = o título sempre vai para { $name } quando você salva. para não enviar este, edite o título da vivência primeiro ou feche sem salvar.

journal.window.facets.experiences.sheet.deleted.why = algo que deu origem a esta vivência foi excluído.

journal.window.facets.experiences.sheet.scope.deleted = o título pode ter vindo de algo que foi excluído.

journal.window.shared.change.page.over = isso não foi enviado e esta página não pode mais salvar. copie tudo o que você quer manter e abra a página de novo.

journal.window.shared.leave.action = sair

journal.window.shared.leave.page.question = abrir isto recarrega a página, e o que você não terminou se perde. abrir mesmo assim?

journal.window.shared.leave.question = se você sair agora, o que você não terminou se perde. sair mesmo assim?

journal.window.shared.look.person.empty = seu diário não tem detalhes sobre { $person_name }, ou esse nome foi mesclado ou excluído.

journal.window.shared.return.label = voltar para { $view }

journal.window.shared.return.position = { $position } de { $total }

journal.window.shared.typed.discard = descartar o que você digitou

journal.window.shared.typed.unsaved = você digitou isto aqui, e não foi salvo: { $text }
