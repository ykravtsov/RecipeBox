import { Given, Then, When } from "@cucumber/cucumber";
import { expect } from "@playwright/test";
import type { CustomWorld } from "../support/world";

const uniqueRegisterEmail = `e2eregtest+${Date.now()}@recipebox.com`;

Given("I am on the login page", { timeout: 30000 }, async function (this: CustomWorld) {
  await this.loginPage().open();
});

Given("I am on the register page", { timeout: 30000 }, async function (this: CustomWorld) {
  await this.registerPage().open();
});

When(
  "I enter email {string} and password {string}",
  async function (this: CustomWorld, email: string, password: string) {
    this.enteredEmail = email === "e2eregtest@recipebox.com" ? uniqueRegisterEmail : email;
    this.enteredPassword = password;
  },
);

When("I click the register button", async function (this: CustomWorld) {
  await this.registerPage().register(this.enteredEmail, this.enteredPassword);
});

When("I click the login button", async function (this: CustomWorld) {
  await this.loginPage().signIn(this.enteredEmail, this.enteredPassword);
});

Then("I should see the recipes list", async function (this: CustomWorld) {
  await this.recipesPage().expectLoaded();
});

Then("I should see an error message", async function (this: CustomWorld) {
  await this.loginPage().expectError();
});

Given(
  "I am logged in with email {string} and password {string}",
  { timeout: 60000 },
  async function (this: CustomWorld, email: string, password: string) {
    await this.loginPage().open();
    await this.loginPage().signIn(email, password);
    await expect(this.page).toHaveURL(/\/recipes\/?$/, { timeout: 15000 });
  },
);

When("I click the logout button", async function (this: CustomWorld) {
  await this.recipesPage().logout();
});

Then("I should be redirected to the home page", async function (this: CustomWorld) {
  await this.homePage().expectOpen();
});
