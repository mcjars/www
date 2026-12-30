SET LOCAL lock_timeout = '3s';--> statement-breakpoint
CREATE TABLE "recommended_java_flags" (
	"type" "server_type" NOT NULL,
	"version_id" varchar(63),
	"project_version_id" varchar(63),
	"flags" text[] NOT NULL,
	CONSTRAINT "recommendedJavaFlags_type_version_idx" UNIQUE NULLS NOT DISTINCT("type","version_id","project_version_id"),
	CONSTRAINT "recommendedJavaFlags_version_check" CHECK (("recommended_java_flags"."version_id" IS NULL) <> ("recommended_java_flags"."project_version_id" IS NULL))
);
--> statement-breakpoint
ALTER TABLE "recommended_java_flags" ADD CONSTRAINT "recommended_java_flags_version_id_minecraft_versions_id_fk" FOREIGN KEY ("version_id") REFERENCES "public"."minecraft_versions"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
ALTER TABLE "recommended_java_flags" ADD CONSTRAINT "recommendedJavaFlags_project_version_fk" FOREIGN KEY ("type","project_version_id") REFERENCES "public"."project_versions"("type","id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
UPDATE "build_artifacts" SET "launch" = "launch" - 'verified' WHERE "launch" ? 'verified';--> statement-breakpoint
ALTER TABLE "build_artifacts" RENAME CONSTRAINT "build_artifacts_platform_check" TO "buildArtifacts_platform_check";