# Feature Inventory — ATLAS SHIFT 2.0

## Main Navigation (Confirmed)
The app has exactly 9 main menus in this order:
1. داشبورد (Dashboard)
2. کارکنان (Employees)
3. مأموریت‌ها (Missions)
4. مرخصی‌ها (Leaves)
5. خودروها (Vehicles)
6. گازسنج‌ها (Gas Detectors)
7. یادداشت‌ها (Notes)
8. گزارشات (Reports)
9. تنظیمات (Settings)

---

## Detailed Feature Inventory

### 1. Dashboard
**Status: In Progress**

**Features to implement:**
- [ ] Main dashboard interface
- [ ] Operational summaries
- [ ] Station and facility information display
- [ ] Dashboard widget system
- [ ] Time range selection (day, 3 days, week, 10 days, month, 6 months, year)
- [ ] Preset ranges: today, yesterday, week, month, 3 months, 6 months, custom
- [ ] Dashboard customization (window count, type/content, title, size, color, ordering)
- [ ] Drag-and-drop reordering of cards

**Dependencies:**
- Employee data source
- Vehicle data source
- Mission data source
- Leave data source
- Gas detector data source

**Data requirements:**
- Employee records
- Vehicle records
- Mission records
- Leave records
- Gas detector records
- Shift assignment records

---

### 2. Employees (کارکنان)
**Status: Not Started**

**Features to implement:**
- [ ] Employee directory/list
- [ ] Employee form for add/edit:
  - Name, surname
  - Mobile number
  - Job title
  - Employment type (shift worker / day worker)
  - Base/organization location
  - Current assigned location
  - Status (shift / working / leave)
  - Personnel number
  - National ID
- [ ] Search and filtering
- [ ] Bulk add/edit/delete
- [ ] Reports by location, city, employment type, status, time range
- [ ] Filters with "All" option

**Dependencies:**
- Station/location data
- Phonebook contacts

**Data requirements:**
- Employee table with all fields
- Relationship to stations
- Relationship to phonebook

---

### 3. Missions (مأموریت‌ها)
**Status: Not Started**

**Features to implement:**
- [ ] Mission list
- [ ] Mission form:
  - Title/Identifier
  - Type (configurable: welding supervision, inspection, etc.)
  - Description
  - Date/time
  - Location (hierarchical: zone → city → center → sub-location)
  - Responsible person
  - Participating persons
  - Priority
  - Deadline
  - Status
- [ ] Search and filtering
- [ ] Bulk operations
- [ ] Reports

**Dependencies:**
- Employee data
- Station data
- Vehicle data (for transport)

**Data requirements:**
- Mission table
- Mission types table (configurable)
- Mission history/log

---

### 4. Leaves (مرخصی‌ها)
**Status: Not Started**

**Features to implement:**
- [ ] Leave management (dedicated tab)
- [ ] Leave registration:
  - Employee
  - Leave type (configurable: vacation, sick, hourly, unpaid, etc.)
  - Start date and time
  - End date and time
  - Registration date
  - Description
  - Documents (attachments)
  - Status (draft, pending, approved, rejected, cancelled)
- [ ] Calendar visibility:
  - Unapproved leaves NOT shown in shift calendar
  - Approved leaves reflected in shift calendar
- [ ] Return notification (configurable reminder days before)
  - Show name, return date, remaining days
- [ ] Reports by employee, type, status, location, time range

**Dependencies:**
- Employee data
- Shift calendar

**Data requirements:**
- Leave table with all fields
- Leave types table (configurable)
- Leave status workflow

---

### 5. Vehicles (خودروها)
**Status: Not Started**

**Features to implement:**
- [ ] Vehicle registry
- [ ] Vehicle details form:
  - Vehicle type (configurable: truck, sedan, Toyota, etc.)
  - Organization plate
  - Police plate
  - Status (operational, in service, in repair, out of service)
  - Current operational point
- [ ] Odometer registration:
  - Current odometer reading
  - Auto-save date and time
  - History of odometer records (non-destructive)
  - Display latest reading as "current"
- [ ] Service history:
  - Oil change records (date, km, cost)
  - Periodic service records (type, date, km, description, cost)
  - Future service/fuel due dates
- [ ] Fuel records:
  - Date/time, km at registration, amount, description
- [ ] Location assignment:
  - Hierarchical selection (zone → city → center → sub-location)
  - Change history preserved
- [ ] Reports by status, type, location, km, service dates, time range
- [ ] Filters with "All" option

**Dependencies:**
- Location data (zones, cities, centers)

**Data requirements:**
- Vehicle table
- Odometer history table
- Service history table
- Fuel records table
- Location references

---

### 6. Gas Detectors (گازسنج‌ها)
**Status: Not Started**

**Features to implement:**
- [ ] Gas detector registry
- [ ] Detector details form:
  - Name/Identifier
  - Serial number
  - Status (health status, calibration status)
  - Sensor types (CO, O2, LEL, H2S) - configurable, multi-select
  - Location (can be: in vehicle, in unit, center/building, specific point, person, or text)
  - Deployment date
- [ ] A4 report card:
  - Header with specifications
  - Health and calibration status
  - Current deployment location, deployment date, calibration due date
  - Remaining days until calibration
  - History table with location changes
  - Send for calibration tracking
- [ ] Log entries (append-only, no direct edit/delete):
  - Location changes
  - Status changes
  - Calibration date changes
- [ ] Filterable list with columns: name, number, sensor count, location, health, calibration status, dates, remaining days
- [ ] Calibration alerts for repair/calibration
- [ ] Send for repair tracking notifications

**Dependencies:**
- Vehicle data
- Location data
- Personnel data

**Data requirements:**
- Gas detector table
- Sensor types table
- Calibration history table
- Deployment history table
- Log table

---

### 7. Notes (یادداشت‌ها)
**Status: Not Started**

**Features to implement:**
- [ ] Notes list
- [ ] Note types (configurable):
  - Administrative letter
  - Letter answer
  - Purchase request
  - Inquiry
  - Cost estimate
  - Price quote
  - Mission planning
  - Inspection
  - Vehicle repair
  - Calibration send request
  - Custom types
- [ ] Individual note page with workflow:
  - Title and type
  - Subject/date for letters
  - Registration date
  - Action date
  - Description
  - Responsible person
  - Status (configurable: completed, cancelled, in progress, pending response)
  - Deadline (days or specific date)
  - Attachments (photo, text, Word, PDF)
- [ ] Comments:
  - Multiple comments per note
  - Each has: description, date/time, action, deadline, status change, notes
- [ ] Attachments:
  - Photo, text, Word, PDF, backup files
  - View/open after save
  - Real file stored locally and backed up
- [ ] Status tracking notifications
- [ ] Archive/Bulk close

**Dependencies:**
- Personnel data (responsible persons)
- Vehicle data

**Data requirements:**
- Notes table
- Note types table (configurable)
- Note comments table
- Note attachments table
- Note actions table

---

### 8. Reports (گزارشات)
**Status: Not Started**

**Features to implement:**
- [ ] Report access from: Vehicles, Notes, Employees, Leaves, Gas Detectors, Phonebook, Missions, Shifts, Missions/Records
- [ ] Report button at bottom of each module
- [ ] Reports from filtered/sorted data on the same page and selected time range
- [ ] Formats: Word (.docx), Excel (.xlsx), PDF, CSV, Print
  - Word: A4 landscape, RTL table, proportional columns, repeating headers, long rows to next page
  - CSV: BOM + RTL marker per cell
  - PNG: Image export
- [ ] Preview/before export capability
- [ ] Modern, structured layout, low-ink print version

**Dependencies:**
- All data sources
- Export functionality

**Data requirements:**
- Export templates per module
- Export functions

---

### 9. Settings (تنظیمات)
**Status: Not Started**

**Features to implement:**
- [ ] Appearance settings
- [ ] Themes (light/dark)
- [ ] Application configuration
- [ ] Menu management:
  - Add new menu
  - Change menu title
  - Activate/deactivate menu
  - Reorder menus
  - Delete extra menus (with confirmation)
  - Warning if data exists when deleting
  - Option to keep/archive data
- [ ] List management:
  - Add/edit/delete/sort lists
  - Direct add button (+) on fields
  - Central "Menus and Lists" management
- [ ] Dashboard layout editor
- [x] Per-menu backup (existing feature) - implemented
- [x] Scoped restore - implemented

**Dependencies:**
- All configurable lists

**Data requirements:**
- User preferences
- Menu configuration
- List configuration
- Dashboard layout

---

## Cross-Cutting Features

### Maps and Stations
**Status: Not Started**
- [ ] Station and facility registry
- [ ] Map rendering with province boundaries (31 provinces)
- [ ] 15,444 actual city locations
- [ ] Station information
- [ ] Map interactions (zoom, viewport)
- [ ] Responsive map sizing
- [ ] Dashboard map widget

### Phonebook (دفترچه تلفن)
**Status: Not Started**
- [ ] Contacts
- [ ] Contact categories
- [ ] Search
- [ ] Editing
- [ ] Link to employees by personnel number, national ID, or mobile
- [ ] Auto-created contacts with pending status

### Shift Planner (برنامه‌ریزی شیفت)
**Status: Not Started**
- [ ] Independent "Shifts" menu (?view=shifts)
- [ ] Shift planning separate from employee menu
- [ ] Four tabs: Shift Templates, Day Templates, Employee Assignment, Shift Calendar
- [ ] Pattern-based scheduling
- [ ] Weekday index (0=Saturday)
- [ ] Priority system: status change > approved leave > assignment > no assignment
- [ ] ISO date storage, Jalali input conversion

### Data Management
**Status: Not Started**
- [ ] Local persistence (IndexedDB/SQLite)
- [ ] Backup
- [ ] Restore
- [ ] Import/export
- [ ] Data integrity
- [ ] Migration strategy
- [ ] Scoped section backup
- [ ] Full backup

### Notifications (مرکز اعلان‌ها)
**Status: Not Started**
- [ ] Click bell shows list of active notifications
- [ ] Filter and search by type and text
- [ ] Vehicle notifications (service/oil change, repair tracking)
- [ ] Gas detector notifications (calibration/repair)
- [ ] Leave notifications (return date reminders)
- [ ] Note notifications (check mark activation)
- [ ] Past/missed notifications

---
*This inventory will be updated as implementation progresses. Each item should be marked with its implementation status and any relevant notes.*