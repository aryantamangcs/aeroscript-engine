# FastAPI Authentication, Authorization & Audit System

A production-ready, clean, scalable, and modular FastAPI implementation of user authentication, role-based access control (RBAC), and an asynchronous audit logging system.

## 🌟 Key Features

1. **Strict Field Requirements**: Registration accepts **`email`**, **`password`**, and **`full_name`** only.
2. **Modular Architecture**: Clean separation into `models`, `services`, `routers`, `dependencies`, and `core`.
3. **Authentication**: JWT access tokens (RS256/HS256 compliant) and secure `bcrypt` password hashing.
4. **Authorization (RBAC)**: Flexible role-based dependency (`RequireRole`) supporting `USER` and `ADMIN` roles.
5. **Audit Logging System**: Automatically records system events (Registration, Login Success/Failure, Access Denied, Profile Update, Role Change) with timestamp, user ID, email, IP address, user-agent, and status.
6. **Async Database Operations**: Built on SQLAlchemy 2.0 Async engine (`AsyncSession` + `aiosqlite`).
7. **Comprehensive Unit & Integration Test Suite**: Pytest test suite with 100% async client coverage.

---

## 📁 Project Structure

```text
fastapi_auth_system/
├── app/
│   ├── __init__.py
│   ├── main.py                     # FastAPI app instance & lifespan
│   ├── core/
│   │   ├── config.py               # Application settings & environment vars
│   │   ├── database.py             # Async SQLAlchemy setup & get_db dependency
│   │   └── security.py             # bcrypt hashing & JWT encoding/decoding
│   ├── models/
│   │   ├── domain/                 # SQLAlchemy ORM models
│   │   │   ├── user.py             # User & UserRole models
│   │   │   └── audit.py            # AuditLog model
│   │   └── schemas/                # Pydantic validation schemas
│   │       ├── user.py             # UserCreate, UserLogin, UserResponse, UserUpdate
│   │       ├── token.py            # Token, TokenData
│   │       └── audit.py            # AuditLogResponse, AuditLogCreate
│   ├── services/                   # Business logic layer
│   │   ├── user_service.py         # User CRUD & profile management
│   │   ├── auth_service.py         # Credentials verification & JWT issuing
│   │   └── audit_service.py        # Async audit log recorder & query service
│   ├── dependencies/
│   │   └── auth.py                 # get_current_user & RequireRole (RBAC)
│   └── routers/                    # API Endpoints
│       ├── auth.py                 # POST /auth/register, POST /auth/login
│       ├── users.py                # GET /users/me, PUT /users/me
│       ├── admin.py                # GET /admin/users, PATCH /admin/users/{id}/role
│       └── audit.py                # GET /audit-logs
├── tests/                          # Automated Pytest suite
│   ├── conftest.py                 # Async test client & in-memory DB fixtures
│   ├── test_auth.py                # Auth endpoint unit tests
│   └── test_users_and_audit.py     # User, Admin RBAC & Audit log tests
├── requirements.txt                # Python package dependencies
├── pytest.ini                      # Pytest runner configuration
└── README.md                       # Project documentation
```

---

## 🚀 Quick Start Guide

### 1. Prerequisites
- Python 3.10+ installed on your machine.

### 2. Setup Environment & Install Dependencies

```bash
# Create virtual environment
python3 -m venv venv

# Activate virtual environment
source venv/bin/activate  # Linux/macOS
# or venv\Scripts\activate on Windows

# Install dependencies
pip install -r requirements.txt
```

### 3. Run Application Server

```bash
uvicorn app.main:app --reload --port 8000
```

Access interactive API documentation (Swagger UI) at:
👉 **[http://127.0.0.1:8000/docs](http://127.0.0.1:8000/docs)**

---

## 🧪 Running Tests

```bash
pytest
```

---

## 📡 API Endpoints Overview

### 🔑 Authentication (`/api/v1/auth`)
| Method | Endpoint | Description | Payload / Body |
|---|---|---|---|
| `POST` | `/api/v1/auth/register` | Register a new user | `{ "email": "...", "password": "...", "full_name": "..." }` |
| `POST` | `/api/v1/auth/login` | Authenticate user & return JWT token | `{ "email": "...", "password": "..." }` |
| `POST` | `/api/v1/auth/token` | OAuth2 form login for Swagger UI | Form-data (`username`, `password`) |

### 👤 Users (`/api/v1/users`)
| Method | Endpoint | Authorization | Description |
|---|---|---|---|
| `GET` | `/api/v1/users/me` | Bearer Token | Fetch authenticated user profile |
| `PUT` | `/api/v1/users/me` | Bearer Token | Update email, full name, or password |

### 🛡️ Admin & Authorization (`/api/v1/admin`)
| Method | Endpoint | Authorization | Description |
|---|---|---|---|
| `GET` | `/api/v1/admin/users` | Admin Role Required | List all registered users |
| `PATCH` | `/api/v1/admin/users/{id}/role` | Admin Role Required | Change user role (`user` / `admin`) |

### 📊 Audit System (`/api/v1/audit-logs`)
| Method | Endpoint | Authorization | Description |
|---|---|---|---|
| `GET` | `/api/v1/audit-logs` | Admin Role Required | Query audit log entries (supports filtering by `user_id`, `action`, `status`) |

---

## 🔒 Security & Audit Architecture

- **Password Hashing**: Passwords are standardly hashed with `bcrypt` with random salt generation.
- **JWT Authentication**: Bearer tokens are signed with `HS256` and carry expiration (`exp`), user ID (`sub`), and role claims (`role`).
- **Audit System Integration**: Every critical event automatically generates an immutable audit record containing:
  - `user_id` / `email`
  - `action` (`USER_REGISTER`, `USER_LOGIN`, `ACCESS_DENIED`, `PROFILE_UPDATE`, `ROLE_UPDATE`)
  - `status` (`SUCCESS`, `FAILURE`)
  - `ip_address` & `user_agent`
  - `timestamp` & `details`
