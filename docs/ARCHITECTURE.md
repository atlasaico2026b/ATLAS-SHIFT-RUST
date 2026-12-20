# Architecture Specification — ATLAS SHIFT 2.0

## Overview
This document defines the technical architecture for the Rust-based ATLAS SHIFT 2.0 application, designed for Windows desktop deployment with full offline capability.

---

## Architecture Decision Record (ADR-001)

### Status: Proposed

### Context
The original ATLAS SHIFT application is a JavaScript-based PWA running in the browser, using IndexedDB for data storage. We need to rebuild this as a native desktop application while preserving all functionality.

### Decision
We will use **Tauri 2** as the desktop framework with:
- **Rust backend**: Business logic, data access, SQLite database
- **TypeScript/HTML/CSS frontend**: UI rendering with Persian/RTL support
- **SQLite** as the local database engine

### Options Considered

#### Option 1: Pure Web-based Rewrite (Electron)
- Stack: Electron + TypeScript + IndexedDB/SQLite
- Pros: Familiar web stack, easy to port existing code
- Cons: Large bundle size, performance issues, security concerns

#### Option 2: Tauri 2 with Rust Backend (SELECTED)
- Stack: Tauri 2 + Rust core + TypeScript frontend + SQLite
- Pros: Smaller bundle, better performance, native Windows integration, secure
- Cons: Steeper learning curve for Rust

#### Option 3: Pure Rust GUI (egui/taigui)
- Stack: Pure Rust GUI framework
- Pros: Native look, no web runtime
- Cons: Would need to completely rewrite UI, Persian/RTL support uncertain

### Decision Outcome
**Tauri 2** is selected because:
1. Allows gradual migration from existing web UI
2. Native Windows desktop deployment
3. Excellent Persian/RTL support via web technologies
4. Secure architecture with Rust backend
5. SQLite provides robust local storage
6. Smaller bundle sizes than Electron

---

## System Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                        ATLAS SHIFT 2.0                               │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  ┌─────────────────┐    ┌──────────────────┐    ┌────────────────┐  │
│  │   TypeScript    │    │     Rust Core    │    │    SQLite      │  │
│  │   Frontend      │◄──►│   (Business      │◄──►│   (Persistent  │  │
│  │   (HTML/CSS)    │    │    Logic & API)  │    │    Storage)    │  │
│  └─────────────────┘    └──────────────────┘    └────────────────┘  │
│         │                           │                     │          │
│         │                           │                     │          │
│  ┌─────────────────┐                 │                ┌───────────┐  │
│  │  Tauri Bridge  │◄────────────────┴────────────────►│   Rust    │  │
│  │   Commands     │              FFI               │  Engine   │  │
│  └─────────────────┘                               └───────────┘  │
│         │                                                    │      │
│  ┌─────────────────┐                               ┌───────────┐  │
│  │  Windows IPC    │                               │   Native  │  │
│  │   (Tauri FFI)   │                               │  Features │  │
│  └─────────────────┘                               └───────────┘  │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Layer Breakdown

### 1. Presentation Layer (Frontend)
- **Technology**: TypeScript, HTML5, CSS3, Web Components
- **Features**:
  - Persian/rtl layout using CSS logical properties
  - Responsive design for different screen sizes
  - Web font fallback for Persian characters
  - Component-based architecture

### 2. Application Layer (Tauri Bridge)
- **Technology**: Tauri 2 command system
- **Purpose**: Type-safe communication between frontend and Rust backend
- **Commands** (examples):
  - `employee_list(): Employee[]`
  - `employee_create(data: EmployeeInput): Result<Employee, Error>`
  - `employee_update(id: number, data: Partial<EmployeeInput>): Result<Employee, Error>`
  - `employee_delete(id: number): Result<void, Error>`
  - Similar for all modules

### 3. Business Logic Layer (Rust Core)
- **Technology**: Rust, async/await, Serde for serialization
- **Modules**:
  - `crud` - Create/Read/Update/Delete operations
  - `validation` - Data validation logic
  - `calculation` - Date calculations (Jalali calendar)
  - `exports` - Word/CSV/Excel/PDF generation
  - `backup` - Import/export/backup/restore
  - `notifications` - Notification generation
  - `calendar` - Shift scheduling, leave calculations
  - `reports` - Report generation

### 4. Data Access Layer (SQLite)
- **Technology**: SQLite with rusqlite or sqlx
- **Features**:
  - Full ACID compliance
  - JSON1 extension for JSON fields
  - Foreign key constraints
  - Indexed queries for performance
  - WAL mode for concurrent reads

---

## Directory Structure

```
C:\ATLAS-SHIFT-RUST\
├── src/                          # Rust source code
│   ├── lib.rs                    # Library entry point
│   ├── commands/                  # Tauri command handlers
│   │   ├── employee.rs
│   │   ├── mission.rs
│   │   ├── leave.rs
│   │   ├── vehicle.rs
│   │   ├── gas_detector.rs
│   │   ├── note.rs
│   │   ├── report.rs
│   │   └── setting.rs
│   ├── models/                    # Data models (serde structs)
│   │   ├── employee.rs
│   │   ├── mission.rs
│   │   ├── leave.rs
│   │   └── ...
│   ├── database/                  # SQLite operations
│   │   ├── migrations/
│   │   ├── schema.sql
│   │   └── connection.rs
│   ├── services/                  # Business logic services
│   │   ├── validation.rs
│   │   ├── calculation.rs
│   │   ├── export.rs
│   │   ├── backup.rs
│   │   └── notification.rs
│   └── utils/                     # Utility functions
│       ├── jalali.rs              # Jalali calendar utilities
│       └── helpers.rs
│
├── src-tauri/                     # Tauri configuration
│   ├── tauri.conf.json
│   └── icons/
│
├── web/                           # Frontend source (TypeScript)
│   ├── index.html
│   ├── index.ts
│   ├── styles/
│   │   ├── tokens.css             # Design tokens (colors, spacing)
│   │   └── main.css
│   ├── components/                # Web Components
│   │   ├── DashboardCard.ts
│   │   ├── EmployeeList.ts
│   │   ├── MissionForm.ts
│   │   └── ...
│   ├── pages/                     # Page modules
│   │   ├── Dashboard.ts
│   │   ├── Employees.ts
│   │   └── ...
│   ├── services/                  # Frontend service layer (Tauri API calls)
│   │   └── api.ts
│   └── assets/                    # Icons, images
│
├── tests/                         # Test files
│   ├── unit/                      # Rust unit tests
│   ├── integration/               # Integration tests
│   └── e2e/                       # End-to-end tests (playwright)
│
├── demos/                         # Demo/test data
│   └── demo-data.json
│
├── dist/                          # Built application
│
├── Cargo.toml
├── Cargo.lock
├── package.json                   # Frontend dependencies
├── tsconfig.json
└── tauri.conf.json
```

---

## Data Flow Patterns

### Read Operations
1. Frontend requests data via Tauri command
2. Rust command handler processes request
3. Database query executed via SQLx
4. Results deserialized to Rust structs
5. Serde serialization to JSON
6. Tauri returns JSON to frontend
7. Frontend parses and updates UI

### Write Operations
1. User action triggers frontend event
2. Form data validated in frontend (basic)
3. Tauri command called with data
4. Rust validates data against schema
5. Database transaction begins
6. INSERT/UPDATE/DELETE query executed
7. Transaction committed
8. Success/failure returned to frontend
9. Frontend updates UI accordingly

---

## Persian/RTL Support Strategy

1. **HTML/CSS**: Use `dir="rtl"` on root element, CSS logical properties (`margin-inline-start`, etc.)
2. **Fonts**: Use web-safe Persian fonts (Tahoma, B Nazanin, etc.) with system fallbacks
3. **Numbers**: Display both Persian (۱۲۳) and ASCII (123) digits with toggle option
4. **Calendar**: Jalali calendar implementation in Rust backend, Persian month names

---

## Offline-First Design

1. **All data stored locally**: SQLite database in app data directory
2. **No external APIs**: All functionality works without internet
3. **Service worker equivalent**: Tauri's offline-first architecture
4. **Backup/Restore**: Native file system access for import/export

---

## Security Considerations

1. **SQLite file permissions**: Restricted to user account
2. **No runtime eval**: No `eval()` or remote code execution
3. **Path traversal protection**: Validated file paths for attachments
4. **Input validation**: All data validated at Rust boundary
5. **CSP policies**: Content Security Policy in HTML
6. **Tauri security**: Built-in security features (allowlist, csp)

---

## Performance Targets

1. **Cold start**: < 2 seconds
2. **List display**: < 500ms for 1000 records
3. **Search**: < 200ms with indexing
4. **Database size**: Optimize for large datasets
5. **Memory usage**: < 200MB idle

---

## Build Process

1. **Development**: `cargo tauri dev`
2. **Production**: `cargo tauri build`
3. **Preview**: `npm run build:preview` (static web version)

---

*This architecture will be refined as implementation begins and requirements are validated.*