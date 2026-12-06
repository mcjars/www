import { drizzle } from "drizzle-orm/node-postgres"
import * as schema from "@/schema"
import env from "@/globals/env"
import ahocon from "ahocon"
import * as configFormat from "@/wasm/config/config_format_wasm"
import logger from "@/globals/logger"
import { Pool } from "pg"

export const configs: Record<string, {
	family: string
	type: schema.ServerType
	format: schema.Format
	aliases: string[]
}> = {
	// Vanilla
	'server.properties': {
		family: 'vanilla',
		type: 'VANILLA',
		format: 'PROPERTIES',
		aliases: ['server.properties']
	},

	// Spigot
	'spigot.yml': {
		family: 'spigot',
		type: 'SPIGOT',
		format: 'YAML',
		aliases: ['spigot.yml']
	}, 'bukkit.yml': {
		family: 'spigot',
		type: 'SPIGOT',
		format: 'YAML',
		aliases: ['bukkit.yml']
	},

	// Paper
	'paper.yml': {
		family: 'paper',
		type: 'PAPER',
		format: 'YAML',
		aliases: ['paper.yml']
	}, 'config/paper-global.yml': {
		family: 'paper',
		type: 'PAPER',
		format: 'YAML',
		aliases: ['config/paper-global.yml', 'paper-global.yml']
	}, 'config/paper-world-defaults.yml': {
		family: 'paper',
		type: 'PAPER',
		format: 'YAML',
		aliases: ['config/paper-world-defaults.yml', 'paper-world-defaults.yml']
	},

	// Pufferfish
	'pufferfish.yml': {
		family: 'pufferfish',
		type: 'PUFFERFISH',
		format: 'YAML',
		aliases: ['pufferfish.yml']
	},

	// Purpur
	'purpur.yml': {
		family: 'purpur',
		type: 'PURPUR',
		format: 'YAML',
		aliases: ['purpur.yml']
	},

	// Leaves
	'leaves.yml': {
		family: 'leaves',
		type: 'LEAVES',
		format: 'YAML',
		aliases: ['leaves.yml']
	},

	// Canvas
	'canvas.yml': {
		family: 'canvas',
		type: 'CANVAS',
		format: 'YAML',
		aliases: ['canvas.yml']
	}, 'config/canvas-server.json5': {
		family: 'canvas',
		type: 'CANVAS',
		format: 'JSON5',
		aliases: ['config/canvas-server.json5', 'canvas-server.json5']
	}, 'config/canvas-server.yml': {
		family: 'canvas',
		type: 'CANVAS',
		format: 'YAML',
		aliases: ['config/canvas-server.yml', 'canvas-server.yml']
	}, 'config/canvas-worlds.yml': {
		family: 'canvas',
		type: 'CANVAS',
		format: 'YAML',
		aliases: ['config/canvas-worlds.yml', 'canvas-worlds.yml']
	},

	// DivineMC
	'divinemc.yml': {
		family: 'divinemc',
		type: 'DIVINEMC',
		format: 'YAML',
		aliases: ['divinemc.yml']
	},

	// Sponge
	'config/sponge/global.conf': {
		family: 'sponge',
		type: 'SPONGE',
		format: 'CONF',
		aliases: ['config/sponge/global.conf', 'global.conf']
	}, 'config/sponge/sponge.conf': {
		family: 'sponge',
		type: 'SPONGE',
		format: 'CONF',
		aliases: ['config/sponge/sponge.conf', 'sponge.conf']
	}, 'config/sponge/tracker.conf': {
		family: 'sponge',
		type: 'SPONGE',
		format: 'CONF',
		aliases: ['config/sponge/tracker.conf', 'tracker.conf']
	},

	// Arclight
	'arclight.conf': {
		family: 'arclight',
		type: 'ARCLIGHT',
		format: 'CONF',
		aliases: ['arclight.conf']
	},

	// Forge
	'config/fml.toml': {
		family: 'forge',
		type: 'FORGE',
		format: 'TOML',
		aliases: ['config/fml.toml', 'fml.toml']
	}, 'config/forge-common.toml': {
		family: 'forge',
		type: 'FORGE',
		format: 'TOML',
		aliases: ['config/forge-common.toml', 'forge-common.toml']
	},

	// NeoForge
	'config/neoforge-server.toml': {
		family: 'neoforge',
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-server.toml', 'neoforge-server.toml']
	}, 'config/neoforge-common.toml': {
		family: 'neoforge',
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-common.toml', 'neoforge-common.toml']
	}, 'config/neoforge-synced.toml': {
		family: 'neoforge',
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-synced.toml', 'neoforge-synced.toml']
	}, 'config/neoforge-local.toml': {
		family: 'neoforge',
		type: 'NEOFORGE',
		format: 'TOML',
		aliases: ['config/neoforge-local.toml', 'neoforge-local.toml']
	},

	// Mohist
	'mohist-config/mohist.yml': {
		family: 'mohist',
		type: 'MOHIST',
		format: 'YAML',
		aliases: ['mohist-config/mohist.yml', 'mohist.yml']
	}, 'mohist-config/worlds.yml': {
		family: 'mohist',
		type: 'MOHIST',
		format: 'YAML',
		aliases: ['mohist-config/worlds.yml', 'worlds.yml']
	}, 'mohist-config/items.yml': {
		family: 'mohist',
		type: 'MOHIST',
		format: 'YAML',
		aliases: ['mohist-config/items.yml', 'items.yml']
	},

	// Youer
	'youer-config/youer.yml': {
		family: 'youer',
		type: 'YOUER',
		format: 'YAML',
		aliases: ['youer-config/youer.yml', 'youer.yml']
	}, 'youer-config/database.yml': {
		family: 'youer',
		type: 'YOUER',
		format: 'YAML',
		aliases: ['youer-config/database.yml', 'database.yml']
	}, 'youer-config/commands.yml': {
		family: 'youer',
		type: 'YOUER',
		format: 'YAML',
		aliases: ['youer-config/commands.yml', 'commands.yml']
	},

	// Velocity
	'velocity.toml': {
		family: 'velocity',
		type: 'VELOCITY',
		format: 'TOML',
		aliases: ['velocity.toml']
	},

	// BungeeCord
	'config.yml': {
		family: 'bungeecord',
		type: 'BUNGEECORD',
		format: 'YAML',
		aliases: ['config.yml']
	},

	// Waterfall
	'waterfall.yml': {
		family: 'waterfall',
		type: 'WATERFALL',
		format: 'YAML',
		aliases: ['waterfall.yml']
	},

	// NanoLimbo
	'settings.yml': {
		family: 'nanolimbo',
		type: 'NANOLIMBO',
		format: 'YAML',
		aliases: ['settings.yml']
	},

	// Magma
	'magma.yml': {
		family: 'magma',
		type: 'MAGMA',
		format: 'YAML',
		aliases: ['magma.yml']
	},

	// Leaf
	'config/leaf-global.yml': {
		family: 'leaf',
		type: 'LEAF',
		format: 'YAML',
		aliases: ['config/leaf-global.yml', 'leaf-global.yml']
	}, 'config/gale-global.yml': {
		family: 'leaf',
		type: 'LEAF',
		format: 'YAML',
		aliases: ['config/gale-global.yml', 'gale-global.yml']
	}, 'config/gale-world-defaults.yml': {
		family: 'leaf',
		type: 'LEAF',
		format: 'YAML',
		aliases: ['config/gale-world-defaults.yml', 'gale-world-defaults.yml']
	},

	// Pluto
	'pluto.yml': {
		family: 'pluto',
		type: 'PLUTO',
		format: 'YAML',
		aliases: ['pluto.yml']
	}
}

type Config = typeof configs[string]

/**
 * Configs of families that reuse a path another family already owns, these only exist in v4
 * @since 1.0.0
*/ export const familyConfigs: Record<string, Record<string, Config>> = {
	'loohp-limbo': {
		'server.properties': {
			family: 'loohp-limbo',
			type: 'LOOHP_LIMBO',
			format: 'PROPERTIES',
			aliases: ['server.properties']
		}
	}
}

/**
 * Families a type prefers over the default owner of a path, in order
 * @since 1.0.0
*/ export const typeFamilies: Partial<Record<schema.ServerType, string[]>> = {
	LOOHP_LIMBO: ['loohp-limbo']
}

/**
 * Resolve the config a file of a type belongs to, preferred families of the type win over the default owner
 * @since 1.0.0
*/ export function resolveConfig(type: schema.ServerType, file: string): Config | undefined {
	for (const family of typeFamilies[type] ?? []) {
		const config = familyConfigs[family]?.[file]
		if (config) return config
	}

	return configs[file]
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
