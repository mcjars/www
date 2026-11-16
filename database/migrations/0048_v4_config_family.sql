SET LOCAL lock_timeout = '3s';--> statement-breakpoint
ALTER TABLE "configs" ADD COLUMN "family" varchar(31);--> statement-breakpoint
UPDATE "configs" SET "family" = lower(replace("type"::text, '_', '-'));--> statement-breakpoint
ALTER TABLE "configs" ALTER COLUMN "family" SET NOT NULL;--> statement-breakpoint
ALTER TABLE "configs" DROP CONSTRAINT "configs_location_unique";--> statement-breakpoint
CREATE UNIQUE INDEX "configs_family_location_idx" ON "configs" USING btree ("family","location");