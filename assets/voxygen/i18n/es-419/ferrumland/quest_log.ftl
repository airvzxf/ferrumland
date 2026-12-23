## Registro de misiones (fork ferrumland), español latinoamericano

## Títulos
quest-title-slay = Matar: { $target }
quest-title-escort = Escoltar a { $name } hasta { $place }
quest-title-message = Llevar un mensaje a { $name }
quest-title-deliver = Llevar { $item } a { $name }
quest-title-fetch = Conseguir { $item } para { $name }
quest-item-gnarling_carving = una Talla de Gnarling
quest-item-legoom_leaf = una Hoja de Legoom
quest-phase-take_item = Ya tienes { $item }: llévasela a { $name }.
quest-unknown-name = alguien
quest-unknown-place = algún lugar

## Estado
quest-status-active = En curso
quest-status-ready_to_claim = Vuelve con { $name } a cobrar tu recompensa

## Detalles
quest-detail-giver = Encargada por: { $name }
quest-detail-reward = Recompensa: { $amount } monedas
quest-detail-time_left = Tiempo restante: { $mins } min
quest-detail-expired = Se acabó el tiempo

## Marcadores del mapa
hud-map-quest-giver-label = Cobra tu recompensa con { $name }
hud-map-quest-spot-label = Aquí está lo que necesita { $name }

## Avisos en el chat
quest-log-started = Nueva misión: { $title }
quest-log-ready = Objetivo eliminado: { $title }. Vuelve a cobrar tu recompensa.
quest-log-ended = Misión terminada: { $title }

## Panel del mapa
hud-quest_log-empty = No tienes misiones activas

## Comandos
command-quests-desc = Lista tus misiones activas
command-quest-desc = Muestra los detalles de una de tus misiones
command-quests-empty = No tienes misiones activas.
command-quests-header = Misiones activas: { $count }
command-quests-entry = #{ $id } { $title } ({ $status })
command-quest-not_found = No tienes ninguna misión activa con el id { $id }.

## Rastreador en el HUD
hud-settings-quest_tracker_rows = Misiones en el rastreador
hud-settings-quest_tracker = Mostrar rastreador de misiones
hud-quest_tracker-more = +{ $count } más

## Datos del panel
quest-fact-reward = { $amount } monedas
quest-fact-reward-thief = { $amount } monedas (la mitad, por ser ladrón)
quest-fact-time_left = { $mins } min
quest-fact-expired = Vencida
hud-map-quest-escortee-label = Escoltar a { $name }

## Barra del panel
hud-quest_log-sort-default = Orden normal
hud-quest_log-sort-reward = Por recompensa
hud-quest_log-sort-time = Por tiempo restante
hud-quest_log-sort-distance = Por distancia
hud-quest_log-sort-kind = Por tipo
hud-quest_log-sort-status = Por estado
hud-quest_log-search = Buscar misiones...
hud-quest_log-no_match = Ninguna misión coincide.

## Abandoning a quest (#11)
hud-quest_log-abandon = Abandonar misión
command-quest_abandon-desc = Abandona una de tus misiones
command-quest_abandon-done = Abandonaste la misión #{ $id }.
