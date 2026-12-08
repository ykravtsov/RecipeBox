import { Given, Then, When } from "@cucumber/cucumber";
import { expect } from "@playwright/test";
import type { CustomWorld } from "../support/world";

Given("I am on the recipes page", async function (this: CustomWorld) {
  await this.recipesPage().open();
});

Given("I am on the add recipe page", async function (this: CustomWorld) {
  await this.recipeFormPage().open();
});

Given("I have created a recipe", async function (this: CustomWorld) {
  this.createdRecipeTitle = `E2E Recipe ${Date.now()}`;
  await this.recipesApi().create({
    title: this.createdRecipeTitle,
    description: "Created from the end-to-end suite",
    ingredients: [{ name: "flour", quantity: "1", unit: "cup" }],
    steps: ["Mix and bake"],
  });
});

Given("I have created a recipe with tags {string}", async function (this: CustomWorld, tags: string) {
  this.createdRecipeTitle = `Tagged Test Recipe ${Date.now()}`;
  await this.recipesApi().create({
    title: this.createdRecipeTitle,
    description: "A tagged recipe for search",
    ingredients: [{ name: "pasta", quantity: "1", unit: "lb" }],
    steps: ["Cook pasta"],
    tags: tags.split(","),
  });
});

Then("I should see recipe cards or an empty box", async function (this: CustomWorld) {
  await this.recipesPage().expectRecipeBox();
});

When("I click the {string} button", async function (this: CustomWorld, buttonText: string) {
  if (buttonText === "Add Recipe") {
    await this.recipesPage().addRecipe();
    return;
  }
  if (buttonText === "Import from URL") {
    await this.recipeFormPage().openImport();
    return;
  }
  if (buttonText === "Scrape Recipe") {
    await this.importDialog().scrape();
    return;
  }
  if (buttonText === "Save to My Box") {
    await this.recipeFormPage().save();
    return;
  }
  await this.page.getByRole("button", { name: buttonText }).or(this.page.getByRole("link", { name: buttonText })).first().click();
});

Then("I should be redirected to the add recipe page", async function (this: CustomWorld) {
  await this.recipeFormPage().expectOpen();
});

When("I click View Recipe on the created recipe", async function (this: CustomWorld) {
  await this.recipesPage().viewRecipe(this.createdRecipeTitle);
});

When("I click View Recipe on the imported recipe", async function (this: CustomWorld) {
  await this.recipesPage().viewRecipe(this.scrapedRecipeTitle ?? "");
});

Then("I should be redirected to the recipe detail page", async function (this: CustomWorld) {
  await this.recipeDetailPage().expectOpen();
});

Then("I should be redirected to the recipes page", { timeout: 60000 }, async function (this: CustomWorld) {
  await expect(this.page).toHaveURL(/\/recipes\/?$/, { timeout: 30000 });
});

When(
  "I fill in the recipe form with title {string}, description {string}, and ingredients {string}",
  { timeout: 60000 },
  async function (this: CustomWorld, title: string, description: string, ingredients: string) {
    this.createdRecipeTitle = title;
    await this.recipeFormPage().fill(title, description, ingredients);
  },
);

Then("I should see the new recipe {string} in the list", async function (this: CustomWorld, recipeTitle: string) {
  await this.recipesPage().expectRecipe(recipeTitle);
});

When("I enter URL {string} in the import dialog", async function (this: CustomWorld, url: string) {
  await this.importDialog().enterUrl(url);
});

Then("I should see the scraped recipe content", { timeout: 120000 }, async function (this: CustomWorld) {
  this.scrapedRecipeTitle = await this.importDialog().expectPreview();
});

When("I confirm the import", async function (this: CustomWorld) {
  await this.importDialog().confirm();
  await this.recipeFormPage().expectTitle(this.scrapedRecipeTitle ?? "");
});

Then("I should see the imported recipe in the list", async function (this: CustomWorld) {
  await this.recipesPage().expectRecipe(this.scrapedRecipeTitle ?? "");
});

Then("I should see the recipe image", async function (this: CustomWorld) {
  await this.recipeDetailPage().expectImage();
});

When("I enter {string} in the search input and press Enter", async function (this: CustomWorld, searchTerm: string) {
  await this.recipesPage().search(searchTerm);
});

Then("I should see the created recipe in the list", async function (this: CustomWorld) {
  await this.recipesPage().expectRecipe(this.createdRecipeTitle);
});

Then("I should see the search results", async function (this: CustomWorld) {
  await this.recipesPage().expectSearchResults();
});
