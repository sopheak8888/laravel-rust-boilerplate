---
name: inertia-frontend
description: Builds Inertia v3, Svelte, TypeScript, shadcn-svelte, and Tailwind frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Svelte + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` (via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) for Laravel for Rust's server-side Inertia integration (rendering, deferred/live props, flash data, error pages, SSR, and testing). For client-side Inertia v3 APIs (`@inertiajs/svelte`, `<Form>`, `useForm`, persistent layouts, manual visits, scroll management), you can also consult the official Inertia docs at https://inertiajs.com/docs/v3—just note that server-side examples there are written in Laravel PHP, so always check the installed `<docs>/inertia.md` for the Rust API.

## Layout

- `resources/js/app.ts` — Inertia client entry point.
- `resources/js/pages/` — Page components matching `inertia::render("Posts/Index", ...)` → `resources/js/pages/Posts/Index.svelte`.
- `resources/js/pages/Error.svelte` — Custom Inertia error page.
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 entry point and shadcn theme tokens.
- `resources/js/components/ui/` — shadcn components that the CLI generates.
- `resources/js/layouts/AppLayout.svelte` — Admin layout (sidebar, breadcrumb, toasts).
- `resources/js/layouts/AuthLayout.svelte` — Login and register layout.
- `components.json` — shadcn configuration.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props, root view, error page, and asset versioning.

Put reusable components in `resources/js/components/`, layouts in `resources/js/layouts/`, and shared types in `resources/js/types/`. Keep types used by only one page in the page file.

## Backend-to-Frontend Conventions

- Render pages from `web` routes using `inertia::render("Resource/Page", props! { ... })`. Inertia routes must run `HandleInertiaRequests` (registered on the `web` middleware group in `src/app.rs`).
- Pass only the props the page needs—avoid dumping sensitive columns (like password hashes or tokens) into serialized props.
- Use `HandleInertiaRequests::share` for shared props, such as an authenticated user summary or the app name.
- For a one-time message after a form submission, call `inertia::flash` before returning the redirect. Read the message from `page.flash`, with `page` imported from `@inertiajs/svelte`, and check its type before rendering it, for example with `typeof toast === 'string'`.
- The starter's `props.status` comes from session flash, such as a notice set with `Redirect::with` before Inertia middleware runs. See `inertia.md#expired-pages` in the installed docs for that pattern.
- Return `redirect!(...)` or `Redirect::to(...)` after `POST`/`PUT`/`PATCH`/`DELETE` handlers so Inertia follows the redirect cleanly. Validation errors automatically redirect back with errors attached to the form.

## Svelte, Inertia v3 & Tailwind v4 Conventions

- Type every page component's props explicitly to match the Rust `props! { ... }` payload.
- Always use Inertia's `<Link>` component (not `<a>` tags) for internal links so navigation stays client-side.
- Prefer Inertia's `<Form>` component from `@inertiajs/svelte` for form submissions (it handles CSRF, validation errors, `processing`, and resets cleanly). Use `useForm` only when you need programmatic control, and never submit raw `<form>` elements without Inertia.
- Always handle the initial `undefined` state with a loading or skeleton state when rendering deferred props.
- Configure Tailwind CSS v4 theme tokens in `resources/css/app.css` with `@import "tailwindcss";` and `@theme` (do not create a `tailwind.config.js`). Avoid deprecated v3 utilities (`bg-opacity-*` → `bg-blue-500/50`, `flex-shrink-*` → `shrink-*`, `flex-grow-*` → `grow-*`), prefer `gap-*` over margins for spacing between siblings, and match existing `dark:` variants if the app supports dark mode.
- If SSR is enabled, keep initial server and client renders identical—pass timestamps, locale, or random values from Rust props, or initialize browser-only state inside `onMount`.
- If frontend changes aren't appearing or you hit a Vite manifest error, run `npm run build` (or ensure `npm run dev` is running).

## shadcn Conventions

- Use shadcn components for all UI. Do not write custom buttons, inputs, tables, menus, or dialogs.
- Add a missing component with `npx shadcn-svelte add -y <component>`. Read its source in `resources/js/components/ui/` before you use it.
- Do not edit files in `resources/js/components/ui/` for one page. Pass `class` or `variant` instead.
- Import from the folder, for example `import * as Card from '@/components/ui/card'` or `import { Button } from '@/components/ui/button'`.
- Use theme tokens such as `bg-card`, `text-muted-foreground`, and `border-border`. Do not use hard-coded colors. Use `brand` only for the logo tile.
- Use icons from `@lucide/svelte/icons/<name>`.
- Style an Inertia `<Link>` as a button with `class={buttonVariants()}`.
- Reuse the shared components in `resources/js/components/`: `PageHeader`, `TextField`, `RoleSelect`, `UserAvatar`, and `DeleteDialog`.
- Use `AppLayout` for admin pages. Add each new page to its `trails` map. Add sidebar links in `AppSidebar.svelte`.
- Keep create actions as buttons on the index page, not as sidebar links.
- Show results with `inertia::flash("toast", ...)`. `AppLayout` shows them with Sonner.
- Confirm destructive actions with `DeleteDialog`, not with `confirm()`.
- The lint config ignores `resources/js/components/ui/`. Run `npm run types:check` to check those files.

## Verification Commands

```sh
npm run types:check   # TypeScript typecheck (svelte-check)
npm run check         # Vite Plus lint/format check
npm run build         # Production frontend build
npm run build:ssr     # Production client + SSR build
```
