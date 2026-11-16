SET LOCAL lock_timeout = '3s';--> statement-breakpoint
CREATE TYPE "public"."artifact_kind" AS ENUM('JAR', 'BINARY', 'ARCHIVE');--> statement-breakpoint
CREATE TABLE "build_artifacts" (
	"id" serial PRIMARY KEY NOT NULL,
	"build_id" integer NOT NULL,
	"os" varchar(15) DEFAULT 'ANY' NOT NULL,
	"arch" varchar(15) DEFAULT 'ANY' NOT NULL,
	"libc" varchar(15),
	"cpu_level" smallint,
	"kind" "artifact_kind" NOT NULL,
	"url" varchar(255) NOT NULL,
	"size" bigint NOT NULL,
	"redistributable" boolean DEFAULT true NOT NULL,
	"installation" jsonb,
	"launch" jsonb,
	"runtime" jsonb,
	CONSTRAINT "buildArtifacts_build_platform_idx" UNIQUE NULLS NOT DISTINCT("build_id","os","arch","libc","cpu_level")
);
--> statement-breakpoint
ALTER TABLE "build_hashes" ADD COLUMN "artifact_id" integer;--> statement-breakpoint
ALTER TABLE "build_hashes" ADD COLUMN "path" varchar(255);--> statement-breakpoint
ALTER TABLE "build_artifacts" ADD CONSTRAINT "build_artifacts_build_id_builds_id_fk" FOREIGN KEY ("build_id") REFERENCES "public"."builds"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "build_hashes" ADD CONSTRAINT "build_hashes_artifact_id_build_artifacts_id_fk" FOREIGN KEY ("artifact_id") REFERENCES "public"."build_artifacts"("id") ON DELETE restrict ON UPDATE no action NOT VALID;