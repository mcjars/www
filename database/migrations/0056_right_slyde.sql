SET LOCAL lock_timeout = '3s';--> statement-breakpoint
ALTER TYPE "public"."server_type" ADD VALUE 'POWERNUKKITX';--> statement-breakpoint
ALTER TYPE "public"."server_type" ADD VALUE 'POCKETMINE';--> statement-breakpoint
LOCK TABLE "bedrock_versions", "builds" IN SHARE ROW EXCLUSIVE MODE;--> statement-breakpoint
UPDATE "bedrock_versions" SET "type" = 'SNAPSHOT' WHERE "id" = '1.19.10.20';--> statement-breakpoint
UPDATE "builds" SET "channel" = 'BETA' WHERE "bedrock_version_id" = '1.19.10.20';--> statement-breakpoint
INSERT INTO "bedrock_versions" ("id", "type", "protocol", "created")
SELECT substring("id" FROM '^\d+\.\d+\.\d+') AS "version", 'RELEASE', MAX("protocol"), MIN("created")
FROM "bedrock_versions"
WHERE "type" = 'RELEASE'
GROUP BY "version";--> statement-breakpoint
UPDATE "builds" SET "bedrock_version_id" = substring("bedrock_versions"."id" FROM '^\d+\.\d+\.\d+')
FROM "bedrock_versions"
WHERE "bedrock_versions"."id" = "builds"."bedrock_version_id" AND "bedrock_versions"."type" = 'RELEASE';--> statement-breakpoint
DELETE FROM "bedrock_versions" WHERE "type" = 'RELEASE' AND "id" ~ '^\d+(\.\d+){3}$';