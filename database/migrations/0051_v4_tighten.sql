SET LOCAL lock_timeout = '3s';--> statement-breakpoint
ALTER TABLE "build_hashes" VALIDATE CONSTRAINT "build_hashes_artifact_id_build_artifacts_id_fk";--> statement-breakpoint
CREATE INDEX "buildHashes_artifact_idx" ON "build_hashes" USING btree ("artifact_id") WHERE "build_hashes"."artifact_id" is not null;--> statement-breakpoint
ALTER TABLE "builds" VALIDATE CONSTRAINT "builds_channel_experimental_check";--> statement-breakpoint
ALTER TABLE "builds" ADD CONSTRAINT "builds_arclight_variant_check" CHECK ("builds"."type" <> 'ARCLIGHT' OR "builds"."variant" IS NOT NULL);--> statement-breakpoint
ALTER TABLE "builds" ALTER COLUMN "channel" SET NOT NULL;
