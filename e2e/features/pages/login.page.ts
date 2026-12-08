import { expect, type Page } from "@playwright/test";
import { baseUrl } from "../support/config";

export class LoginPage {
  constructor(private readonly page: Page) {}

  async open(): Promise<void> {
    await this.page.goto(`${baseUrl}/login`);
    await this.page.getByRole("heading", { name: "Welcome Back" }).waitFor();
  }

  async signIn(email: string, password: string): Promise<void> {
    await this.page.locator('input[type="email"]').fill(email);
    await this.page.locator('input[type="password"]').fill(password);
    await this.page.getByRole("button", { name: "Sign In" }).click();
  }

  async expectError(): Promise<void> {
    await expect(this.page.getByText(/failed|invalid|incorrect|error/i)).toBeVisible();
  }
}
