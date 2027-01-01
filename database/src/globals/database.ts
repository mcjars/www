import { drizzle } from "drizzle-orm/node-postgres"
import * as schema from "@/schema"
import env from "@/globals/env"
import ahocon from "ahocon"
import * as configFormat from "@/wasm/config/config_format_wasm"
import logger from "@/globals/logger"
import { Pool } from "pg"

export const configs: Record<string, {
	type: schema.ServerType
	format: schema.Format
	aliases: string[]
}> = {
	// Vanilla
	'server.properties': {
		type: 'VANILLA',
		format: 'PROPERTIES',
		aliases: ['server.properties']
	},

	// Spigot
	'spigot.yml': {
		type: 'SPIGOT',
		format: 'YAML',
		aliases: ['spigot.yml']
	}, 'bukkit.yml': {
		type: 'SPIGOT',
		format: 'YAML',
		aliases: ['bukkit.yml']
	},

	// Paper
	'paper.yml': {
		type: 'PAPER',
		format: 'YAML',
		aliases: ['paper.yml']
	}, 'config/paper-global.yml': {
		type: 'PAPER',
		format: 'YAML',
		aliases: ['config/paper-global.yml', 'paper-global.yml']
	}, 'config/paper-world-defaults.yml': {
		type: 'PAPER',
		format: 'YAML',
		aliases: ['config/paper-world-defaults.yml', 'paper-world-defaults.yml']
	},

	// Pufferfish
	'pufferfish.yml': {
		type: 'PUFFERFISH',
		format: 'YAML',
		aliases: ['pufferfish.yml']
	},

	// Purpur
	'purpur.yml': {
		type: 'PURPUR',
		format: 'YAML',
		aliases: ['purpur.yml']
	},

	// Leaves
	'leaves.yml': {
		type: 'LEAVES',
		format: 'YAML',
		aliases: ['leaves.yml']
	},

	// Canvas
	'canvas.yml': {
		type: 'CANVAS',
		format: 'YAML',
		aliases: ['canvas.yml']
	}, 'config/canvas-server.json5': {
		type: 'CANVAS',
		format: 'JSON5',
		aliases: ['config/canvas-server.json5', 'canvas-server.json5']
	}, 'config/canvas-server.yml': {
		type: 'CANVAS',
		format: 'YAML',
		aliases: ['config/canvas-server.yml', 'canvas-server.yml']
	}, 'config/canvas-worlds.yml': {
		type: 'CANVAS',
		format: 'YAML',
		aliases: ['config/canvas-worlds.yml', 'canvas-worlds.yml']
	},

	// DivineMC
	'divinemc.yml': {
		type: 'DIVINEMC',
		format: 'YAML',
		aliases: ['divinemc.yml']
	},

	// Sponge
	'config/sponge/global.conf': {
		type: 'SPONGE',
		format: 'CONF',
		aliases: ['config/sponge/global.conf', 'global.conf']
	}, 'config/sponge/sponge.conf': {
		type: 'SPONGE',
		format: 'CONF',
		aliases: ['config/sponge/sponge.conf', 'sponge.conf']
	}, 'config/sponge/tracker.conf': {
		type: 'SPONGE',
		format: 'CONF',
		aliases: ['config/sponge/tracker.conf', 'tracker.conf']
	},

	// Arclight
	'arclight.conf': {
		type: 'ARCLIGHT',
		format: 'CONF',
		aliases: ['arclight.conf']
	},

	// Forge
	'config/fml.toml': {
		type: 'FORGE',
		format: 'TOML',
		aliases: ['config/fml.toml', 'fml.toml']
	}, 'config/forge-common.toml': {
		type: 'FORGE',
		format: 'TOML',
		aliases: ['config/forge-common.toml', 'forge-common.toml']
	},

	// NeoForge
	'config/neoforge-server.toml': {
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-server.toml', 'neoforge-server.toml']
	}, 'config/neoforge-common.toml': {
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-common.toml', 'neoforge-common.toml']
	}, 'config/neoforge-synced.toml': {
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-synced.toml', 'neoforge-synced.toml']
	}, 'config/neoforge-local.toml': {
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-local.toml', 'neoforge-local.toml']
	},

	// Mohist
	'mohist-config/mohist.yml': {
		type: 'MOHIST',
		format: 'YAML',
		aliases: ['mohist-config/mohist.yml', 'mohist.yml']
	}, 'mohist-config/worlds.yml': {
		type: 'MOHIST',
		format: 'YAML',
		aliases: ['mohist-config/worlds.yml', 'worlds.yml']
	}, 'mohist-config/items.yml': {
		type: 'MOHIST',
		format: 'YAML',
		aliases: ['mohist-config/items.yml', 'items.yml']
	},

	// Youer
	'youer-config/youer.yml': {
		type: 'YOUER',
		format: 'YAML',
		aliases: ['youer-config/youer.yml', 'youer.yml']
	}, 'youer-config/database.yml': {
		type: 'YOUER',
		format: 'YAML',
		aliases: ['youer-config/database.yml', 'database.yml']
	}, 'youer-config/commands.yml': {
		type: 'YOUER',
		format: 'YAML',
		aliases: ['youer-config/commands.yml', 'commands.yml']
	},

	// Velocity
	'velocity.toml': {
		type: 'VELOCITY',
		format: 'TOML',
		aliases: ['velocity.toml']
	},

	// BungeeCord
	'config.yml': {
		type: 'BUNGEECORD',
		format: 'YAML',
		aliases: ['config.yml']
	},

	// Waterfall
	'waterfall.yml': {
		type: 'WATERFALL',
		format: 'YAML',
		aliases: ['waterfall.yml']
	},

	// NanoLimbo
	'settings.yml': {
		type: 'NANOLIMBO',
		format: 'YAML',
		aliases: ['settings.yml']
	},

	// Magma
	'magma.yml': {
		type: 'MAGMA',
		format: 'YAML',
		aliases: ['magma.yml']
	},

	// Leaf
	'config/leaf-global.yml': {
		type: 'LEAF',
		format: 'YAML',
		aliases: ['config/leaf-global.yml', 'leaf-global.yml']
	}, 'config/gale-global.yml': {
		type: 'LEAF',
		format: 'YAML',
		aliases: ['config/gale-global.yml', 'gale-global.yml']
	}, 'config/gale-world-defaults.yml': {
		type: 'LEAF',
		format: 'YAML',
		aliases: ['config/gale-world-defaults.yml', 'gale-world-defaults.yml']
	},

	// Pluto
	'pluto.yml': {
		type: 'PLUTO',
		format: 'YAML',
		aliases: ['pluto.yml']
	}
}

type Config = typeof configs[string]

/**
 * Configs of types that reuse a path another type already owns, these only exist in v4
 * @since 1.0.0
*/ export const typeConfigs: Partial<Record<schema.ServerType, Record<string, Config>>> = {
	LOOHP_LIMBO: {
		'server.properties': {
			type: 'LOOHP_LIMBO',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}
	},
	BEDROCK: {
		'server.properties': {
			type: 'BEDROCK',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'packetlimitconfig.json': {
			type: 'BEDROCK',
			format: 'JSON5',
			aliases: ['packetlimitconfig.json']
		}, 'config/default/permissions.json': {
			type: 'BEDROCK',
			format: 'JSON5',
			aliases: ['config/default/permissions.json']
		}
	},
	POWERNUKKITX: {
		'pnx.yml': {
			type: 'POWERNUKKITX',
			format: 'YAML',
			aliases: ['pnx.yml']
		}, 'server.properties': {
			type: 'POWERNUKKITX',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'nukkit.yml': {
			type: 'POWERNUKKITX',
			format: 'YAML',
			aliases: ['nukkit.yml']
		}
	},
	POCKETMINE: {
		'server.properties': {
			type: 'POCKETMINE',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'pocketmine.yml': {
			type: 'POCKETMINE',
			format: 'YAML',
			aliases: ['pocketmine.yml']
		}
	},
	NUKKIT: {
		'server.properties': {
			type: 'NUKKIT',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'nukkit.yml': {
			type: 'NUKKIT',
			format: 'YAML',
			aliases: ['nukkit.yml']
		}
	},
	POWERNUKKIT: {
		'server.properties': {
			type: 'POWERNUKKIT',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'nukkit.yml': {
			type: 'POWERNUKKIT',
			format: 'YAML',
			aliases: ['nukkit.yml']
		}
	},
	ENDSTONE: {
		'endstone.toml': {
			type: 'ENDSTONE',
			format: 'TOML',
			aliases: ['endstone.toml']
		}
	},
	ALLAY: {
		'server-settings.yml': {
			type: 'ALLAY',
			format: 'YAML',
			aliases: ['server-settings.yml']
		}
	},
	LUMI: {
		'settings.yml': {
			type: 'LUMI',
			format: 'YAML',
			aliases: ['settings.yml']
		}
	},
	BETTERALTAY: {
		'server.properties': {
			type: 'BETTERALTAY',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'pocketmine.yml': {
			type: 'BETTERALTAY',
			format: 'YAML',
			aliases: ['pocketmine.yml']
		}, 'altay.yml': {
			type: 'BETTERALTAY',
			format: 'YAML',
			aliases: ['altay.yml']
		}, 'betteraltay.yml': {
			type: 'BETTERALTAY',
			format: 'YAML',
			aliases: ['betteraltay.yml']
		}
	},
	ALTAY: {
		'server.properties': {
			type: 'ALTAY',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}, 'pocketmine.yml': {
			type: 'ALTAY',
			format: 'YAML',
			aliases: ['pocketmine.yml']
		}
	},
	GEYSER: {
		'config.yml': {
			type: 'GEYSER',
			format: 'YAML',
			aliases: ['config.yml']
		}
	},
	WATERDOGPE: {
		'config.yml': {
			type: 'WATERDOGPE',
			format: 'YAML',
			aliases: ['config.yml']
		}
	}
}

/**
 * Resolve the config a file of a type belongs to, configs of the type itself win over the default owner
 * @since 1.0.0
*/ export function resolveConfig(type: schema.ServerType, file: string): Config | undefined {
	return typeConfigs[type]?.[file] ?? configs[file]
}

const pool = new Pool({
	connectionString: env.DATABASE_URL
})

const db = drizzle(pool, { schema }),
	startTime = performance.now()

db.$client.connect().then(() => {
	logger()
		.text('Database', (c) => c.cyan)
		.text('Connection established!')
		.text(`(${(performance.now() - startTime).toFixed(1)}ms)`, (c) => c.gray)
		.info()
})

export default Object.assign(db, {
	schema,

	formatConfig(file: string, rawValue: string) {
		return configFormat.format(file, rawValue)
	},

	parseConfig(file: string, value: string): object {
		if (file.endsWith('.conf')) return ahocon.parse(value)

		const parsed = configFormat.parse(file, value)
		if (parsed === undefined) throw new Error(`Unsupported config format for file: ${file}`)

		return JSON.parse(parsed)
	}
})
