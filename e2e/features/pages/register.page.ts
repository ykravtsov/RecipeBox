import type { Page } from "@playwright/test";
import { baseUrl } from "../support/config";

export class RegisterPage {
  constructor(private readonly page: Page) {}

  async open(): Promise<void> {
    await this.page.goto(`${baseUrl}/register`);
    await this.page.getByRole("heading", { name: "Join the Reserve" }).waitFor();
  }

  async register(email: string, password: string): Promise<void> {
    await this.page.locator('input[type="email"]').fill(email);
    await this.page.locator('input[type="password"]').fill(password);
    await this.page.getByRole("button", { name: "Create Account" }).click();
  }
}
