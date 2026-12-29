SET LOCAL lock_timeout = '3s';--> statement-breakpoint
CREATE TYPE "public"."artifact_arch" AS ENUM('AMD64', 'ARM64');--> statement-breakpoint
CREATE TYPE "public"."artifact_libc" AS ENUM('GLIBC', 'MUSL');--> statement-breakpoint
CREATE TYPE "public"."artifact_os" AS ENUM('LINUX', 'WINDOWS', 'MACOS', 'ANDROID');--> statement-breakpoint
ALTER TABLE "build_artifacts" DROP CONSTRAINT "build_artifacts_platform_check";--> statement-breakpoint
ALTER TABLE "build_artifacts"
	ALTER COLUMN "os" SET DATA TYPE "public"."artifact_os" USING "os"::"public"."artifact_os",
	ALTER COLUMN "arch" SET DATA TYPE "public"."artifact_arch" USING "arch"::"public"."artifact_arch",
	ALTER COLUMN "libc" SET DATA TYPE "public"."artifact_libc" USING "libc"::"public"."artifact_libc";--> statement-breakpoint
ALTER TABLE "build_artifacts" ADD CONSTRAINT "build_artifacts_platform_check" CHECK (("build_artifacts"."os" IS NULL) = ("build_artifacts"."arch" IS NULL) AND ("build_artifacts"."libc" IS NULL OR "build_artifacts"."os" IS NOT DISTINCT FROM 'LINUX') AND ("build_artifacts"."cpu_level" IS NULL OR ("build_artifacts"."arch" IS NOT DISTINCT FROM 'AMD64' AND "build_artifacts"."cpu_level" BETWEEN 2 AND 4)));