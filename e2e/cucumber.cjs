module.exports = {
  default: {
    requireModule: ["ts-node/register"],
    require: ["features/**/*.ts"],
    format: ["progress", "html:cucumber-report.html"],
    formatOptions: {
      snippetInterface: "async-await",
    },
    paths: ["features/**/*.feature"],
    publishQuiet: true,
    timeout: 180000,
  },
};
