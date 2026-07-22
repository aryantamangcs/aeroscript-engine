import pytest
from sqlalchemy import select
from app.models.domain.user import User, UserRole

@pytest.mark.asyncio
async def test_get_current_user_profile(client):
    await client.post(
        "/api/v1/auth/register",
        json={
            "email": "profile@example.com",
            "password": "password123",
            "full_name": "Profile User"
        }
    )
    login_res = await client.post(
        "/api/v1/auth/login",
        json={"email": "profile@example.com", "password": "password123"}
    )
    token = login_res.json()["access_token"]

    headers = {"Authorization": f"Bearer {token}"}
    profile_res = await client.get("/api/v1/users/me", headers=headers)
    assert profile_res.status_code == 200
    user_data = profile_res.json()
    assert user_data["email"] == "profile@example.com"
    assert user_data["full_name"] == "Profile User"


@pytest.mark.asyncio
async def test_update_user_profile(client):
    # Register and login
    await client.post(
        "/api/v1/auth/register",
        json={
            "email": "update@example.com",
            "password": "password123",
            "full_name": "Original Name"
        }
    )
    login_res = await client.post(
        "/api/v1/auth/login",
        json={"email": "update@example.com", "password": "password123"}
    )
    token = login_res.json()["access_token"]
    headers = {"Authorization": f"Bearer {token}"}

    # Update full_name
    update_res = await client.put(
        "/api/v1/users/me",
        json={"full_name": "Updated Name"},
        headers=headers
    )
    assert update_res.status_code == 200
    assert update_res.json()["full_name"] == "Updated Name"


@pytest.mark.asyncio
async def test_authorization_and_audit_trail(client, db_session):
    # Register regular user
    reg_res = await client.post(
        "/api/v1/auth/register",
        json={
            "email": "normie@example.com",
            "password": "password123",
            "full_name": "Normal User"
        }
    )
    user_id = reg_res.json()["id"]

    login_res = await client.post(
        "/api/v1/auth/login",
        json={"email": "normie@example.com", "password": "password123"}
    )
    user_token = login_res.json()["access_token"]
    user_headers = {"Authorization": f"Bearer {user_token}"}

    # 1. Attempt admin endpoint with normal user token -> HTTP 403 Forbidden
    admin_access_res = await client.get("/api/v1/admin/users", headers=user_headers)
    assert admin_access_res.status_code == 403

    # 2. Directly elevate user to ADMIN in DB to test admin access
    result = await db_session.execute(select(User).where(User.email == "normie@example.com"))
    db_user = result.scalar_one()
    db_user.role = UserRole.ADMIN
    await db_session.commit()

    # Re-login to get updated JWT token with ADMIN role
    login_res_admin = await client.post(
        "/api/v1/auth/login",
        json={"email": "normie@example.com", "password": "password123"}
    )
    admin_token = login_res_admin.json()["access_token"]
    admin_headers = {"Authorization": f"Bearer {admin_token}"}

    # 3. Access admin endpoint now -> HTTP 200 OK
    admin_list_res = await client.get("/api/v1/admin/users", headers=admin_headers)
    assert admin_list_res.status_code == 200
    users_list = admin_list_res.json()
    assert len(users_list) >= 1

    # 4. Fetch audit logs -> verify ACCESS_DENIED, USER_REGISTER, USER_LOGIN logs exist
    audit_res = await client.get("/api/v1/audit-logs", headers=admin_headers)
    assert audit_res.status_code == 200
    audit_logs = audit_res.json()
    
    actions = [log["action"] for log in audit_logs]
    assert "USER_REGISTER" in actions
    assert "USER_LOGIN" in actions
    assert "ACCESS_DENIED" in actions

    # 5. Filter audit logs by user_id
    filtered_res = await client.get(f"/api/v1/audit-logs?user_id={user_id}", headers=admin_headers)
    assert filtered_res.status_code == 200
    filtered_logs = filtered_res.json()
    assert len(filtered_logs) > 0
