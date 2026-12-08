import { expect, type Page } from "@playwright/test";

export class RecipeDetailPage {
  constructor(private readonly page: Page) {}

  async expectOpen(): Promise<void> {
    await expect(this.page).toHaveURL(/\/recipes\/recipe\/[0-9a-f-]+/);
    await expect(this.page.getByText("Recipe Details")).toBeVisible();
  }

  async expectImage(): Promise<void> {
    await expect(this.page.locator("main img").first()).toBeVisible();
  }
}
