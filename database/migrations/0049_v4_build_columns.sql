SET LOCAL lock_timeout = '3s';--> statement-breakpoint
CREATE TYPE "public"."build_channel" AS ENUM('RECOMMENDED', 'STABLE', 'BETA', 'ALPHA', 'EXPERIMENTAL');--> statement-breakpoint
ALTER TABLE "builds" ADD COLUMN "channel" "build_channel";--> statement-breakpoint
ALTER TABLE "builds" ADD COLUMN "retracted" boolean DEFAULT false NOT NULL;--> statement-breakpoint
ALTER TABLE "builds" ADD COLUMN "variant" varchar(31);--> statement-breakpoint
ALTER TABLE "builds" ADD COLUMN "commit" varchar(255);--> statement-breakpoint
ALTER TABLE "builds" ADD CONSTRAINT "builds_channel_experimental_check" CHECK ("builds"."experimental" = ("builds"."channel" NOT IN ('STABLE', 'RECOMMENDED'))) NOT VALID;