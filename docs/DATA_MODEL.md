# Data Model Specification — ATLAS SHIFT 2.0

## Overview
This document defines the data structures for the new Rust-based ATLAS SHIFT 2.0 application. All tables and schemas are designed for SQLite local storage with possible IndexedDB equivalent structures for the Tauri frontend.

---

## Database Schema

### Table: employees
```sql
CREATE TABLE employees (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  personnel_number TEXT UNIQUE NOT NULL,
  national_id TEXT UNIQUE,
  mobile TEXT,
  first_name TEXT NOT NULL,
  last_name TEXT NOT NULL,
  job_title TEXT,
  employment_type TEXT NOT NULL DEFAULT 'shift_work',  -- 'shift_work' or 'day_work'
  base_location TEXT,  -- Base/organization location
  assigned_location TEXT,  -- Current assigned workplace
  status TEXT NOT NULL DEFAULT 'working',  -- 'working', 'leave', etc.
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  notes TEXT,
  phonebook_id INTEGER,  -- FK to phonebook contacts
  FOREIGN KEY (phonebook_id) REFERENCES phonebook_contacts(id)
);
```

### Table: phonebook_contacts
```sql
CREATE TABLE phonebook_contacts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  personnel_number TEXT UNIQUE,
  national_id TEXT UNIQUE,
  mobile TEXT UNIQUE,
  full_name TEXT,
  linked_employee_id INTEGER,  -- FK to employees if exists
  status TEXT DEFAULT 'pending',  -- 'pending' until user completes
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  notes TEXT
);
```

### Table: mission_types
```sql
CREATE TABLE mission_types (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  description TEXT,
  color_code TEXT,  -- For UI display
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: missions
```sql
CREATE TABLE missions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  mission_type_id INTEGER,  -- FK to mission_types
  description TEXT,
  start_date TEXT NOT NULL,  -- ISO date
  end_date TEXT,
  location TEXT,  -- Hierarchical: zone/city/center/sub-location
  responsible_person_id INTEGER,  -- FK to employees
  participants TEXT,  -- JSON array of employee IDs
  priority TEXT,  -- Configurable priority levels
  status TEXT DEFAULT 'pending',  -- 'pending', 'in_progress', 'completed', etc.
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now')),
  notes TEXT
);
```

### Table: leave_types
```sql
CREATE TABLE leave_types (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  description TEXT,
  color_code TEXT,
  accrual_rules TEXT,  -- JSON if needed
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: leaves
```sql
CREATE TABLE leaves (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  employee_id INTEGER,  -- FK to employees
  leave_type_id INTEGER,  -- FK to leave_types
  start_date TEXT NOT NULL,  -- ISO date
  end_date TEXT NOT NULL,  -- ISO date
  registration_date TEXT,  -- When leave was registered
  description TEXT,
  status TEXT NOT NULL DEFAULT 'pending',  -- 'draft', 'pending_approval', 'approved', 'rejected', 'cancelled'
  reminder_days INTEGER,  -- Configurable return reminder
  approved_at TEXT,
  approved_by INTEGER,  -- FK to employees
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: vehicles
```sql
CREATE TABLE vehicles (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  vehicle_type TEXT NOT NULL,  -- Configurable: truck, sedan, etc.
  organizational_plate TEXT,
  police_plate TEXT UNIQUE,
  status TEXT NOT NULL DEFAULT 'operational',  -- 'operational', 'in_service', 'in_repair', 'out_of_service'
  current_location TEXT,  -- Hierarchical location
  current_odometer REAL DEFAULT 0,  -- Latest reading
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: odometer_history
```sql
CREATE TABLE odometer_history (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  vehicle_id INTEGER,  -- FK to vehicles
  odometer_value REAL NOT NULL,
  recorded_date TEXT NOT NULL DEFAULT (datetime('now')),
  recorded_km INTEGER,
  notes TEXT,
  FOREIGN KEY (vehicle_id) REFERENCES vehicles(id)
);
```

### Table: service_records
```sql
CREATE TABLE service_records (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  vehicle_id INTEGER,  -- FK to vehicles
  service_type TEXT NOT NULL,  -- 'oil_change', 'periodic', etc.
  date TEXT NOT NULL,  -- ISO date
  odometer_at_service REAL,
  cost REAL,
  description TEXT,
  next_service_km REAL,
  next_service_date TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  FOREIGN KEY (vehicle_id) REFERENCES vehicles(id)
);
```

### Table: fuel_records
```sql
CREATE TABLE fuel_records (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  vehicle_id INTEGER,  -- FK to vehicles
  date TEXT NOT NULL,  -- ISO date/time
  odometer_at_fuel REAL,
  amount REAL NOT NULL,
  cost REAL,
  description TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  FOREIGN KEY (vehicle_id) REFERENCES vehicles(id)
);
```

### Table: locations
```sql
CREATE TABLE locations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,  -- Zone, city, center, sub-location
  parent_id INTEGER,  -- FK to locations.self for hierarchical
  level INTEGER NOT NULL DEFAULT 1,  -- 1=zone, 2=city, 3=center, 4=sub-location
  type TEXT,  -- 'zone', 'city', 'center', 'sub-location'
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  FOREIGN KEY (parent_id) REFERENCES locations(id)
);
```

### Table: sensor_types
```sql
CREATE TABLE sensor_types (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,  -- 'CO', 'O2', 'LEL', 'H2S'
  description TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: gas_detectors
```sql
CREATE TABLE gas_detectors (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  serial_code TEXT UNIQUE NOT NULL,
  name TEXT,
  status TEXT NOT NULL DEFAULT 'healthy',  -- 'healthy', 'calibration', 'repair', 'out_of_service'
  sensor_types TEXT,  -- JSON array of sensor type IDs
  deployment_location TEXT,  -- Can be: 'vehicle', 'unit', 'center', 'person', 'text'
  deployment_location_ref INTEGER,  -- FK to location, vehicle, employee, or text stored separately
  deployed_at TEXT,  -- ISO date
  calibration_status TEXT DEFAULT 'not_calibrated',  -- 'not_calibrated', 'in_progress', 'completed', 'expired'
  last_calibration_date TEXT,  -- ISO date
  next_calibration_due TEXT,  -- ISO date + remaining days
  deployment_details TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: gas_detector_history
```sql
CREATE TABLE gas_detector_history (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  detector_id INTEGER,  -- FK to gas_detectors
  old_location TEXT,
  new_location TEXT,
  old_status TEXT,
  new_status TEXT,
  old_calibration_status TEXT,
  new_calibration_status TEXT,
  changed_at TEXT NOT NULL DEFAULT (datetime('now')),
  reason TEXT,
  FOREIGN KEY (detector_id) REFERENCES gas_detectors(id)
);
```

### Table: logs
```sql
CREATE TABLE logs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  entity_type TEXT NOT NULL,  -- 'employee', 'vehicle', 'gas_detector', etc.
  entity_id INTEGER NOT NULL,
  action_type TEXT NOT NULL,  -- 'create', 'update', 'status_change', 'location_change', etc.
  details TEXT,  -- JSON with change details
  timestamp TEXT NOT NULL DEFAULT (datetime('now')),
  FOREIGN KEY (entity_id) REFERENCES entities(entity_id)
);
```

### Table: note_types
```sql
CREATE TABLE note_types (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,  -- 'administrative_letter', 'purchase_request', etc.
  description TEXT,
  color_code TEXT,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: notes
```sql
CREATE TABLE notes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  type_id INTEGER,  -- FK to note_types
  description TEXT,
  registration_date TEXT NOT NULL DEFAULT (datetime('now')),
  action_date TEXT,
  responsible_person_id INTEGER,  -- FK to employees
  status TEXT DEFAULT 'open',  -- Configurable statuses
  deadline_days INTEGER,
  deadline_date TEXT,
  priority TEXT DEFAULT 'normal',
  attached_files TEXT,  -- JSON array of file paths/names
  FOREIGN KEY (type_id) REFERENCES note_types(id),
  FOREIGN KEY (responsible_person_id) REFERENCES employees(id)
);
```

### Table: note_comments
```sql
CREATE TABLE note_comments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  note_id INTEGER,  -- FK to notes
  person_id INTEGER,  -- FK to employees
  comment TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  action_taken TEXT,
  status_change TEXT,
  deadline TEXT,
  FOREIGN KEY (note_id) REFERENCES notes(id),
  FOREIGN KEY (person_id) REFERENCES employees(id)
);
```

### Table: note_attachments
```sql
CREATE TABLE note_attachments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  note_id INTEGER,  -- FK to notes
  file_path TEXT NOT NULL,  -- Relative path in app storage
  file_name TEXT,
  file_type TEXT,  -- 'image', 'text', 'word', 'pdf'
  uploaded_at TEXT NOT NULL DEFAULT (datetime('now')),
  FOREIGN KEY (note_id) REFERENCES notes(id)
);
```

### Table: notifications
```sql
CREATE TABLE notifications (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  entity_type TEXT NOT NULL,  -- 'vehicle', 'gas_detector', 'leave', 'note'
  entity_id INTEGER NOT NULL,
  title TEXT NOT NULL,
  message TEXT NOT NULL,
  type TEXT NOT NULL,  -- 'info', 'warning', 'reminder'
  related_date TEXT,  -- Date the notification relates to
  is_read BOOLEAN DEFAULT FALSE,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  FOREIGN KEY (entity_id) REFERENCES entities(entity_id)
);
```

### Table: menu_configurations
```sql
CREATE TABLE menu_configurations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  menu_name TEXT NOT NULL UNIQUE,
  display_name TEXT NOT NULL,
  is_active BOOLEAN DEFAULT TRUE,
  sort_order INTEGER DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: list_configurations
```sql
CREATE TABLE list_configurations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  section_name TEXT NOT NULL,  -- e.g., 'employees', 'missions', etc.
  sort_field TEXT,
  sort_direction TEXT DEFAULT 'asc',
  filter_fields TEXT,  -- JSON with filter settings
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

### Table: dashboard_configurations
```sql
CREATE TABLE dashboard_configurations (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id INTEGER,  -- Could be the current user/workstation
  layout_config TEXT NOT NULL,  -- JSON with card positions/sizes
  theme TEXT DEFAULT 'default',
  is_active BOOLEAN DEFAULT TRUE,
  created_at TEXT NOT NULL DEFAULT (datetime('now')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
```

---

## Configuration Tables

### Shift Patterns
- Pre-configured patterns for 12-hour shifts
- Day template patterns
- Compression patterns

### Leave Workflow Statuses
- 'draft'
- 'pending_approval'
- 'approved'
- 'rejected'
- 'cancelled'

### Notification Types
- Vehicle service overdue
- Gas detector calibration due
- Leave return reminder
- Note action required
- etc.

### Priority Levels
- Configurable per module

---

## Key Data Relationships

1. **Employee ↔ Leave**: One employee has many leaves; each leave belongs to one employee
2. **Employee ↔ Mission**: Employees participate in missions (many-to-many via participants)
3. **Employee ↔ Leave**: Leave assigned to employee
4. **Vehicle ↔ Odometer History**: One vehicle has many odometer records
5. **Vehicle ↔ Service Records**: One vehicle has many service records
6. **Vehicle ↔ Fuel Records**: One vehicle has many fuel records
7. **Gas Detector ↔ History**: One detector has many history entries
8. **Note ↔ Comments**: One note has many comments
9. **Note ↔ Attachments**: One note has many attachments
10. **Phonebook ↔ Employee**: Auto-linked by personnel number, national ID, or mobile; deleting employee never deletes contact
11. **Menu Config → Modules**: Menu configuration controls visible sections
12. **Dashboard Layout → User**: Each user can have custom dashboard layout

---

## IndexedDB Equivalent Structures

Since the original app uses IndexedDB with localStorage fallback, equivalent structures in the Rust/Tauri app will use SQLite as the primary store but may mirror these schemas for the frontend to use via a Rust-backed API.

---

## Migration from Original Application

When migrating existing data from the JavaScript/IndexedDB version:

1. Export existing IndexedDB data to JSON/CSV
2. Map existing fields to new schemas
3. Preserve all historical data (don't overwrite with defaults)
4. Handle status migrations (e.g., old "pending" → new "pending_approval")
5. Maintain referential integrity for relationships
6. Generate migration report

---

*This data model will be refined as implementation progresses and features are validated against the original application's actual behavior.*