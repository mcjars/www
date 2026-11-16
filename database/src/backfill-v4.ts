import logger from "@/globals/logger"
import db from "@/globals/database"
import getVersion from "@/index"

const BATCH_SIZE = 5000

logger()
	.text('MCJars API Database', (c) => c.yellowBright)
	.text(`(${process.env.NODE_ENV === 'development' ? 'development' : 'production'} ${getVersion()})`, (c) => c.gray)
	.info()
logger()
	.text('Backfilling the v4 columns now...')
	.info()

async function main() {
	const { rows: [ { max } ] } = await db.$client.query<{ max: number | null }>('SELECT max(id) AS max FROM builds')

	let builds = 0,
		artifacts = 0

	for (let start = 0; start < (max ?? 0); start += BATCH_SIZE) {
		const range = [start, start + BATCH_SIZE]

		const updated = await db.$client.query(`
			UPDATE builds
			SET
				channel = COALESCE(channel, CASE WHEN experimental THEN 'EXPERIMENTAL' ELSE 'STABLE' END::build_channel),
				variant = COALESCE(variant, CASE
					WHEN type = 'ARCLIGHT' AND split_part(project_version_id, '-', -1) IN ('forge', 'neoforge', 'fabric')
						THEN split_part(project_version_id, '-', -1)
				END)
			WHERE id > $1 AND id <= $2
				AND (
					channel IS NULL
					OR (type = 'ARCLIGHT' AND variant IS NULL AND split_part(project_version_id, '-', -1) IN ('forge', 'neoforge', 'fabric'))
				)
		`, range)

		const inserted = await db.$client.query(`
			INSERT INTO build_artifacts (build_id, kind, url, size, runtime)
			SELECT id, kind, url, size, '{"kind":"java"}'::jsonb
			FROM (
				SELECT
					id,
					CASE WHEN jar_url IS NULL OR (jar_location IS NOT NULL AND zip_url IS NOT NULL) THEN 'ARCHIVE' ELSE 'JAR' END::artifact_kind AS kind,
					CASE WHEN jar_url IS NULL OR (jar_location IS NOT NULL AND zip_url IS NOT NULL) THEN zip_url ELSE jar_url END AS url,
					CASE WHEN jar_url IS NULL OR (jar_location IS NOT NULL AND zip_url IS NOT NULL) THEN zip_size ELSE jar_size END AS size
				FROM builds
				WHERE id > $1 AND id <= $2
					AND NOT EXISTS (SELECT 1 FROM build_artifacts WHERE build_artifacts.build_id = builds.id)
			) AS artifacts
			WHERE url IS NOT NULL AND size IS NOT NULL
			ON CONFLICT DO NOTHING
		`, range)

		builds += updated.rowCount ?? 0
		artifacts += inserted.rowCount ?? 0

		logger()
			.text('Backfilled builds up to')
			.text(range[1], (c) => c.cyan)
			.text(`(${builds} builds, ${artifacts} artifacts)`, (c) => c.gray)
			.info()
	}

	logger()
		.text('Backfill completed', (c) => c.green)
		.info()

	process.exit(0)
}

main().catch(console.error)
