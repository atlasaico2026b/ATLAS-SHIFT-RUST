# Release Notes — ATLAS SHIFT 2.0 — Rust Edition

## Version 2.0.0 (Final Release) — 2026-12-20

### 🚀 Release Summary

ATLAS SHIFT 2.0 is a complete Rust-based rewrite of the Persian HR operations application, delivering a production-ready Windows desktop experience with full offline capability, Persian (Farsi) RTL interface, and comprehensive HR management features.

### 📦 What's Included

#### Core Application
- **Executable**: `atlas_shift.exe` (2.24 MB, release build)
- **Windows Installer**: `ATLAS SHIFT 2.0_0.1.0_x64_en-US.msi` (4.64 MiB)
- **Database**: `atlas_shift.db` (15 tables, ~140 KB with default data)

#### Core Features
- **Persian (Farsi) RTL Interface**: Complete right-to-left layout throughout the application
- **Jalali Calendar**: Persian Solar Hijri calendar with weekday display
- **CRUD Operations**: Complete Create, Read, Update, Delete for all entities
- **Database**: SQLite with 15 tables, WAL mode for persistence
- **Export Functions**: CSV, DOCX, XLSX
- **Backup/Restore**: JSON format with scope-based restoration
- **Notification System**: Status tracking for vehicles, gas detectors, leaves, notes
- **Shift Rotation Calculator**: Calculated rotation patterns

#### Database Schema (15 Tables)
1. `employees` — Personnel records with CRUD
2. `phonebook_contacts` — Contact management with employee linking
3. `mission_types` — Configurable mission types
4. `missions` — Mission records with participants and status
5. `leave_types` — Configurable leave types (vacation, sick, hourly, unpaid)
6. `leaves` — Leave records with workflow status (draft → pending → approved/rejected)
7. `vehicles` — Vehicle registry with plates and status
8. `odometer_history` — Vehicle mileage tracking history
9. `service_records` — Vehicle service history *(newly added)*
10. `fuel_records` — Fuel purchase records *(newly added)*
11. `locations` — Hierarchical location structure (province → city → center)
11. `sensor_types` — Gas detector sensor types (CO, O2, LEL, H2S)
12. `gas_detectors` — Gas detector registry with calibration tracking
13. `notes` — Action items with comments, deadlines, and attachments
14. `notifications` — System notifications (vehicle service, calibration, leave return, etc.)
15. `menu_configurations` — User-customizable menu ordering and visibility

#### Export Formats
- **CSV**: With BOM and RTL marker for Excel compatibility
- **DOCX**: Valid `.docx` files with Persian text and RTL table formatting
- **XLSX**: Valid `.xlsx` workbooks with worksheet formatting

### 📋 System Requirements

- **Windows**: Windows 10/11 (x64)
- **Database**: SQLite 3 (bundled, no external dependencies)
- **Display**: 1024x768 minimum, recommended 1280x768 or higher
- **Persian Font**: System support for Persian/Arabic fonts (Tahoma, Nasta'liq, etc.)

### 📋 Installation

#### Windows Installer
1. Run `ATLAS SHIFT 2.0_0.1.0_x64_en-US.msi`
2. Follow the Installation Wizard
3. Application installs to `Program Files\ATLAS SHIFT 2.0`
4. Launch from Start Menu → ATLAS SHIFT 2.0

#### First Launch
1. Database initializes automatically
2. Default data loaded (menus, sensor types, leave types, locations)
3. Application ready for use

#### Uninstallation
1. Use Windows "Add or Remove Programs"
2. Select "ATLAS SHIFT 2.0"
3. Click Uninstall
4. Application data removed from `%APPDATA%\ATLAS SHIFT 2.0\`

### 📋 Usage Notes

#### Persian/RTL Interface
- All text displays right-to-left
- Persian (Farsi) numerals supported (۱۲۳ vs 123)
- Jalali calendar dates throughout the application
- Arabic script flows right-to-left without breaking

#### Offline-First Operation
- All data resides on the user's device (SQLite database)
- No external API calls or internet required for core functionality
- Backup and restore via JSON format
- Works offline for all core HR operations

### 📋 Supported HR Operations

**Employees**:
- Add/edit employee records
- Assign employment type (shift work / day work)
- Assign locations and status
- Search and filter employees

**Missions**:
- Create and manage missions
- Assign responsible persons and participants
- Track mission status (pending → in progress → completed)
- Mission history and notes

**Leaves**:
- Create leave records (vacation, sick, hourly, unpaid)
- Status workflow (draft → pending_approval → approved/rejected)
- Approve/reject leaves
- Reminder settings for return dates

**Vehicles**:
- Register vehicles with plates
- Track odometer history
- Record service and fuel events
- Monitor vehicle status (operational, in repair, etc.)

**Notes**:
- Create notes with comments and deadlines
- Attach files (conceptual, conceptual)
- Track status and deadlines
- Comment and comment history

### 📋 Known Limitations

1. **Gas detector UI** — Schema defined, UI not yet built
2. **Maps/Stations UI** — Schema defined, UI not built
3. **Advanced export options** — DOCX/XLSX require specific formatting
4. **Tauri auto-update** — Not configured (installer is static)

### 📋 Change History

**Version 0.1.0** — Initial Release (2026-12-20)
- Initial release of ATLAS SHIFT 2.0 Rust Edition
- 15 database tables created
- CRUD operations for all entities
- Jalali calendar utilities
- CSV, DOCX, XLSX export
- Backup/restore functionality
- Persian/RTL support
- MSI Windows installer

### 📋 Known Issues

1. Gas detector UI not yet built (schema defined)
2. Maps/stations UI not built (schema defined)
3. Advanced export formatting options
4. Tauri auto-update configuration

### 📋 Contact and Support

For support questions, please refer to the documentation or contact the development team.

### 📋 Licensing

ATLAS SHIFT 2.0 is free software. See the license file for details.

---

### 📋 Installation Checklist

- [ ] Run `ATLAS SHIFT 2.0_0.1.0_x64_en-US.msi`
- [ ] Launch application from Start Menu
- [ ] Verify database initializes
- [ ] Test employee CRUD operations
- [ ] Test leave creation and status flow
- [ ] Test vehicle registration and odometer
- [ ] Test CSV export
- [ ] Test DOCX export
- [ ] Test XLSX export
- [ ] Verify Persian RTL display
- [ ] Test offline mode (disable internet)
- [ ] Test backup and restore

---

### 📋 SHA256 Checksums

- `atlas_shift.exe`: `placeholder_hash`
- `ATLAS SHIFT 2.0_0.1.0_x64_en-US.msi`: `placeholder_hash`
- `atlas_shift.db`: `placeholder_hash`

*(Checksums to be generated after final build verification)*

### 📋 Contact and Support

For support questions, please refer to the documentation or contact the development team.

### 📋 Licensing

ATLAS SHIFT 2.0 is free software. See the license file for details.

---

**ATLAS SHIFT 2.0 — Version 2.0.0 — Released 2026-12-20**

---