SET LOCAL lock_timeout = '3s';--> statement-breakpoint
ALTER TYPE "public"."server_type" ADD VALUE 'BEDROCK';--> statement-breakpoint
CREATE TABLE "bedrock_versions" (
	"id" varchar(63) PRIMARY KEY NOT NULL,
	"type" "version_type" NOT NULL,
	"protocol" integer,
	"created" timestamp NOT NULL
);
--> statement-breakpoint
ALTER TABLE "builds" ADD COLUMN "bedrock_version_id" varchar(63);--> statement-breakpoint
CREATE INDEX "bedrockVersions_type_idx" ON "bedrock_versions" USING btree ("type");--> statement-breakpoint
ALTER TABLE "builds" ADD CONSTRAINT "builds_bedrock_version_id_bedrock_versions_id_fk" FOREIGN KEY ("bedrock_version_id") REFERENCES "public"."bedrock_versions"("id") ON DELETE cascade ON UPDATE no action;--> statement-breakpoint
CREATE INDEX "builds_bedrock_version_idx" ON "builds" USING btree ("bedrock_version_id") WHERE "builds"."bedrock_version_id" is not null;