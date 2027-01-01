# Catálogo Universal de MCP, Plugins y Habilidades (Antigravity, Cascade y Otros Modelos) — 2027-01-01

> **Objetivo:** Reunir en el repositorio `entorno-de-herramientas-de-trabajo` los índices completos y verificados de **Antigravity Marketplace (177 plugins)**, **Claude Code (315 curados + 8,360 del directorio)**, **159 habilidades locales**, los **11 esquemas MCP cacheados**, el **catálogo MCP de Cascade / Windsurf**, y los **catálogos universales y específicos** para otros agentes/modelos (OpenCode, Codex, Gemini CLI, Cursor, Cline, Roo Code, Zed).
>
> **Nota de ejecución real y seguridad:**
> - **No se instalaron en masa** plugins externos ni servidores MCP remotos porque: (1) en este entorno Android el CLI `agy plugin install <nombre>@antigravity-plugins-official` devolvió `unknown marketplace: antigravity-plugins-official` (los plugins del Marketplace se instalan desde la UI **Customizations → Marketplace** o con el paquete oficial); (2) este equipo tiene **3.7 GiB de RAM** (~1.2 GiB disponibles) y cargar decenas de MCPs simultáneamente satura memoria y ventana de contexto; (3) muchos plugins requieren credenciales propias (GCP/OAuth/API keys) que nunca se inventan ni se omiten; y (4) la **Norma Permanente 2** prohíbe importar bibliotecas externas en nuestras herramientas propias de trabajo.
> - **Generado con:** `jq`/`awk`/`sed` (sin Python, conforme a la Norma 1).

---

## 1. Archivos de índice disponibles en este repositorio

| Archivo | Entradas | Tamaño aprox. | Contenido |
|---|---:|---:|---|
| [`GALERIA-HABILIDADES-Y-MCP-2027-01-01.md`](./GALERIA-HABILIDADES-Y-MCP-2027-01-01.md) | 159 skills + 30 MCPs | ~65 KB | Galería completa de lo **instalado hoy** en este equipo (11 plugins + `builtin`, 16 MCPs listos / 14 con error) |
| [`galeria-habilidades-y-mcp-2027-01-01.tsv`](./galeria-habilidades-y-mcp-2027-01-01.tsv) | 159 | ~55 KB | Índice TSV de las habilidades locales con ruta exacta a cada `SKILL.md` |
| [`catalogo-antigravity-marketplace-177.tsv`](./catalogo-antigravity-marketplace-177.tsv) | 177 | ~53 KB | **39 plugins oficiales** + **138 plugins de socios** de Antigravity (con versión, autor, categoría, descripción y URL `.zip`) |
| [`catalogo-claude-curado-315.tsv`](./catalogo-claude-curado-315.tsv) | 315 | ~74 KB | Catálogo curado oficial de Claude Code (`plugin-catalog-cache.json`) con sus `skills`, `agents` y `commands` |
| [`catalogo-claude-plugins-8360.tsv`](./catalogo-claude-plugins-8360.tsv) | 8,360 | ~2.7 MB | Directorio completo cacheado de Claude Code (`plugin-directory-cache-v2.json`) con `id`, `version`, `surfaces`, `repo_url`, `reviewed_commit` y resumen |

**Búsqueda rápida sin Python (ejemplo):**
```sh
grep -i "rust\|security\|git" docs/catalogo-antigravity-marketplace-177.tsv
grep -i "github\|playwright\|postgres" docs/catalogo-claude-plugins-8360.tsv | head -n 20
grep -i "bigquery\|firebase\|flutter" docs/galeria-habilidades-y-mcp-2027-01-01.tsv
```

---

## 2. Catálogo completo de Antigravity Marketplace — Oficiales (39)

*Fuente local verificada:* `~/.gemini/antigravity-cli/cache/marketplaces/antigravity-plugins-official/marketplace.json` (10 ya instalados hoy + `science` unificado; 29 disponibles para añadir desde **Customizations → Marketplace** o revisando sus paquetes `.zip`).

| Plugin | Versión | Autor | Categoría | Descripción |
|---|---|---|---|---|
| `blender` | `1.0.0` | Google LLC |  | Connect to the official Blender Lab MCP server to inspect, create, and edit 3D scenes in Blender. |
| `gcalendar` | `0.0.11` |  |  | Check availability, schedule events, and RSVP. |
| `gdocs` | `0.0.12` |  |  | Read, draft, and edit docs. |
| `gdrive` | `0.0.13` |  |  | Search, upload, download, and share files. |
| `github` | `0.0.18` |  |  | Review pull requests, triage issues, debug GitHub Actions runs, and call the GitHub API from your AI tools. Sets up the official gh CLI for you. |
| `gmail` | `0.0.10` |  |  | Search, read, draft, and send emails in Gmail. |
| `gsheets` | `0.0.10` |  |  | Read, write, and format spreadsheets. |
| `gslides` | `0.0.11` |  |  | Read, edit, and export presentations. |
| `android-cli-plugin` | `1.0.16625370` | Android Developer Tools Team |  | Core tools and knowledge required to develop for Android. |
| `firebase` | `1.0.3-agy.d2375b50` | Firebase |  | Prototype, build & run modern apps that users love with Firebase's backend, AI, and operational infrastructure. |
| `google-antigravity-sdk` | `0.0.9` | Google |  | Using the Google Antigravity Python SDK to build AI agents |
| `google-developer-knowledge` | `1.0.5` | Google LLC |  | Search and retrieve official documentation across Google Cloud, Gemini, Android, Firebase, Flutter, and Web. Requires Google Cloud credentials (ADC) or an API key. |
| `google_maps_platform` | `1.0.0` | Google Maps Platform |  | Integration skill and tools for Google Maps Platform APIs |
| `gemini-api` | `2.16.0` | Google |  | Build applications and shell workflows with the Gemini Interactions API, Decisions API, Live API, Embeddings and File Search RAG, Genie 4 interactive worlds, and Gemini API CLI, including text, image, video, speech, and music generation, ma |
| `google-cloud-developer` | `1.1.30-agy.d56e161c` | Google LLC |  | Build, deploy, and manage Google Cloud with gcloud CLI safety, IAM/ADC authentication, project onboarding, and grounded docs. Includes Developer Knowledge MCP and on-demand skills for Cloud Run, GKE, BigQuery, Gemini platform, and more. |
| `google-health-developer` | `1.0.0` | Google LLC |  | Search and retrieve Google Health API documentation and Android Health Connect guides via the Health Developer MCP server. |
| `google-home-developer` | `1.0.1` | Google LLC |  | Search official Google Home, Matter, and OpenThread documentation and query Cloud-to-cloud user feedback integration diagnostics through the Google Home Developer MCP server. |
| `modern-web-guidance-plugin` | `1.0.5` | Google Chrome |  | Keep your coding agent up to date with the latest web best practices. |
| `chemistry` | `1.1.0` |  |  | Tools to work with molecules, their properties, and the data associated with them. |
| `earth-science` | `1.1.0` |  |  | Collection of tools for earth science analysis, including AlphaEarth Foundations satellite embeddings, Earth Engine geospatial workflows, and the interactive AlphaEarth Viewer. |
| `genomics` | `1.1.0` |  |  | AlphaGenome and major genetics databases to analyze DNA variants, gene regulation, and links between genes and disease. |
| `mass-spectrometry` | `1.0.2` |  |  | Collection of tools for tandem mass spectrometry (MS/MS) analysis, including spectrum preprocessing, GNPS and MoNA spectral library search, SIRIUS formula prediction, and MetFrag and MAGMa fragment annotation. |
| `science-overview` | `1.0.2` |  |  | Antigravity for science highlights, and an overview of the main science plugins. |
| `scientific-literature` | `1.1.0` |  |  | Search, synthesize, and review scientific literature, clinical trials, and preprints. |
| `structural-biology` | `1.3.0` |  |  | Tools to analyze protein sequence, structure, function, interactions, and pathways. |
| `boost` | `1.0.2` | Google LLC | agents | High-rigor Solve-Verify Loop (SVL) for complex engineering, scientific computing, data analysis, and document deliverables. Pairs an implementation Solver with an adversarial Breaker, an independent courtroom Judge, deterministic evidence g |
| `cad` | `0.6.20` | Google DeepMind |  | Build 3D CAD models, PCBs & physics sims with a live 3D viewer — parametric parts, 2D DXF/DWG, schematics, FEA/CFD/SPICE, 3D printing & renders. Runs free local open-source tools or connects to licensed workstation & cloud CAD/ECAD/CAE/BIM. |
| `chrome-devtools-plugin` | `1.14.0` | Chrome DevTools Team |  | Reliable automation, in-depth debugging, and performance analysis in Chrome using Chrome DevTools and Puppeteer |
| `data-agent-kit-plugin` | `1.4.0` | Google LLC |  | This plugin provides a specialized suite of skills for data engineers and database practitioners working on Google Cloud. It acts as an expert assistant, allowing you to use natural language prompts in your preferred coding agent to archite |
| `deep-review` | `0.2.1` | Google Research | research | Interactive Deep Review manuscript and margin-comments viewer inside Antigravity with PDF bounding-box highlights, citation repair, live chat follow-up, and safe manuscript revisions. |
| `egm` | `0.1.1` | Google |  | Develop ideas with context and review documents with fresh eyes. |
| `flutter` | `1.0.9` | Flutter Team |  | Official plugin for Dart and Flutter that installs Flutter/Dart Skills, Rules, Custom Agents, and Dart MCP server for building natively compiled, visually stunning applications for mobile, web, desktop, and embedded devices from a single co |
| `human-robot-interaction` | `0.2.0` |  | research | Human-robot interaction (HRI) skills for expressive robot gestures, video-guided gesture imitation in MuJoCo, and social robotics workflows. |
| `looker` | `1.0.0` | Google LLC |  | Connect to your managed Looker MCP server to explore data, run saved Looks, build dashboards, and validate LookML. |
| `robotics-hardware-design` | `0.2.0` |  | research | Design, verify, and build 3D-printable robot tools, fixtures, scenes, and articulated desktop robots in MuJoCo with fail-early checks and hobbyist build packs. |
| `robotics-overview` | `0.2.0` |  | research | Overview and routing guide for the Antigravity Robotics plugin suite and companion CAD and Simulation plugin, plus a skill for packaging and sharing robotics demos. |
| `robotics-planning-and-control` | `0.2.0` |  | research | Bring up, calibrate, perceive, plan, and control real and simulated robots: 3D localization, IK, collision-free motion planning, visual servoing, pick-and-place, live REPL, and safety rules. |
| `robotics-simulation` | `0.2.0` |  | research | Build and inspect live MuJoCo Studio simulations, author and audit 3D assets in Blender, run system identification, train GPU RL policies, and stress-test sim-to-real controllers. |
| `stitch` | `1.2.6` | Google Stitch Team | design | Explore designs on a live canvas from a prompt or running app, iterate visually, and build into code. |

---

## 3. Catálogo completo de Antigravity Marketplace — Socios (138)

*Fuente local verificada:* `~/.gemini/antigravity-cli/cache/marketplaces/antigravity-plugins-partners/marketplace.json` (URLs oficiales de descarga `.zip` registradas en [`catalogo-antigravity-marketplace-177.tsv`](./catalogo-antigravity-marketplace-177.tsv)).

| Plugin | Versión | Autor | Categoría | Descripción |
|---|---|---|---|---|
| `harvey` | `1.1.1` | Harvey |  | Connect Harvey's legal AI to Antigravity for general legal Q&A, Vault project document analysis, and specialized knowledge source research. |
| `n8n-skills` | `1.3.0` | n8n |  | Build, test, and manage n8n workflows and Agents through your instance MCP server. Use official skills for node setup, credentials, and debugging. |
| `stripe` | `0.0.2` | Stripe |  | Accept payments and grow your business. Stripe's official MCP server enables AI agents to manage customers, products, prices, payment links, invoices, subscriptions, and refunds, as well as search Stripe documentation. |
| `adspirer-analytics` | `1.0.0` | Adspirer |  | Read-only marketing analytics: report spend, conversions, CPA and ROAS across ad platforms, GA4 and Search Console. It never changes your accounts. |
| `ai-puffer` | `0.1.1` | AI Puffer |  | Manage your WordPress website with AI: create drafts, update WooCommerce products, improve SEO and work with supported page builders. |
| `aiven` | `1.0.6-agy.e82c293e` | Aiven |  | Easily deploy managed PostgreSQL (pg), Kafka, OpenSearch, Clickhouse and other databases, streaming and apps. Free tier available, up and running in minutes. |
| `algolia-docsearch` | `1.0.0` | Algolia |  | Search current public developer documentation for libraries, frameworks, SDKs, and APIs, and get relevant excerpts with source links. |
| `alize` | `1.0.0-agy.e7e1fd29` | Alizé |  | Search, read and cite official legislation, case law and regulatory texts from the European Union, Luxembourg, Belgium, Spain and France. |
| `anydo` | `0.1.0` | Any.do |  | Manage Any.do personal tasks, workspace boards and sections, subtasks, reminders, and connected calendar events from your agent. |
| `arize-skills` | `1.4.0-agy.90909f35` | Arize AI | Developer Tools | Query Arize AX projects, traces, datasets, and experiments from Antigravity, with skills for tracing, evals, and prompt optimization. |
| `atlassian-twg-cli` | `1.0.14` | Atlassian |  | Teamwork Graph CLI is Atlassian's agent-first interface to your entire work context: Jira issues, Confluence pages, Bitbucket PRs, along with your connected third-party data sources. Purpose-built for coding agents like Antigravity (termina |
| `auth0` | `2.8.0-agy.76e18c6c` | Auth0 | Developer Tools | Add Auth0 authentication to any app: login, MFA, SSO, Organizations, RBAC, custom domains, and branding. Debug auth errors and migrate from other providers. |
| `base44` | `1.0.0-beta.1-agy.45142d70` | base44 | Developer Tools | Build and deploy Base44 full-stack apps: CLI project management, JavaScript/TypeScript SDK development, and production troubleshooting skills. |
| `betterstack` | `1.3.16` | Better Stack, Inc. |  | Investigate incidents, check who's on call, and query logs, metrics, traces, errors and RUM in Better Stack. Build dashboards and manage uptime monitors. |
| `bigdata-com` | `2.0.1-agy.85c36871` | RavenPack |  | Cited financial research on companies, sectors, countries and markets: earnings, valuation, comps, risk, themes and macro, from licensed data. |
| `bird` | `0.93.0` | Bird |  | Bird is the communications infrastructure AI agents operate: email, SMS, and WhatsApp Business, with a delivery timestamp or the exact failure reason. |
| `boardwise` | `0.1.1-agy.3c72cacf` | BoardWise |  | General guidance for licensed professionals facing licensing-board complaints, investigations, CE audits, deadlines and next steps. Not legal advice. |
| `braintrust` | `0.2.0` | Braintrust |  | Explore Braintrust traces, investigate agent failures, manage prompts and datasets, and run evaluations from your Antigravity workspace. |
| `bright-data` | `0.1.2-agy.472725e5` | Bright Data |  | Search the live web and read public pages with Bright Data. Pages come back as clean markdown, one at a time or up to five in a single call. |
| `browse` | `0.3.0-agy.cf6ff9a7` | Browserbase | Developer Tools | Give your agent a real browser: navigate, click, type, screenshot, and extract data from any site, locally or on Browserbase cloud browsers. |
| `canva` | `1.2.0-agy.6746c964` | Canva |  | Create, edit, review, resize, and brand-check Canva designs with the Canva MCP server. |
| `clerk` | `1.0.0` | Clerk |  | Add authentication and user management with Clerk. Skills for setup, frameworks, organizations, billing, webhooks, and testing, plus the Clerk MCP server. |
| `clickup` | `1.1.0` | ClickUp | Productivity | Connect Antigravity to your ClickUp workspace — manage tasks, track time, and collaborate with your team without switching context. |
| `cloudflare` | `1.0.4-agy.b60dbb07` | Cloudflare | Cloud, Developer Tools | Build, deploy and manage apps on Cloudflare Workers, storage and AI, with platform skills and the Cloudflare API through one MCP server. |
| `cobrief` | `1.0.0` | Cobrief AS |  | Search European procurement data and manage your tender pipeline. |
| `coderabbit` | `1.3.4-agy.ee8575e8` | CodeRabbit |  | CodeRabbit is the governance and control layer for agentic software development helping developers trust AI written code. |
| `comethru` | `1.3.1-agy.37af6d04` | The Garber Company |  | Run your comethru workspace: events, tickets, guests, parties, contacts, messages, conferences, door, venues, promoters and sales reports, within your role. |
| `context7` | `1.0.1` | Upstash | Developer Tools | Up-to-date documentation lookup. Pull version-specific documentation and code examples directly from source repositories into your coding agent's context. |
| `cortex-appsec` | `1.0.0-agy.bb3ef65b` | Palo Alto Networks |  | Real-time SAST guardrails, supply chain package risk enrichment, and secrets/SCA scanning of agent file edits, powered by Palo Alto Networks Cortex AppSec. |
| `courtlistener` | `1.1.0` | Free Law Project |  | Search U.S. case law, federal dockets and filings, judges and oral arguments from CourtListener, and verify legal citations. Includes skills for legal research, citation checking, docket research and judge research. |
| `courtroom5` | `0.1.1` | Courtroom5 | Legal | Civil legal guidance for people handling a U.S. court case without a lawyer: assess a case, find procedural deadlines, and get next steps. |
| `crowdstrike` | `1.1.0` | CrowdStrike | Security | Use the official CrowdStrike-hosted MCP server to work across Falcon: detections, cases, threat intel, SIEM, hosts, vulnerabilities, cloud, and more. |
| `databricks` | `0.2.57-agy.d7a77b3a` | Databricks |  | Databricks skills for the CLI, Apps, Lakebase, Model Serving, Lakeflow Jobs, Spark Declarative Pipelines, Declarative Automation Bundles (DABs), and classic-to-serverless migration. On CLI v1.27.0+, the skills tag CLI requests with loaded s |
| `datadog` | `1.0.1-agy.000bb8cf` | Datadog |  | Use Datadog directly in Antigravity through a preconfigured Datadog MCP server. Query logs, metrics, traces, dashboards, and more through natural conversation. |
| `datasite` | `1.0.0-agy.7a80081b` | Datasite |  | Connect Antigravity to Datasite to discover deal rooms, search permitted content, review Q&A, and manage supported M&A workflows under existing access controls. |
| `deepjudge` | `1.0.0-agy.9010a440` | DeepJudge |  | Search your firm's documents, read source material, and run legal research tasks with DeepJudge. |
| `descrybe-legal-engine` | `1.0.1` | Descrybe |  | Research U.S. case law, statutes, regulations, and court rules. Find authorities, check quotations against opinions, and see how later courts cite a case. |
| `designkit` | `0.2.1` | Designkit |  | Create product images, marketing visuals, videos and presentations with Designkit. Revise existing designs and export presentation files. |
| `directcase-legal-search` | `1.1.1` | DirectCase |  | Legal research over national and EU law for lawyers: legislation, case law and regulatory decisions, every result linked to its source. |
| `docusign` | `0.2.1` | Docusign |  | Build, test, and debug Docusign integrations with developer skills for authentication, template-based signing, envelope status, and troubleshooting. |
| `dropbox` | `1.0.0` | Dropbox | Productivity | Connect Antigravity to Dropbox to search, inspect, summarize, share, collect uploads, organize folders, and clean up files with confirmation for write actions. |
| `dynatrace` | `10.0.0-agy.98ce5be2` | Dynatrace | Observability | Investigate production issues with real Dynatrace data: problems and root causes, logs, metrics, traces, and vulnerabilities, via skills and the MCP server. |
| `endor-labs-agent-kit` | `2.2.4-agy.93b1310c` | Endor Labs | Security | Packaged workflows for SCA remediation, AI SAST triage, CI/CD posture, malware response, findings review, Endor Labs setup, and more. |
| `expo` | `1.17.6-agy.4b2c4ea7` | Expo Team |  | Develop, verify, deploy, and monitor mobile apps with Expo and React Native, from Expo docs to EAS builds, TestFlight, and app stores. |
| `figma` | `2.2.239-agy.82ddeba0` | Figma | Design | Turn Figma designs into production code, map components with Code Connect, and create or edit Figma files in Antigravity. |
| `firecrawl` | `1.8.0` | Firecrawl |  | Search and access more data. Search the web, scrape any page into clean Markdown or structured data, and interact with live pages through hosted Firecrawl MCP. |
| `forge-agent-lens` | `0.2.0` | CoreWeave |  | Export Google Antigravity agent, model, tool, and sub-agent spans through the CoreWeave Forge SDK. |
| `framer` | `1.0.1` | Framer |  | Design, update, and publish websites with Framer |
| `gc-ai` | `1.0.0-agy.3d2221e9` | GC AI |  | AI assistant for legal teams. Connect your GC AI workspace to ask legal questions grounded in your documents, draft contracts and memos, review and redline agreements, and run your team's playbooks. |
| `grafana-cloud-mcp` | `0.3.1` | Grafana Labs |  | Query Grafana Cloud metrics, logs, traces and profiles, manage dashboards, alerts and incidents, and ask Grafana Assistant through the hosted MCP server. |
| `granola` | `1.0.0` | Granola | Productivity | The AI notepad for meetings. Connect to your meeting history and use your conversation context to get things done. |
| `graphify` | `1.0.0` | Graphify Labs |  | Shared codebase context for Antigravity: search indexed code, trace callers and dependencies, check change impact, and recall team Memory. |
| `harness-antigravity` | `1.0.0-agy.0d601175` | Harness | Developer Tools | Build and debug pipelines, manage deployments, investigate security findings, and operate Harness with connected tools and reusable workflow skills. |
| `ideals` | `1.0.2-agy.d52c2f13` | Ideals |  | Work with your Ideals virtual data rooms: find and read documents, manage rooms, folders, users and permissions, and handle Q&A for due diligence. |
| `incident-io` | `1.20261120.1016` | incident.io |  | Respond to and investigate incidents, manage on-call schedules and escalations, and write runbooks and skills. Bundles the official incident.io MCP server. |
| `intercom` | `0.2.1` | Fin |  | Search Intercom conversations, contacts, and companies, spot support trends, and install the Intercom Messenger with secure identity verification. |
| `invideo` | `0.1.5-agy.e79acd56` | invideo |  | Connect your agent to invideo's AI-native video editor. It trims, grades and mixes on a real timeline while you watch every change land. |
| `ipone` | `2.0.0-agy.ee886b46` | Clarivate |  | Search global trademark registers, patent databases, and IP litigation records with Clarivate IPOne (CompuMark, Derwent, and Darts-IP). |
| `juro-contracts` | `1.0.0-agy.ead54932` | Juro |  | Search, summarise and answer questions about the contracts in your Juro repository, create contracts from your Juro templates, update contract details, upload and download documents, and send contracts for review and approval. |
| `keenable` | `1.1.0` | Keenable | Developer Tools | Search the web and read any page as clean markdown with Keenable, a search engine built for AI agents. Keyless: no signup or API key needed. |
| `keenable-select` | `1.0.0` | Keenable |  | Ask a question of the live web and get a table back. Keenable SELECT runs many searches, reads the pages and extracts the fields you need in one call. Sign in with a Keenable account. |
| `kling-ai` | `1.4.0` | Kling AI |  | Create and edit images with Kling Image 4.0, generate Kling 4.0 and Flash videos with supported HDR settings, reuse Elements, and track tasks. |
| `laurel` | `0.1.0-agy.032ddf95` | Laurel |  | Record work, get insights about your time. |
| `lawstronaut` | `0.1.0-agy.ee11b94a` | Lawstronaut |  | Search legislation, regulations, and court decisions across jurisdictions, and retrieve source documents for legal research directly in Antigravity. |
| `lawve` | `1.0.1` | Lawve AI |  | Use legal methods and guidance shared by practitioners directly in Antigravity. Discover legal agent skills and apply their authors' methodologies. |
| `leapwork-play` | `1.0.0` | Leapwork |  | Create, run and debug Leapwork Play tests and runlists, build agents, and hand work to Play's AI workflows, right from Antigravity. |
| `learnosity-build-aide` | `1.0.1` | Learnosity |  | Build Learnosity integrations with answers from Learnosity's own documentation, API references and integration Skills, with citations. |
| `legal-data-hunter` | `1.1.2` | Legal Data Hunter |  | Search and resolve primary legal sources across 230+ jurisdictions: legislation, case law, and citations, via the Legal Data Hunter MCP. |
| `legalquants` | `1.0.1` | LegalQuants |  | Search what LegalQuants members know about legal AI: community discussions, curated notes and your member profile. Sign in with your LegalQuants account. |
| `legalzoom` | `1.0.0-agy.71b75599` | LegalZoom |  | Research legal topics, compare business structures, explore LLC formation packages, and connect with licensed LegalZoom attorneys via MCP. |
| `levels-fyi` | `1.0.0` | Levels.fyi |  | Salaries, jobs & career advice. Levels.fyi is your career companion to ensure you get paid fairly and find jobs you'll love. |
| `linear` | `1.0.0-agy.4dbbe23f` | Linear | Productivity | The product development system for teams and agents. Manage issues, projects, and documents across your Linear workspace from Antigravity. |
| `lloyd` | `0.3.6-agy.96a83095` | The L Suite |  | Legal AI for in-house counsel: answers and Word redlines that start from your positions and add what L Suite peers do, with linked sources. |
| `matrixify` | `1.0.1-agy.d970bf57` | ITissible SIA |  | Manage Shopify store data through Matrixify: bulk import, export, update, and migrate. |
| `meshy` | `0.1.0` | Meshy |  | Generate 3D models from text or images with Meshy, then texture them and download game-ready GLB, FBX, OBJ and USDZ files, using your Meshy credits. |
| `midpage` | `1.0.0` | Midpage |  | Research US case law, statutes, and regulations, plus live dockets from federal and state courts. A Midpage account is required. |
| `mint` | `0.1.2-agy.2c36d366` | Mint |  | Create 3D models, worlds, materials, and asset packs from Antigravity. Inspect your Mint projects and retrieve finished assets, including GLB models. |
| `mobbin` | `1.5.0` | Mobbin |  | Give your AI agent 600,000+ real app screens, and the skills to use them. Includes the Mobbin MCP and a skill that redesigns your screen from patterns real apps ship, in your own design system, with the references behind every change. |
| `monday` | `1.3.2` | monday.com |  | Plan and track work in monday.com from Antigravity: create, update and assign items, write docs, and build forms that turn requests into items. |
| `mongodb-atlas` | `1.2.1-agy.b1fce9ca` |  |  | Official Antigravity plugin for MongoDB Atlas (hosted MCP Server + Skills). Connect to the MongoDB-hosted Atlas MCP server, explore data, manage collections, optimize queries, generate reliable code, implement best practices, develop advanc |
| `mozark` | `1.0.1-agy.d8dcd7df` | Mozark |  | Generate, run, and debug app tests on real Android and iOS devices, manage test cases, and get AI root-cause analysis on failures. |
| `mumo` | `1.0.0-agy.e55143e1` | mumo |  | Bring Claude, GPT, Kimi & more into Antigravity. Run a multi-model panel with cross-model reactions, or ask one model for a second opinion. US & Canada only. |
| `neo4j` | `1.0.1-agy.f892939b` | Neo4j |  | Agent skills for Neo4j graph database — write Cypher queries, design graph models, use drivers, run imports, build GraphRAG pipelines, run GDS algorithms, and manage Aura instances. |
| `netlify` | `1.9.1` | Netlify |  | Build and deploy on Netlify: functions, edge functions, blobs, database, identity, forms, image CDN, caching, and AI Gateway, plus the Netlify MCP server. |
| `notion` | `0.1.0-agy.287cc5f2` | Notion Labs |  | Connect Antigravity to your Notion workspace with the Notion MCP server, plus skills for research, documentation, meeting prep, specs, trackers, and project updates. |
| `obsidian` | `1.2.3` | Obsidian |  | Work with local Obsidian vaults using the Obsidian CLI and skills for Markdown, Bases, Canvas, Sync and Publish, web extraction, and templates. |
| `orca-security` | `1.0.0` | Orca Security |  | Investigate cloud risk from your IDE: query Orca alerts, assets, attack paths, CVEs and compliance posture, and triage findings with Orca's MCP server. |
| `pandadoc` | `1.0.4-agy.51552cac` | PandaDoc |  | Create and send proposals, quotes, and contracts for e-signature. Track signing progress and identify documents that need follow-up. |
| `parallel` | `0.10.2` | Parallel Web Systems |  | Search the live web and fetch page content with Parallel's hosted MCP server. Free access with no Parallel account, API key, or Parallel CLI required. |
| `passim` | `1.0.0` | Passim AI |  | U.S. immigration law research: published and unpublished BIA/AAO and federal cases, INA/CFR, USCIS policy, citator validity checks, and visa bulletins. |
| `perplexity` | `1.0.0` | Perplexity AI |  | Search the live web, fetch content from known URLs, and get cited answers, step-by-step reasoning, and deep research in Antigravity via Perplexity's hosted MCP server and skill. |
| `ping-identity-pingone` | `1.0.0` | Ping Identity | Identity and Access Management, Security, Developer Tools | Agent plugin for PingOne multi-tenant. Includes skills and a remote MCP server that lets AI agents configure and monitor your PingOne environments. |
| `policymate` | `1.0.1` | PolicyMate |  | Search legislation, regulation, hearings and transcripts, and read your PolicyMate feed, daily briefings and upcoming events. |
| `postman` | `0.2.0` | Postman | Developer Tools | Equip Antigravity with specialized Postman skills for the complete API lifecycle. Discover, design, test, document, mock, monitor, and improve APIs through agent-friendly, filesystem-first workflows. |
| `qodo` | `2.4.2` | Qodo | Developer Tools | Set up Qodo, explore code and repository history, review local changes, and resolve pull-request findings directly from Antigravity. |
| `railway` | `1.7.0` | Railway | Cloud | Deploy, configure, monitor, and troubleshoot apps, databases, and infrastructure on Railway from Antigravity with Railway's agent skill and hosted MCP server. |
| `relativity` | `0.1.0-agy.18e1eac5` | Relativity |  | Connect Antigravity to your Relativity aiR instance through the Relativity MCP server. Search and manage workspaces, matters, users and usage reports with your own Relativity permissions. |
| `remote-desktop-commander` | `1.1.41` | Desktop Commander |  | Use files, terminal and processes on your own computers from Antigravity, through Desktop Commander's hosted remote MCP server. |
| `res-ipsa` | `1.0.0-agy.19283be6` | Res Ipsa Limited |  | Research and note up New Zealand case law and legislation, read judgment text, and search persuasive England & Wales authority. A Res Ipsa account is required. |
| `scandit-sdk` | `1.1.8` | Scandit |  | Skills for integrating the Scandit Data Capture SDK: product selection, docs and implementation guides for barcode scanning, ID capture and smart label capture. |
| `scriptivox` | `1.2.2` | Scriptivox |  | Transcribe meetings, interviews, podcasts and videos in 119 languages, then write minutes, show notes and subtitles from the transcripts. |
| `semrush` | `1.0.0` | Semrush Inc. | Marketing, Productivity | SEO workflows on live Semrush data: keyword research, site audits, backlinks, competitor, traffic and market analytics, PPC, and AI brand visibility. |
| `sentinelone-purple-mcp` | `0.7.0` | SentinelOne |  | Query your SentinelOne Singularity Console from Antigravity through a self-hosted, read-only Purple AI MCP server. Requires an active console deployment, your console URL, and an API token. |
| `sentry` | `1.4.6` | Sentry |  | Set up Sentry monitoring, investigate production errors, and configure alerts and releases with expert skills and live context from your Sentry projects. |
| `sinch` | `0.5.14` | Sinch |  | Antigravity CLI plugin for Sinch: Conversation API (SMS, RCS, WhatsApp), Voice, Verification, Fax, Numbers, 10DLC, Email (Mailgun, Mailjet), and more |
| `smarter-drafter` | `1.0.3` | Smarter Drafter |  | Draft client-ready legal documents through natural conversation. Every document is generated deterministically from your firm's approved precedents in Smarter Drafter. |
| `soc` | `1.1.0` |  |  | Triage Exabeam New-Scale alerts and cases end to end: gather the evidence, map MITRE, reach a verdict, and record it behind an approval step. |
| `solve-eu` | `1.0.0-agy.532502bd` | Solve Intelligence |  | Search patent publications and non-patent literature, check patent status, and look up patent law and standards with Solve Intelligence. |
| `solve-us` | `1.0.0-agy.34b563e3` | Solve Intelligence |  | Search patent publications and non-patent literature, check patent status, and look up patent law and standards with Solve Intelligence. |
| `sonarqube` | `2.7.0` | Sonar |  | SonarQube is the AI code quality and security verification platform used by millions of developers to catch bugs, vulnerabilities, and leaked secrets. This plugin enforces those standards in the agent coding loop: 7,500+ distinct issue type |
| `spacefast` | `0.10.0` | Automattic Inc. | Developer Tools | Turn an idea into a website, dashboard, report, or small web tool you can share. Build it in chat or bring your own work, and publish it with Spacefast. |
| `subframe` | `1.2.12` | Subframe |  | Design pages, components, and snippets in Subframe, a visual design tool built on HTML and CSS. Find inspiration in real websites and manage your theme and tokens. |
| `supabase` | `0.1.17-agy.a224d9f1` | Supabase | Databases | Official Supabase plugin for Antigravity with Supabase skills and MCP access for project management, database work, auth, storage, and Postgres best practices. |
| `superpowers` | `7.0.2-agy.a9b6a98c` | Jesse Vincent | Developer Tools | Make your coding agent a better engineer |
| `syntheia` | `1.0.0-agy.40f3ba67` | Syntheia |  | Ask questions across your contracts and get answers quoted from the clause text, find provisions, and redline documents in your Syntheia workspace. |
| `tavily` | `2.4.2-agy.263ff8c8` | Tavily |  | Web search, content extraction, website crawling, URL discovery, and deep research for Antigravity via Tavily's hosted MCP server and skills. |
| `testmu-ai` | `1.2.1` | TestMu AI |  | Run, debug and triage tests on the TestMu AI cloud, plus Kane CLI for browser and mobile test automation and Rook CLI for testing AI agents. |
| `tiiny-host` | `1.0.0` | Tiiny Labs Limited |  | Publish files made with Antigravity as live websites on Tiiny Host with a shareable link, and list, update or delete your Tiiny Host sites. |
| `tolstoy` | `1.0.0` | Tolstoy |  | Create images and videos from your store's products, manage your media library and read store analytics with Tolstoy. |
| `trellis-law` | `1.0.1` | Trellis Research |  | Direct access to the US state trial court system, enabling legal research and insights on cases, verdicts, judges, attorneys, motions, litigation trends, and more - all grounded and sourced from trial court data and documents. |
| `trello` | `0.1.0-agy.72a6e8e5` | Atlassian |  | Official Trello plugin with the Trello MCP server and a skill for boards, lists, cards, checklists, Inbox, and Planner. |
| `tripo-3d` | `0.1.0-agy.7958d62b` | VAST |  | Generate and edit 3D models from text or images, including texturing, segmentation, rigging and animation, for games, apps and 3D printing with the Tripo API. |
| `unity` | `0.1.10-beta` | Unity Technologies |  | Unity's official plugin for Antigravity, with curated skills for game development, monetization, and performance optimization. |
| `vasara` | `1.0.1-agy.7a200328` | Vasara |  | Reliable Polish, Lithuanian and EU legal sources – legal acts and court rulings, including ECJ rulings, plus ECHR case law. Every result has a link your agent can cite. |
| `vercel-plugin` | `0.57.0-agy.1246ba50` | Vercel |  | Build and deploy web apps and AI agents on Vercel with skills for Next.js, AI SDK, and cloud services, plus the official Vercel MCP server. |
| `virustotal` | `0.1.1` | VirusTotal |  | Investigate files, URLs, domains and IP addresses with VirusTotal threat intelligence, analysis and submission recovery. |
| `whenever` | `0.1.0-agy.22e6df8a` | Wix.com Ltd. |  | Build and manage Whenever workflow automations from Antigravity: write and save workflows, turn them on, and read the results of past runs. |
| `whywontai` | `1.0.0` | MVR Capital Holdings LLC |  | See what GPTBot, ClaudeBot, PerplexityBot and other AI crawlers get from a website. Skills and a remote MCP server for robots.txt checks, AI visibility scans and agent directory listings. |
| `wispr-flow` | `1.0.0` | Wispr Flow | Productivity | Search and read your Wispr Flow meeting notes, transcripts, scratchpad notes, and calendar events. Read-only access to your own account. |
| `wix` | `1.41.10-agy.e64c31cb` | Wix | Developer Tools | Build Wix apps and headless sites, and manage Wix stores, bookings, CMS and more, with Wix CLI skills and the official Wix MCP server. |
| `wixel` | `1.0.0-agy.a97712b8` | Wix |  | Create images, logos, slide decks, videos, ads, game art and documents with Wixel, the AI design studio by Wix, without leaving your editor. |
| `wordpress` | `1.0.0` | Automattic Inc. |  | Build, publish, and manage WordPress.com and Jetpack-connected sites. Draft posts, edit blocks, check traffic stats, moderate comments, and manage plugins. |
| `zapier` | `1.2.0-agy.8889deaf` | Zapier | Productivity | Automate workflows across 10,000+ apps. Run one-off actions or build automations for YouTube, Instagram, Gmail, Facebook Pages, LinkedIn, Slack, Pinterest. |
| `zoho-bigin` | `1.0.0-agy.04426f5e` | Zoho Corporation |  | Manage your Bigin CRM from Antigravity: review pipelines, find contacts and deals, log calls, plan follow-ups, and email customers. |
| `zoho-crm-plugin` | `1.0.0-agy.c45869e1` | Zoho Corporation |  | Build on Zoho CRM v8: REST API, Deluge functions, ClientScript, widgets, COQL and connections, with live CRM data through your Zoho MCP server. |
| `zoho-desk-antigravity` | `1.0.0-agy.e1bd7c6c` | Zoho Desk | Productivity | Zoho Desk plugin for Antigravity. Review, prioritize, and update Zoho Desk tickets directly from Antigravity through Zoho Desk MCP and includes a Ticket Prioritization Agent for triage and priority updates. |
| `zoho-projects` | `0.1.0-agy.f500c340` | Zoho Projects |  | Connect Zoho Projects to Antigravity to turn tasks and issues into working code. Access project context, investigate bugs, and update work items as you develop. |
| `zohobooks-antigravity` | `1.0.0-agy.1ea267ed` | Zoho Corporation |  | Run Zoho Books from Antigravity: invoicing, bills, banking, journals, projects, items, taxes, customization and automation. |

---

## 4. Esquemas MCP cacheados localmente en `~/.gemini/antigravity-cli/mcp/` (no activos hoy)

Además de los 16 MCPs activos y los 14 con error documentados en [`GALERIA-HABILIDADES-Y-MCP-2027-01-01.md`](./GALERIA-HABILIDADES-Y-MCP-2027-01-01.md), existen **11 carpetas de esquemas MCP** previas (16-dic-2026) que no están conectadas actualmente:

| Servidor MCP cacheado | Archivos de esquema | Uso típico |
|---|---:|---|
| `chrome-devtools-mcp` | 37 | Depuración/automatización Chrome DevTools |
| `heroku` | 35 | Apps, dynos y despliegue en Heroku |
| `notion-mcp-server` | 24 | Páginas, bases de datos y documentación en Notion |
| `alloydb-postgresql` | 19 | Consultas y administración de AlloyDB PostgreSQL |
| `pinecone-mcp-server` | 13 | Índice y búsqueda vectorial en Pinecone |
| `genkit-mcp-server` | 10 | Desarrollo y trazas con Firebase Genkit |
| `cloudrun` | 8 | Servicios y despliegue en Google Cloud Run |
| `gopls-mcp-server` | 8 | Análisis semántico Go (requiere `go`, hoy ausente) |
| `locofy` | 7 | Conversión diseño → código UI |
| `google-home-developer` | 6 | Documentación/diagnóstico Google Home, Matter, OpenThread |
| `perplexity-ask` | 1 | Búsqueda/preguntas vía API de Perplexity (requiere API key) |

---

## 5. Catálogo MCP de Cascade (Windsurf)

**Cascade** (agente de Windsurf / Codeium) consume servidores MCP mediante su tienda integrada o el archivo `~/.codeium/windsurf/mcp_config.json` (en builds Cortex/Devin también `~/.config/devin/mcp_config.json`).

**Servidores principales del catálogo Cascade / Windsurf:**
- **Filesystem** (`@modelcontextprotocol/server-filesystem`) — lectura/escritura controlada de carpetas locales.
- **GitHub** (`@modelcontextprotocol/server-github`) — repos, issues, PRs y búsqueda de código (requiere `GITHUB_PERSONAL_ACCESS_TOKEN`).
- **Playwright** — automatización y pruebas de navegador.
- **Supabase / PostgreSQL** — introspección de esquemas y consultas SQL.
- **Snyk** — escaneo de seguridad/vulnerabilidades en dependencias y código.
- **Context7 / DevDocs** — recuperación de documentación actualizada por versión de librería.

**Buena práctica aplicable también a Antigravity:** pasar credenciales únicamente por bloque `"env"` (`${env:VAR}`), refrescar tras editar y **no activar decenas de servidores a la vez** para evitar degradación del agente por sobrecarga de herramientas.

---

## 6. Catálogos universales y específicos para otros modelos y agentes

### 6.1. Catálogos universales de servidores MCP
| Catálogo | URL / Referencia | Tipo | Para qué sirve |
|---|---|---|---|
| **Official MCP Registry** | `https://registry.modelcontextprotocol.io` · `modelcontextprotocol/registry` | Registro oficial | Mapa centralizado de metadatos y descubrimiento de servidores MCP verificados |
| **Official Reference Servers** | `github.com/modelcontextprotocol/servers` | Implementaciones base | Servidores de referencia: `filesystem`, `git`, `memory`, `sequential-thinking`, `time`, `fetch` |
| **MCP.so** | `https://mcp.so` | Directorio comunitario | Gran catálogo de servidores y clientes MCP con guías de instalación |
| **Smithery** | `https://smithery.ai` | Registro y plataforma | Descubrimiento, estadísticas de uso y snippets de configuración |
| **Awesome MCP Servers** | `github.com/appcypher/awesome-mcp-servers` (y forks) | Lista curada PR | Servidores categorizados por dominio (BD, cloud, dev tools, archivos) |

### 6.2. Catálogos universales de Agent Skills (`SKILL.md`)
| Catálogo | URL / Referencia | Compatibilidad | Advertencia de seguridad |
|---|---|---|---|
| **skills.sh** (Vercel) | `https://skills.sh` (`npx skills add`) | +20 agentes (Claude Code, Codex, Cursor, Windsurf, OpenCode, etc.) | **Sin curación previa:** revisar siempre `SKILL.md` y scripts antes de instalar |
| **Awesome Agent Skills / Agentic Awesome Skills** | `awesomeskill.ai` · `sickn33/agentic-awesome-skills` | Multi-agente (`SKILL.md` portable) | Revisar origen y licencia; no ejecutar scripts ciegamente |
| **Directorio estándar compartido** | `~/.agents/skills/` y `.agents/skills/` | Universal (carga progresiva de metadatos) | Reduce saturación de contexto al cargar el cuerpo solo cuando aplica |

### 6.3. Catálogos específicos por modelo / IDE / CLI
| Agente / Plataforma | Ruta o catálogo | Notas de interoperabilidad |
|---|---|---|
| **Google Antigravity (`agy`)** | `antigravity-plugins-official` (39) · `antigravity-plugins-partners` (138) · `~/.gemini/config/mcp_config.json` | 177 plugins indexados en [`catalogo-antigravity-marketplace-177.tsv`](./catalogo-antigravity-marketplace-177.tsv) |
| **Claude Code** | `anthropics/claude-plugins-official` · `anthropics/knowledge-work-plugins` · `~/.claude/plugins/` | 315 curados + 8,360 en directorio indexados en nuestros TSVs; `jarvis_mcp` ya conectado |
| **OpenCode** | `.opencode/skills/` · `opencode.ai` | Carga progresiva de `SKILL.md`; hoy con cuota gratuita agotada y servicio detenido (`PID 8418`) |
| **OpenAI Codex** | `.agents/skills/` · plugins de Codex | Hoy al 0 % de cuota free (reset en ~22 días) |
| **Gemini CLI** | Extensiones de Gemini CLI + MCP estándar | Compatible con `SKILL.md` compartidos en `~/.agents/skills/` |
| **Cursor** | `.cursor/mcp.json` | Cliente MCP estándar + skills compartidos |
| **Cline / Roo Code (VS Code)** | Tienda/config MCP integrada de VS Code | Ejecución autónoma con herramientas MCP |
| **Zed** | Extensiones MCP nativas (`mcp:<server>:<tool_name>`) | Permisos granulares por herramienta |

---

## 7. Criterios para elegir e instalar desde este catálogo (respetando las normas)

1. **Prioridad de instalación bajo demanda:** elegir solo el plugin o MCP necesario para la tarea actual (evitar saturar los 3.7 GiB de RAM y la ventana de contexto).
2. **Instalación por vía oficial:** en Antigravity App usar **Customizations → Marketplace** (para MCPs integrados de AntiGem: **Settings → Antigravity → MCP Servers** y **Settings → Claude Code → MCP**).
3. **Auditoría obligatoria antes de terceros:** en catálogos abiertos (`skills.sh`, `mcp.so`, GitHub comunitario), inspeccionar `SKILL.md`, permisos, scripts y commits revisados antes de habilitarlos.
4. **Cumplimiento Norma 2:** usar este catálogo como **referencia de herramientas y documentación**; nunca importar bibliotecas externas en nuestras herramientas de trabajo propias escritas en C/C++/Rust.
5. **Trazabilidad:** cada nueva instalación o habilitación verificada se anota con fecha en [`GALERIA-HABILIDADES-Y-MCP-2027-01-01.md`](./GALERIA-HABILIDADES-Y-MCP-2027-01-01.md) y se sincroniza en GitHub y GitLab.
