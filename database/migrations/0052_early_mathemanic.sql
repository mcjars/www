SET LOCAL lock_timeout = '3s';--> statement-breakpoint
LOCK TABLE "configs", "builds", "build_artifacts" IN ACCESS EXCLUSIVE MODE;--> statement-breakpoint
ALTER TABLE "build_artifacts" ALTER COLUMN "os" DROP DEFAULT;--> statement-breakpoint
ALTER TABLE "build_artifacts" ALTER COLUMN "os" DROP NOT NULL;--> statement-breakpoint
ALTER TABLE "build_artifacts" ALTER COLUMN "arch" DROP DEFAULT;--> statement-breakpoint
ALTER TABLE "build_artifacts" ALTER COLUMN "arch" DROP NOT NULL;--> statement-breakpoint
UPDATE "build_artifacts" SET
	"os" = NULLIF("build_artifacts"."os", 'ANY'),
	"arch" = NULLIF("build_artifacts"."arch", 'ANY'),
	"runtime" = jsonb_build_object('type', 'java', 'version', "builds"."java"),
	"installation" = COALESCE("build_artifacts"."installation", "builds"."installation")
FROM "builds"
WHERE "builds"."id" = "build_artifacts"."build_id";--> statement-breakpoint
ALTER TABLE "build_artifacts" ALTER COLUMN "installation" SET NOT NULL;--> statement-breakpoint
ALTER TABLE "build_artifacts" ALTER COLUMN "runtime" SET NOT NULL;--> statement-breakpoint
ALTER TABLE "build_artifacts" ADD CONSTRAINT "build_artifacts_platform_check" CHECK (("build_artifacts"."os" IS NULL) = ("build_artifacts"."arch" IS NULL) AND ("build_artifacts"."os" IS NOT NULL OR ("build_artifacts"."libc" IS NULL AND "build_artifacts"."cpu_level" IS NULL)));--> statement-breakpoint
ALTER TABLE "build_artifacts" DROP COLUMN "kind";--> statement-breakpoint
ALTER TABLE "build_artifacts" DROP COLUMN "url";--> statement-breakpoint
ALTER TABLE "build_artifacts" DROP COLUMN "size";--> statement-breakpoint
DROP TYPE "public"."artifact_kind";--> statement-breakpoint
CREATE UNIQUE INDEX "configs_type_location_idx" ON "configs" USING btree ("type","location");--> statement-breakpoint
DROP INDEX "configs_family_location_idx";--> statement-breakpoint
ALTER TABLE "configs" DROP COLUMN "family";--> statement-breakpoint
ALTER TABLE "builds" DROP CONSTRAINT "builds_channel_experimental_check";--> statement-breakpoint
DROP INDEX "builds_experimental_idx";--> statement-breakpoint
ALTER TABLE "builds" DROP COLUMN "experimental";--> statement-breakpoint
ALTER TABLE "builds" DROP COLUMN "java";--> statement-breakpoint
ALTER TABLE "builds" DROP COLUMN "installation";