# Migration Matrix — ATLAS SHIFT 2.0

## Overview
This document maps features from the original ATLAS SHIFT application (JavaScript/PWA) to the new Rust/Tauri implementation. It tracks implementation status, data compatibility, and any behavioral differences.

---

## Feature Mapping Table

| Original Module | Original File | Functionality | New Implementation | Status | Data Migration | Notes |
|-----------------|---------------|---------------|-------------------|--------|----------------|-------|
| Dashboard | app.js | Dashboard widgets, calendar, notifications | src/pages/Dashboard.ts + Rust backend | Pending | N/A | Modernized UI |
| Employees | modules.js | CRUD, search, filters, reports | src/commands/employee.rs | Pending | JSON export/import | Status workflow needs check |
| Missions | modules.js | CRUD, types, search, reports | src/commands/mission.rs | Pending | Same structure | |
| Leaves | modules.js | CRUD, types, statuses, calendar | src/commands/leave.rs | Pending | Status mapping: pending→pending_approval | |
| Vehicles | modules.js | CRUD, odometer, service, fuel, location | src/commands/vehicle.rs | Pending | Complex - history preserved | Location hierarchy |
| Gas Detectors | modules.js | CRUD, sensors, calibration, history | src/commands/gas_detector.rs | Pending | Calibration dates, history | |
| Notes | modules.js | CRUD, types, comments, attachments | src/commands/note.rs | Pending | Attachment paths | |
| Reports | modules.js | Export Word/Excel/CSV/PDF | src/services/export.rs | Partial | New export engine | |
| Settings | settings-tabs.js | Menus, themes, lists, dashboard | src/commands/settings.rs | Partial | Menu config migrated | |
| Maps | modules.js/provinces-map.js | Station locations, province map | TBD | Pending | GeoJSON data | |
| Shift Planner | design/shift-planner.js | Templates, assignment, calendar | TBD | Pending | Pattern-based | |
| Phonebook | design/contact-sync.js | Contacts, linking | src/commands/phonebook.rs | Pending | Phonebook separate | |
| Notifications | modules.js | Center, bell indicator | src/services/notification.rs | Pending | Status-driven | |
| Backup/Restore | modules.js | Scoped and full backup | src/services/backup.rs | Pending | Same JSON format | |
| Shift Calendar | modules.js | Calendar with leaves/missions | src/components/Calendar.ts | Pending | Jalali dates | |

---

## Data Structures Mapping

### Employee Data
| Field | Original (IndexedDB) | New (SQLite) | Migration Notes |
|-------|---------------------|--------------|-----------------|
| id | Auto-increment | Auto-increment | Match directly |
| personnelNumber | String | personnel_number | Camel→snake case |
| nationalId | String | national_id | Camel→snake case |
| mobile | String | mobile | Direct copy |
| firstName | String | first_name | Camel→snake case |
| lastName | String | last_name | Camel→snake case |
| jobTitle | String | job_title | Camel→snake case |
| employmentType | String | employment_type | Camel→snake case |
| baseLocation | String | base_location | Camel→snake case |
| assignedLocation | String | assigned_location | Camel→snake case |
| status | String | status | Verify values match |
| createdAt | Date | created_at | ISO format preserved |
| updatedAt | Date | updated_at | ISO format preserved |
| phonebookId | Number | phonebook_id | Relationship preserved |

### Leave Data
| Original Field | Notes |
|----------------|-------|
| leaveType | Map to leave_types table |
| startDate, endDate | ISO format preserved |
| status | 'pending' → 'pending_approval', 'approved' stays |
| approvalDate | New 'approved_at' field |
| reminderDays | Direct mapping |

### Vehicle Data
| Original Field | Notes |
|----------------|-------|
| type, plaque, status | Direct mapping |
| odometerEntries | Array → odometer_history table |
| serviceRecords | Array → service_records table |
| fuelRecords | Array → fuel_records table |

### Gas Detector Data
| Original Field | Notes |
|----------------|-------|
| sensorTypes | Array → JSON field 'sensor_types' |
| calibrationDates | Split into history table |
| deploymentLocation | Complex - may need location_id |

---

## Behavioral Differences

### 1. Data Validation
- **Original**: JavaScript-based validation in browser
- **New**: Rust-based validation with stricter type safety

### 2. Date Handling
- **Original**: Jalali date input, ISO storage in IndexedDB
- **New**: Rust backend handles Jalali conversion consistently

### 3. File Attachments
- **Original**: Browser File API with IndexedDB
- **New**: Tauri file system with local storage path

### 4. Performance
- **Original**: IndexedDB query performance varies by browser
- **New**: SQLite with WAL mode should be faster for large datasets

---

## Migration Script Requirements

A migration script must:

1. **Export existing data** from IndexedDB to JSON
   ```json
   {
     "employees": [...],
     "missions": [...],
     "leaves": [...],
     ...
   }
   ```

2. **Transform data**:
   - Field name conversions
   - Status value mappings
   - Date format normalization
   - Relationship preservation

3. **Import to SQLite**:
   - Batch inserts for performance
   - Transaction wrapping
   - Duplicate detection

4. **Generate migration report**:
   - Records migrated per table
   - Errors encountered
   - Data quality issues
   - Recommendations

---

## Backup/Restore Compatibility

The new backup system must:
1. Read old-format JSON backups
2. Convert to new internal format
3. Import into SQLite
4. Preserve file attachments
5. Report any incompatible records

---

*This matrix will be updated as implementation progresses. Each implemented module should have its row updated to "Completed" and any discovered issues noted.*