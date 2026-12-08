import { expect, type Page } from "@playwright/test";
import { baseUrl } from "../support/config";

export class RecipeFormPage {
  constructor(private readonly page: Page) {}

  async open(): Promise<void> {
    await this.page.goto(`${baseUrl}/recipes/add`);
    await this.page.getByRole("heading", { name: "Add New Recipe" }).waitFor();
  }

  async expectOpen(): Promise<void> {
    await expect(this.page).toHaveURL(/\/recipes\/add/);
    await expect(this.page.getByRole("heading", { name: "Add New Recipe" })).toBeVisible();
  }

  async fill(title: string, description: string, ingredients: string): Promise<void> {
    await this.page.locator('input[formcontrolname="title"]').fill(title);
    await this.page.locator('textarea[formcontrolname="description"]').fill(description);

    for (const ingredient of ingredients.split(",").map((part) => part.trim()).filter(Boolean)) {
      const [quantity, unit, ...nameParts] = ingredient.split(/\s+/);
      await this.page.getByRole("button", { name: "Add Ingredient" }).click();
      const quantities = this.page.locator('input[formcontrolname="quantity"]');
      const index = (await quantities.count()) - 1;
      await quantities.nth(index).fill(quantity);
      await this.page.locator('input[formcontrolname="unit"]').nth(index).fill(nameParts.length > 0 ? unit : "piece");
      await this.page.locator('input[formcontrolname="name"]').nth(index).fill(
        nameParts.length > 0 ? nameParts.join(" ") : unit,
      );
    }

    await this.page.getByRole("button", { name: "Add Step" }).click();
    await this.page.locator('[formarrayname="steps"] textarea').first().fill("Mix the ingredients together");
  }

  async expectTitle(title: string): Promise<void> {
    await expect(this.page.locator('input[formcontrolname="title"]')).toHaveValue(title);
  }

  async openImport(): Promise<void> {
    await this.page.getByRole("button", { name: "Import from URL" }).click();
  }

  async save(): Promise<void> {
    await this.page.getByRole("button", { name: "Save to My Box" }).click();
  }
}
