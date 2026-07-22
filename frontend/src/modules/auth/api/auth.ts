import { API_ENDPOINTS } from "@/core/config/api";
import { httpClient } from "@/shared/lib";
import { LoginRequest, RegisterRequest, LoginResponse, UserResponse } from "../types";

export async function loginApi(payload: LoginRequest): Promise<LoginResponse> {
  return await httpClient<LoginResponse>(API_ENDPOINTS.AUTH.LOGIN, {
    method: "POST",
    body: JSON.stringify({
      email: payload.email,
      password: payload.password,
    }),
  });
}

export async function fetchMe(token: string): Promise<UserResponse> {
  return await httpClient<UserResponse>(API_ENDPOINTS.AUTH.ME, {
    headers: { Authorization: `Bearer ${token}` },
  });
}

export async function registerApi(payload: RegisterRequest): Promise<UserResponse> {
  return await httpClient<UserResponse>(API_ENDPOINTS.AUTH.REGISTER, {
    method: "POST",
    body: JSON.stringify(payload),
  });
}
