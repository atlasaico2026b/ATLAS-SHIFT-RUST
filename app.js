//! ATLAS SHIFT 2.0 - Frontend Application
//!
//! Persian RTL JavaScript for the desktop application

// API wrapper for Tauri commands
const api = {
    async invoke(method, args = {}) {
        try {
            // In a real Tauri app, this would call:
            // return await window.__TAURI__.invoke(method, { arguments: args });
            return await this._mockInvoke(method, args);
        } catch (error) {
            console.error(`API Error [${method}]:`, error);
            throw error;
        }
    },

    // Mock implementation for development
    async _mockInvoke(method, args) {
        // Simulate API responses for development
        await new Promise(resolve => setTimeout(resolve, 100));

        switch (method) {
            case 'list_employees':
                return [
                    { id: 1, personnel_number: 'E001', first_name: 'علی', last_name: 'حسینی', mobile: '09121234567', job_title: 'سرپرست', employment_type: 'shift_work', status: 'working' },
                    { id: 2, personnel_number: 'E002', first_name: 'مهدی', last_name: 'کریمی', mobile: '09129876543', job_title: 'عمران', employment_type: 'shift_work', status: 'working' },
                ];
            case 'create_employee':
                return { id: Date.now(), ...args };
            case 'employees': // legacy alias
                return this._mockInvoke('list_employees', args);
            default:
                return null;
        }
    }
};

// Navigation handling
class Navigation {
    constructor() {
        this.currentView = 'dashboard';
        this.init();
    }

    init() {
        // Set up event listeners for navigation
        document.querySelectorAll('.nav-btn').forEach(btn => {
            btn.addEventListener('click', (e) => {
                const view = e.target.dataset.view;
                if (view) {
                    this.switchView(view);
                }
            });
        });

        // Set up modal close handlers
        document.getElementById('cancel-employee')?.addEventListener('click', () => {
            this.hideModal('employee_modal');
        });

        // Form submission handlers
        document.getElementById('employee-form')?.addEventListener('submit', (e) => {
            e.preventDefault();
            this.handleEmployeeSubmit();
        });

        // Initialize app state
        this.initializeApp();
    }

    async initializeApp() {
        // Load initial data
        await this.loadEmployees();

        // Show main app
        document.getElementById('loading').style.display = 'none';
        document.getElementById('main-app').style.display = 'block';
    }

    switchView(viewName) {
        this.currentView = viewName;

        // Update nav buttons
        document.querySelectorAll('.nav-btn').forEach(btn => {
            btn.classList.toggle('active', btn.dataset.view === viewName);
        });

        // Show/hide view sections
        document.querySelectorAll('.view-section').forEach(section => {
            section.style.display = section.id === `${viewName}_view` ? 'block' : 'none';
        });

        // Load data for the view
        this.loadViewContent(viewName);
    }

    async loadViewContent(viewName) {
        switch (viewName) {
            case 'employees':
                await this.loadEmployees();
                break;
            case 'dashboard':
                // Dashboard might have its own data
                break;
            // Add other views as needed
        }
    }

    async loadEmployees() {
        try {
            const employees = await api.invoke('list_employees');
            this.renderEmployeesTable(employees);
        } catch (error) {
            console.error('Failed to load employees:', error);
            this.renderEmployeesTable([]);
        }
    }

    renderEmployeesTable(employees) {
        const tbody = document.getElementById('employees-tbody');
        if (!tbody) return;

        tbody.innerHTML = employees.map(emp => `
            <tr>
                <td>${emp.personnel_number}</td>
                <td>${emp.first_name}</td>
                <td>${emp.last_name}</td>
                <td>${emp.mobile || '-'}</td>
                <td>${emp.job_title || '-'}</td>
                <td>${emp.employment_type === 'shift_work' ? 'شیفتی' : 'روزکار'}</td>
                <td>${this.getStatusLabel(emp.status)}</td>
            </tr>
        `).join('');

        if (employees.length === 0) {
            tbody.innerHTML = '<tr><td colspan="7" class="placeholder-text">هیچ کارمندی یافت نشد</td></tr>';
        }
    }

    getStatusLabel(status) {
        const labels = {
            'working': 'در حال کار',
            'leave': 'مرخصی',
            'sick': 'استعلاجی'
        };
        return labels[status] || status;
    }

    async handleEmployeeSubmit() {
        const form = document.getElementById('employee-form');
        const formData = new FormData(form);
        const data = Object.fromEntries(formData);

        try {
            await api.invoke('create_employee', {
                personnel_number: data.personnel_number,
                first_name: data.first_name,
                last_name: data.last_name,
                mobile: data.mobile || null,
                job_title: data.job_title || null,
                employment_type: data.employment_type || 'shift_work'
            });

            // Close modal and reload data
            this.hideModal('employee_modal');
            await this.loadEmployees();
        } catch (error) {
            console.error('Failed to save employee:', error);
            alert('خطا در ذخیره کارمند');
        }
    }

    hideModal(modalId) {
        const modal = document.getElementById(modalId);
        if (modal) {
            modal.style.display = 'none';
        }
    }

    showModal(modalId) {
        const modal = document.getElementById(modalId);
        if (modal) {
            modal.style.display = 'flex';
        }
    }
}

// Initialize navigation when DOM is ready
if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', () => {
        window.navigation = new Navigation();
    });
} else {
    window.navigation = new Navigation();
}