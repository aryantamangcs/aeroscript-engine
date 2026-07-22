export interface BaseResponse {
  message?: string;
  status?: string;
}

export interface UserProfile {
  id: number | string;
  email: string;
  full_name: string;
  role: string;
  is_active: boolean;
}
