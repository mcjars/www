CREATE TYPE "public"."webhook_types_mode" AS ENUM('ALLOWLIST', 'DENYLIST');--> statement-breakpoint
ALTER TABLE "webhooks" ALTER COLUMN "types" SET DEFAULT '[]'::jsonb;--> statement-breakpoint
ALTER TABLE "webhooks" ADD COLUMN "types_mode" "webhook_types_mode" DEFAULT 'DENYLIST' NOT NULL;--> statement-breakpoint
UPDATE "webhooks" SET "types" = '[]'::jsonb, "types_mode" = 'DENYLIST';