import { expect, type Page } from "@playwright/test";
import { baseUrl } from "../support/config";

export class RecipesPage {
  constructor(private readonly page: Page) {}

  async open(): Promise<void> {
    await this.page.goto(`${baseUrl}/recipes`);
    await this.expectLoaded();
  }

  async expectLoaded(): Promise<void> {
    await expect(this.page.getByRole("link", { name: "My Box" }).first()).toBeVisible();
  }

  async expectRecipeBox(): Promise<void> {
    const cards = this.page.getByRole("link", { name: "View Recipe" });
    const empty = this.page.getByRole("heading", { name: "Your recipe box is empty" });
    await expect(cards.first().or(empty)).toBeVisible();
  }

  async expectRecipe(title: string): Promise<void> {
    await expect(this.page.getByRole("heading", { name: title }).first()).toBeVisible();
  }

  async expectRecipeHidden(title: string): Promise<void> {
    await expect(this.page.getByRole("heading", { name: title, exact: true })).toHaveCount(0);
  }

  async expectSearchResults(): Promise<void> {
    await expect(this.page.getByRole("heading", { name: "Search Results" })).toBeVisible();
  }

  async addRecipe(): Promise<void> {
    await this.page.getByRole("link", { name: "Add Recipe" }).first().click();
  }

  async viewRecipe(title: string): Promise<void> {
    const card = this.page.locator("div.group").filter({ hasText: title }).first();
    await card.getByRole("link", { name: "View Recipe" }).click();
  }

  async viewFirstRecipe(): Promise<void> {
    await this.page.getByRole("link", { name: "View Recipe" }).first().click();
  }

  async search(term: string): Promise<void> {
    const input = this.page.getByPlaceholder("Search recipes...");
    await input.fill(term);
    await input.press("Enter");
  }

  async openImport(): Promise<void> {
    await this.page.getByRole("button", { name: "Import Recipe" }).first().click();
  }

  async logout(): Promise<void> {
    await this.page.getByRole("button", { name: "logout" }).first().click();
  }
}
