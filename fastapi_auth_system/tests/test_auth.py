import pytest

@pytest.mark.asyncio
async def test_register_user_success(client):
    response = await client.post(
        "/api/v1/auth/register",
        json={
            "email": "user@example.com",
            "password": "strongpassword123",
            "full_name": "Test User"
        }
    )
    assert response.status_code == 201
    data = response.json()
    assert data["email"] == "user@example.com"
    assert data["full_name"] == "Test User"
    assert data["role"] == "user"
    assert "id" in data
    assert "password" not in data
    assert "hashed_password" not in data


@pytest.mark.asyncio
async def test_register_duplicate_email(client):
    user_payload = {
        "email": "duplicate@example.com",
        "password": "strongpassword123",
        "full_name": "User One"
    }
    # Register first time
    res1 = await client.post("/api/v1/auth/register", json=user_payload)
    assert res1.status_code == 201

    # Register second time with same email
    res2 = await client.post("/api/v1/auth/register", json=user_payload)
    assert res2.status_code == 400
    assert "Email already registered" in res2.json()["detail"]


@pytest.mark.asyncio
async def test_login_success(client):
    # Register user first
    await client.post(
        "/api/v1/auth/register",
        json={
            "email": "login@example.com",
            "password": "mysecretpassword",
            "full_name": "Login User"
        }
    )

    # Login via JSON
    response = await client.post(
        "/api/v1/auth/login",
        json={
            "email": "login@example.com",
            "password": "mysecretpassword"
        }
    )
    assert response.status_code == 200
    token_data = response.json()
    assert "access_token" in token_data
    assert token_data["token_type"] == "bearer"


@pytest.mark.asyncio
async def test_login_invalid_password(client):
    await client.post(
        "/api/v1/auth/register",
        json={
            "email": "wrongpass@example.com",
            "password": "correctpassword",
            "full_name": "Wrong Pass User"
        }
    )

    response = await client.post(
        "/api/v1/auth/login",
        json={
            "email": "wrongpass@example.com",
            "password": "wrongpassword"
        }
    )
    assert response.status_code == 401
    assert "Incorrect email or password" in response.json()["detail"]
