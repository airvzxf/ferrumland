command-help-template = { $usage } { $description }
command-adminify-desc = Otorga temporalmente a un jugador el rol de administrador restringido o elimina el actual (si aún no se ha otorgado)
command-spawned-airship = Ha generado un dirigible
command-airship-desc = Genera un dirigible
command-alias-desc = Cambia tu alias
command-help-list =
    { $client-commands }
    { $server-commands }

    Además, puedes utilizar los siguientes atajos
    { $additional-shortcuts }
command-area_add-desc = Añade una nueva área de construcción
command-area_remove-desc = Elimina el área de construcción especificada
command-body-desc = Cambia tu cuerpo a una especie diferente
command-campfire-desc = Crea una hoguera
command-debug_column-desc = Imprime información de depuración sobre una columna
command-disconnect_all_players-desc = Desconecta a todos los jugadores del servidor
command-dropall-desc = Deja caer todos tus objetos al suelo
command-dummy-desc = Genera un muñeco de entrenamiento
command-explosion-desc = Explota el suelo a tu alrededor
command-faction-desc = Envía mensajes a tu facción
command-group-desc = Envía mensajes a tu grupo
command-join_faction-desc = Unirse/abandonar la facción especificada
command-kit-desc = Coloca un conjunto de objetos en tu inventario.
command-area_list-desc = Lista todas las áreas de construcción
command-aura-desc = Crea un aura
command-set_body_type-not_found =
    Ese no es un tipo de cuerpo válido.
    Prueba uno de estos:
    { $options }
command-set_body_type-no_body = No se pudo establecer el tipo de cuerpo ya que el objetivo no tiene un cuerpo.
command-set_body_type-not_character = Solo puede establecer permanentemente un tipo de cuerpo si el objetivo es un jugador conectado como personaje.
command-buff-desc = Aplica un potenciador al jugador
command-build-desc = Activa y desactiva el modo de construcción
command-ban-desc = Bloquea a un jugador con un determinado nombre de usuario, por un periodo determinado (si se proporciona). Indique "true for overwrite" para modificar un bloqueo existente.
command-ban-ip-desc = Bloquea a un determinado jugador, por un periodo de tiempo determinado (si es provisto). A diferencia de un bloqueo normal, este también bloquea la dirección IP asociada con este usuario. Indique "true for overwrite" para modificar un bloqueo existente.
command-battlemode-desc =
    Configura tu modo de batalla a:
    + pvp (jugador vs jugador)
    + pve (jugador vs entorno).
    Si se usa sin argumentos, mostrará el modo de batalla actual.
command-clear_persisted_terrain-desc = Limpia terreno cercano que sea persistente
command-create_location-desc = Crea una ubicación en la posición actual
command-death_effect-dest = Añade un efecto al morir en la entidad objetivo
command-debug_ways-desc = Imprime información de depuración sobre las formas de una columna
command-delete_location-desc = Elimina una ubicación
command-destroy_tethers-desc = Destruye todos los lazos conectados a ti
command-dismount-desc = Desmonta si estás montando, o desmonta cualquier cosa que te monte
command-give_item-desc = Te da algunos objetos. Para ejemplos o auto completar, usa Tab.
command-gizmos-desc = Administra las subscripciones gizmo.
command-gizmos_range-desc = Cambia el rango de las suscripciones gizmo.
command-goto-desc = Teletransporta a una posición
command-goto-rand = Teletransporta a una posición aleatoria
command-group_invite-desc = Invita a un jugador a unirse al grupo
command-group_kick-desc = Remueve a un jugador del grupo
command-group_leave-desc = Abandona el grupo actual
command-group_promote-desc = Promueve un jugador a líder de grupo
command-health-desc = Establece tu salud actual
command-into_npc-desc = Te convierte a ti en un NPC. Ten cuidado!
command-jump-desc = Desplaza tu posición actual
command-kick-desc = Expulsa a un jugador con un nombre de usuario indicado
command-kill-desc = Suicidarte
command-kill_npcs-desc = Mata a los NPCs
command-lantern-desc = Cambia la potencia y color de tu linterna
command-light-desc = Crea una entidad con luz
command-lightning-desc = Caída de un rayo en la posición actual
command-location-desc = Teletransportarse a un lugar
command-make_block-desc = Crea un bloque en tu ubicación con un color
command-make_npc-desc =
    Genera una entidad a partir de la configuración cercana.
    Para ver un ejemplo o autocompletar, pulsa Tab.
command-make_sprite-desc = Crea un sprite en tu ubicación; para definir los atributos del sprite, utiliza la sintaxis de Ron para un StructureSprite.
command-make_volume-desc = Crear un volumen (experimental)
command-motd-desc = Ver la descripción del servidor
command-mount-desc = Montar una entidad
command-object-desc = Crear un objeto
command-outcome-desc = Crear un resultado
command-permit_build-desc = Ofrece al jugador un espacio delimitado en el que puede construir
command-players-desc = Lista los jugadores conectados en este momento
command-poise-desc = Establece tu equilibrio actual
command-portal-desc = Crea un portal
command-region-desc = Envía mensajes a todos en tu región del mundo
command-reload_chunks-desc = Vuelve a cargar los fragmentos cargados en el servidor
command-remove_lights-desc = Elimina todas las luces generadas por los jugadores
command-repair_equipment-desc = Repara todos los objetos equipados
command-reset_recipes-desc = Restablece tu libro de recetas
command-respawn-desc = Teletranspórtate a tu punto de ruta
command-revoke_build-desc = Revoca el permiso de construcción de área del jugador
command-revoke_build_all-desc = Revoca todos los permisos de área de construcción del jugador
command-safezone-desc = Crea una zona segura
command-say-desc = Envía mensajes a todos los que estén a un grito de distancia
command-scale-desc = Ajusta el tamaño de tu personaje
command-server_physics-desc = Activar/desactivar las físicas de autoridad del servidor para una cuenta
command-set_motd-desc = Establece la descripción del servidor
command-set-waypoint-desc = Establece tu punto de referencia en tu ubicación actual.
command-ship-desc = Genera una nave
command-site-desc = Teletransportarse a un sitio
command-skill_point-desc = Te das puntos de habilidad para un árbol de habilidades concreto
command-skill_preset-desc = Otorga a tu personaje las habilidades deseadas.
command-spawn-desc = Crear una entidad de prueba
command-spot-desc = Busca y teletranspórtate al lugar más cercano de un tipo determinado.
command-sudo-desc = Ejecuta el comando como si fueras otra entidad
command-tell-desc = Enviar un mensaje a otro jugador
command-tether-desc = Vincula a otra entidad a ti mismo
command-time-desc = Establece la hora del día
command-time_scale-desc = Establecer la escala del tiempo delta
command-tp-desc = Teletransportarse a otra entidad
command-rtsim_chunk-desc = Mostrar información sobre el fragmento actual de rtsim
command-rtsim_info-desc = Mostrar información sobre un NPC de rtsim
command-rtsim_npc-desc = Enumera los NPC de rtsim que cumplen una consulta determinada (p. ej.: simulated,merchant), ordenados por distancia
command-rtsim_purge-desc = Borrar los datos de rtsim en el próximo inicio
command-rtsim_tp-desc = Teletransportarse a un NPC de rtsim
command-unban-desc = Elimina el bloqueo del nombre de usuario indicado. Si hay un bloqueo de IP asociado, también se eliminará.
command-unban-ip-desc = Elimina únicamente el bloqueo de IP asociado a ese nombre de usuario.
command-version-desc = Indica la versión del servidor
command-weather_zone-desc = Crear una zona climática
command-whitelist-desc = Añade o elimina un nombre de usuario a la lista blanca
command-wiring-desc = Crear elemento de cableado
command-world-desc = Envía mensajes a todos los usuarios del servidor
command-wiki-desc = Abre la wiki o busca un tema
command-set_body_type-desc = Selecciona tu tipo de cuerpo, Femenino o Masculino.
command-battlemode_force-desc = Cambia tu estado de combate sin ninguna comprobación
command-experimental-shaders-enabled = Habilitado { $shader }
command-set-build-mode-on-persistent = Se ha activado el modo de construcción. La persistencia experimental del terreno está habilitada. El servidor intentará guardar los cambios, pero no se garantiza que esto funcione.
command-server-no-experimental-terrain-persistence = El servidor se compiló sin la persistencia del terreno habilitada
command-experimental-terrain-persistence-disabled = La persistencia experimental del terreno está desactivada
command-adminify-assign-higher-than-own = No puedes asignar a alguien un rol temporal superior a tu rol permanente.
command-adminify-reassign-to-above = No puedes reasignar el rol de alguien que tenga tu mismo rol o uno superior.
command-adminify-cannot-find-player = ¡No se encuentra la entidad del jugador!
command-adminify-already-has-role = ¡El jugador ya tiene ese rol!
command-adminify-already-has-no-role = ¡El jugador ya no tiene ningún rol!
command-adminify-role-downgraded = El rol del jugador { $player } ha bajado a { $role }
command-adminify-role-upgraded = El rol del jugador { $player } ha subido a { $role }
command-adminify-removed-role = Se ha retirado el rol del jugador { $player }: { $role }
command-ban-added = Se ha añadido a { $player } a la lista de baneos por la siguiente razón: { $reason }
command-ban-already-added = { $player } ya está en la lista de baneos
command-ban-ip-added = Se ha añadido a { $player } a la lista de baneos normal y a la de IP por la siguiente razón: { $reason }
command-ban-ip-queued = Se ha añadido a { $player } a la lista de baneos normal y se ha puesto en cola un baneo de IP por la siguiente razón: { $reason }
command-faction-join = Únete a una facción con /join_faction
command-group-join = Crea primero un grupo
command-group_invite-invited-to-group = Se ha invitado a { $player } al grupo.
command-group_invite-invited-to-your-group = Se ha invitado a { $player } a tu grupo.
command-into_npc-warning = ¡Espero que no estés abusando de esto!
command-kick-higher-role = No puedes expulsar a jugadores con un rol superior al tuyo.
command-respawn-no-waypoint = No hay ningún punto de ruta establecido
command-site-not-found = No se ha encontrado el sitio
command-sudo-higher-role = No puedes usar sudo con jugadores que tengan un rol superior al tuyo.
command-sudo-no-permission-for-non-players = No tienes permiso para usar sudo con entidades que no sean jugadores.
command-time_scale-current = La escala de tiempo actual es { $scale }.
command-time_scale-changed = Escala de tiempo establecida en { $scale }.
command-unban-successful = Se ha retirado el baneo de { $player }.
command-unban-ip-successful = Se ha retirado el baneo de la IP asociada al usuario «{ $player }» (el usuario seguirá baneado)
command-unban-already-unbanned = El baneo de { $player } ya se había retirado.
command-version-current = El servidor ejecuta { $version }
command-whitelist-added = Añadido a la lista blanca: { $username }
command-whitelist-already-added = ¡Ya está en la lista blanca: { $username }!
command-whitelist-removed = Eliminado de la lista blanca: { $username }
command-whitelist-unlisted = No está en la lista blanca: { $username }
command-whitelist-permission-denied = Permiso denegado para eliminar al usuario: { $username }
command-outcome-variant_expected = Se esperaba una variante de resultado
command-outcome-expected_body_arg = Se esperaba un argumento de cuerpo
command-outcome-expected_entity_arg = Se esperaba un argumento de entidad
command-outcome-expected_skill_group_kind = Se esperaba un SkillGroupKind ron válido
command-outcome-expected_frontent_specifier = Se esperaba un especificador de interfaz
command-outcome-expected_integer = Se esperaba un número entero
command-outcome-expected_sprite_kind = Se esperaba un SpriteKind
command-outcome-invalid_outcome = { $outcome } no es un resultado válido
command-death_effect-unknown = Efecto de muerte desconocido: { $effect }.
command-spot-spot_not_found = No se ha encontrado ningún lugar de ese tipo en este mundo.
command-spot-world_feature = Para ejecutar este comando, es necesario habilitar la función `worldgen`.
command-cannot-send-message-hidden = No puedes enviar mensajes como espectador oculto.
command-destroyed-tethers = ¡Todas las ataduras destruidas! Ahora eres libre
command-destroyed-no-tethers = No estás conectado a ninguna atadura
command-dismounted = Has desmontado
command-no-dismount = No estás montando a nadie ni nadie te está montando
command-client-has-no-socketaddr = No se puede obtener la dirección del socket de { $target } (conexión por mpsc)
command-parse-duration-error = No se ha podido interpretar la duración: { $error }
command-waypoint-result = Tu punto de ruta actual está en { $waypoint };
command-waypoint-error = No se ha encontrado tu punto de ruta.
command-player-info-unavailable = No se puede obtener la información del jugador { $target }
command-unimplemented-spawn-special = La creación de entidades especiales no está implementada
command-kit-inventory-unavailable = No se ha podido obtener el inventario
command-inventory-cant-fit-item = El objeto no cabe en el inventario
command-you-dont-exist = No existes, así que no puedes usar este comando
command-entity-has-no-client = El jugador no tiene componente de cliente: { $target }
command-wiki-success = Éxito del comando de Wiki
command-reset_tutorial-desc = Restablecer el tutorial del juego a su estado inicial
command-reset_tutorial-success = Restablecer el estado del tutorial.
command-naga-desc = Cambiar el uso de Naga en el procesamiento inicial del sombreador (no se guarda)
players-list-header =
    { $count ->
        [1]
            { $count } jugador en línea
            { $player_list }
       *[other]
            { $count } jugadores en línea
            { $player_list }
    }
command-clear-desc = Borra todos los mensajes del chat. Afecta a todas las pestañas de chat.
command-experimental_shader-desc = Cambia un sombreador experimental.
command-help-desc = Mostrar información sobre los comandos
command-mute-desc = Silencia los mensajes de chat de un jugador.
command-unmute-desc = Des-silencia une usuarie que se había silenciado con el comando «mute».
command-waypoint-desc = Mostrar la ubicación del punto de ruta actual
command-preprocess-target-error = Se esperaba { $expected_list } después de '@', pero se encontró { $target }
command-preprocess-not-looking-at-valid-target = No se está observando un objetivo válido
command-preprocess-not-selected-valid-target = No se seleccionó un objetivo válido
command-preprocess-not-valid-viewpoint-entity = No se está visualizando desde una entidad de punto de vista válida
command-preprocess-not-riding-valid-entity = No se está montando una entidad válida
command-preprocess-not-valid-rider = No hay une jinete válide
command-preprocess-no-player-entity = No hay entidad de jugadore
command-invalid-command-message =
    No se pudo encontrar un comando llamado { $invalid-command }.
    ¿Quizás te referías a alguno de los siguientes?
    { $most-similar-command }
    { $commands-with-same-prefix }

    Escribe /help para ver una lista de todos los comandos.
command-mute-cannot-mute-self = No puedes silenciarte a ti misme
command-mute-success = Se ha silenciado con éxito a { $player }
command-mute-no-player-found = No se pudo encontrar une jugadore llamade { $player }
command-mute-already-muted = { $player } ya está silenciade
command-mute-no-player-specified = Debes especificar une jugadore
command-unmute-cannot-unmute-self = No puedes des-silenciarte a ti misme
command-unmute-success = Se ha des-silenciado a { $player } con éxito
command-unmute-no-muted-player-found = No se pudo encontrar une jugadore silenciade llamade { $player }
command-unmute-no-player-specified = Debes especificar une jugadore a silenciar
command-shader-backend = Backend de sombreador actual: { $shader-backend }
command-experimental-shaders-list = { $shader-list }
command-experimental-shaders-not-found = No hay sombreadores experimentales
command-experimental-shaders-disabled = Deshabilitado { $shader }
command-experimental-shaders-not-supported = { $shader } no es compatible con esta versión del juego
command-experimental-shaders-not-a-shader = { $shader } no es un sombreador experimental; usa este comando con cualquier argumento para ver una lista completa.
command-experimental-shaders-not-valid = Debes especificar un sombreador experimental válido; para obtener una lista de sombreadores experimentales, utiliza este comando sin ningún argumento.
command-no-permission = No tienes permiso para usar '/{ $command_name }'
command-position-unavailable = No se puede obtener la posición de { $target }
command-player-role-unavailable = No se pueden obtener los roles de administrador para { $target }
command-uid-unavailable = No se puede obtener el UID de { $target }
command-area-not-found = No se pudo encontrar el área llamada «{ $area }»
command-player-not-found = ¡No se encontró le jugadore '{ $player }'!
command-player-uuid-not-found = ¡No se encontró le jugadore con el UUID '{ $uuid }'!
command-username-uuid-unavailable = No se pudo determinar el UUID para le nombre de usuarie { $username }
command-uuid-username-unavailable = No se pudo determinar le nombre de usuarie para el UUID  { $uuid }
command-no-sudo = Es de mala educación hacerse pasar por otras personas
command-entity-dead = ¡La entidad '{ $entity }' ha muerto!
command-error-write-settings =
    No se pudo escribir el archivo de configuración en el disco, pero sí en la memoria.
    Error (almacenamiento): { $error }
    Éxito (memoria): { $message }
command-error-while-evaluating-request = Se produjo un error al validar la solicitud: { $error }
command-give-inventory-full =
    El inventario de le jugadore está lleno. Se entregó { $given ->
        [1] solo uno
       *[other] { $given }
    } de { $total } objetos.
command-give-inventory-success = Se agregaron { $total } x { $item } al inventario.
command-invalid-item = Objeto inválido: { $item }
command-invalid-block-kind = Tipo de bloque inválido: { $kind }
command-nof-entities-at-least = El número de entidades debe ser al menos 1
command-nof-entities-less-than = El número de entidades debe ser menor a 50
command-entity-load-failed = No se pudo cargar la configuración de la entidad: { $config }
command-spawned-entities-config = Se generaron { $n } entidades a partir de la configuración: { $config }
command-invalid-sprite = Tipo de sprite inválido: { $kind }
command-time-parse-too-large = { $n } es inválido; no puede tener más de 16 dígitos.
command-time-parse-negative = { $n } es inválido; no puede ser negativo.
command-time-backwards = { $t } es anterior a la hora actual; el tiempo no puede retroceder.
command-time-invalid = { $t } no es una hora válida.
command-time-current = La hora es { $t }
command-time-unknown = Hora desconocida
command-rtsim-purge-perms = Debes ser un administrador real (no solo un administrador temporal) para purgar los datos de rtsim.
command-chunk-not-loaded = No se han cargado los fragmentos { $x }, { $y }
command-chunk-out-of-bounds = El fragmento { $x }, { $y } no se encuentra dentro de los límites del mapa
command-spawned-entity = Entidad creada con el ID: { $id }
command-spawned-dummy = Ha generado un maniquí de entrenamiento
command-spawned-campfire = Se ha generado una hoguera
command-spawned-safezone = Se ha generado una zona segura
command-volume-size-incorrect = El tamaño debe estar entre 1 y 127.
command-volume-created = Se ha creado un volumen
command-permit-build-given = Ahora se te permite construir en «{ $area }»
command-permit-build-granted = Se ha otorgado permiso para construir en «{ $area }»
command-revoke-build-recv = Se ha revocado tu permiso para construir en «{ $area }»
command-revoke-build = Se ha revocado el permiso para construir en «{ $area }»
command-revoke-build-all = Se han revocado tus permisos de construcción.
command-revoked-all-build = Se han revocado todos los permisos de construcción.
command-no-buid-perms = No tienes permiso para construir.
command-set-build-mode-off = Se desactivó el modo de construcción.
command-set-build-mode-on-unpersistent = Se ha activado el modo de construcción. Los cambios no se guardarán cuando se descargue un fragmento.
command-set_motd-message-added = El mensaje del día del servidor se ha configurado como { $message }
command-set_motd-message-removed = Se eliminó el mensaje del día del servidor
command-set_motd-message-not-set = No se había establecido ningún mensaje del día
command-set-waypoint-result = ¡Punto de ruta establecido!
command-invalid-alignment = Alineación inválida: { $alignment }
command-kit-not-enough-slots = El inventario no tiene suficientes espacios
command-lantern-unequiped = Por favor, equipa primero una linterna
command-lantern-adjusted-strength = Ajustaste la intensidad de la llama.
command-lantern-adjusted-strength-color = Ajustaste la intensidad y el color de la llama.
command-explosion-power-too-high = La potencia de explosión no debe ser mayor que { $power }
command-explosion-power-too-low = La potencia de explosión debe ser mayor que { $power }
command-disconnectall-confirm =
    Por favor, ejecuta el comando nuevamente con el segundo argumento "confirm" para confirmar que
    realmente deseas desconectar a todos los jugadores del servidor
command-invalid-skill-group = ¡{ $group } no es un grupo de habilidades!
command-unknown = Comando desconocido
command-disabled-by-settings = Comando desactivado en los ajustes del servidor
command-battlemode-intown = ¡Tienes que estar en un pueblo para cambiar el modo de combate!
command-battlemode-cooldown = Tiempo de espera activo. Inténtalo de nuevo en { $cooldown } segundos
command-battlemode-available-modes = Modos disponibles: pvp, pve
command-battlemode-same = Se ha intentado establecer el mismo modo de combate
command-battlemode-updated = Nuevo modo de combate: { $battlemode }
command-buff-unknown = Efecto desconocido: { $buff }
command-buff-data = El argumento de efecto «{ $buff }» requiere datos adicionales
command-buff-body-unknown = Especificación de cuerpo desconocida: { $spec }
command-skillpreset-load-error = Error al cargar los preajustes
command-skillpreset-broken = El preajuste de habilidades está dañado
command-skillpreset-missing = El preajuste no existe: { $preset }
command-location-invalid =
    El nombre de ubicación «{ $location }» no es válido. Los nombres solo pueden contener minúsculas ASCII y
    guiones bajos
command-location-duplicate = La ubicación «{ $location }» ya existe; considera eliminarla primero
command-location-not-found = La ubicación «{ $location }» no existe
command-location-created = Se ha creado la ubicación «{ $location }»
command-location-deleted = Se ha eliminado la ubicación «{ $location }»
command-locations-empty = Actualmente no existe ninguna ubicación
command-locations-list = Ubicaciones disponibles: { $locations }
command-weather-valid-values = Los valores válidos son «clear», «rain», «wind» y «storm».
command-scale-set = Escala establecida en { $scale }
command-repaired-items = Se han reparado todos los objetos equipados
command-repaired-inventory_items = Se han reparado todos los objetos
command-message-group-missing =
    Estás usando el chat de grupo, pero no perteneces a ningún grupo. Usa /world o
    /region para cambiar de chat.
command-tell-to-yourself = No puedes enviarte un /tell a ti mismo.
command-transform-invalid-presence = No es posible transformarse en la presencia actual
command-aura-invalid-buff-parameters = Parámetros de efecto no válidos para el aura
command-aura-spawn = Se ha creado una nueva aura vinculada a la entidad
command-aura-spawn-new-entity = Se ha creado una nueva aura
command-reloaded-chunks = Se han recargado { $reloaded } fragmentos
