# Changelog

English translation of `CHANGELOG.md` (German, authoritative) from version 1.0.0-beta.1 on.

## Version 1.1.0

VivaPlan is now also available as a web app for computers, tablets and smartphones, run with Docker on your own server (#501). There is no public site. The web app is tested automatically in Chrome on a computer; Safari, Firefox and use on iPhone, iPad and Android are only partly tested so far (#498, #500, #502). The Windows installer `.msi` carries the version number 1.1.0.0; installers are built for macOS, Windows and Linux. The packages are still not signed (#458); how to open them is described in the README under “Installation”.

### New, changed, fixed

- **VivaPlan in the browser (#498):** The same user interface and the same calculation core as in the desktop app. The calculation runs on your own device, plans do not leave it. Not included are the AI connection, the update search and updating the data series. On devices operated by finger, new plans start with 5'000 paths for the time being.
- **Docker (#501):** `compose.yaml` and image `ghcr.io/ingen63/vivaplan-web` for amd64 and arm64, without root, with a read-only file system and without stored data; also an archive for other web servers. The guide is in `docs/WEBVERSION-BETRIEB.md` (in German). The page has no sign-in and is meant for the home network.
- **Tablet, smartphone and narrow windows (#499):** One column with a bar at the bottom, collapsible navigation, larger touch areas and hints by tapping. Below a width of 1100 px the new layout also applies in the desktop app.
- **Plans in the browser (#500):** Open and save as a `.vplan` file, warning before discarding, restoring after a reload and deleting all data in this browser.
- **Offline and on the home screen (#502):** With HTTPS the web app works without a network and can be placed on the home screen like an app; it loads a new version only when you click.
- **Your own data series in the browser (#503):** Your own series can be imported as CSV and used. When opening such a plan, the desktop app replaces the series with the JST world series and says so; the results there are then different.

### Tests and development

- Calculation core as WebAssembly without file system and system clock (#496) and calculation in parts on several cores (#497), with the same figures as before.
- Dependencies with a known vulnerability or a withdrawn version updated (#494, #495); check with clippy of Rust 1.101 (#88).

## Version 1.0.0

First stable version. The Windows installer `.msi` carries the version number 1.0.0.9; installers are built for macOS, Windows and Linux. The packages are not signed (#458): on first start macOS (Gatekeeper) and Windows (SmartScreen) warn; how to open them anyway is described in the README under “Installation”. The automatic update is not tested on Linux (`.AppImage`); download the new version by hand there (#460).

### May change results

- **Taxes in part years (#430):** If the plan starts or ends during a year, the income is extrapolated to a full year for the tax rate; the tax applies only to the months of the plan.
- **Pillar 3a (#478):** Contributions end with the earned income and no longer continue until the end of the pillar 3a; the check names the month.
- **AHV pension (#431, #488):** An AHV pension above the maximum pension and an AHV pension of 0 are reported.
- **Events (#444):** Without retirement assets the retirement event no longer lists pension fund amounts; the figures stay the same.

### New, changed, fixed

- **AI server (#429, #445, #446, #449, #456):** More compact, rounded answers with annual values in column format, split into cash, bonds and stocks, a verdict in words, emergency sales and rolling history; `describe` explains the particularities of the results. A program error ends only the request, not the session.
- **Fixes in the AI server (#432–#440, #443):** A new plan asks for monthly amounts, change texts with labels instead of field paths and without placeholders, constraints and field bounds in `evaluate`, historical start inside the series, errors not reported twice, a way to the rest of shortened answers, descriptions in `describe experiment`, schema without internal references.
- **Command line (#441, #442):** No crash on interrupted output; amounts with thousands separators, correct ordinals and singular.
- **Packages and AI (#321, #427):** The one-click package `.mcpb` for Windows is accepted, Linux follows later (#462); the skill over the AI server waits for Claude Desktop (#461).
- **User interface (#468–#477, #480–#488):** Confirmation before “Apply to plan”, reason for an inactive “Compare”, check messages at the navigation counter, retirement easy to find in the editor, clearer strategy comparison and result list, Swiss number format, info dialogs with “OK” only, correct plan name in the header, restart after “Discard”, success rate, purchase date, “unsaved” after a mere simulation, labels and leftover translations.
- **Help and README (#453, #467, #489):** New teasers and video subtitles; help on pillar 3a, on milestones per calculation method and on the cash reserve updated.

### Tests and development

- Dependencies with known vulnerabilities checked and updated (#457, #465); tests independent of the system language (#454); red tests on main fixed (#448, #479).
- Tests for undetected mutants (#450, #451, #490), regression test of the optimization goals (#463), acceptance before 1.0 cleaned up (#455).

## Version 1.0.0-rc.3

Third release candidate of 1.0. The Windows installer `.msi` carries the version number 1.0.0.8; installers are built for macOS, Windows and Linux.

### New, changed, fixed

- **Own rule (#323, #328):** New withdrawal strategy «Own rule»: the connected AI describes the yearly withdrawal as an expression tree with parameters and memory. The app shows the rule as a formula with a table of the parameters, read-only; lower and upper limit apply as with the other strategies.
- **Optimization over many dimensions (#326):** Experiments search with `cma` (evolution strategy CMA-ES) over up to 30 continuous dimensions, vary weights on a simplex, check the result on a held-back part of the data (`holdout`) against overfitting and limit the effort with `maxRuns`. Help «Optimizing with AI» (#328).
- **Hints for the AI (#327):** The catalog `describe` has the sections `rules` and `recipes`, the answer of `evaluate` suggests next steps (`next`).
- **Skill over the AI server (#427):** `vivaplan mcp` provides the skill «vivaplan» to AI programs that load skills over MCP.
- **AI package for Windows (#321):** The one-click package `.mcpb` for Claude Desktop is also available for Windows.
- **Beta token removed (#426):** Activation dialog, tool and field «Beta token» in the AI package are gone; older AI packages keep starting.

### Tests and development

- CI failures of the tests for the skill over the AI server fixed (#427); help test for the limits of the combinations green again (#428).

## Version 1.0.0-rc.2

Second release candidate of 1.0. The Windows installer `.msi` carries the version number 1.0.0.7; installers are built for macOS, Windows and Linux.

### May change results

- **Switzerland (Pictet) is back (#424):** The series «Switzerland (Pictet)» is again available for stocks and bonds in the investment strategy, with the permission of Pictet Wealth Management. Plans with this series compute with it again instead of the replacement from 1.0.0-beta.1 (#90); plans saved with the replacement since then stay unchanged.

### New, changed, fixed

- **No activation (#425):** The app, the command line and the AI package no longer need a beta token.
- **AI package after an update (#412):** If the AI package in Claude Desktop is older than the app, the app offers the matching package for installation at start.
- **Experiments (#423):** A range with step 0 no longer crashes the engine but is reported as invalid; very fine ranges are counted without creating all values.
- **Release candidates (#417):** The version check accepts versions like 1.0.0-rc.2.
- **Security (#418):** Code scanning findings in the interface fixed (headers of the CSV export, setting field paths).

### Tests and development

- Mutation tests: weekly run in 8 parts with a time limit relative to the test duration, check of exclusions without a match, tests for the mutants missed on 6.12.2026 (#419–#422).
- Test agent limited by hooks, check gates from the plugin dev-agents, MCP tests independent of the language of the environment (#413, #414, #416).

## Version 1.0.0-rc.1

First release candidate of 1.0. The Windows installer `.msi` carries the version number 1.0.0.6; installers are built for macOS, Windows and Linux.

### May change results

The figures of the simulation stay the same. What changed is how the app shows them and which warnings the validation reports.

- **Uncovered shortfall (#406, #408):** Once the wealth is used up, the app shows the uncovered shortfall as a positive amount instead of a negative wealth: in the results, the scenarios, the comparison, the list of runs and the optimization. Order and colors still follow the sign.
- **Contributions to the pension fund after the payout (#409):** The validation warns when contributions are entered beyond the payout of the pension fund; as before, the simulation does not count them.
- **No warning without a pension fund (#404):** The warning about earned income after the payout of the pension fund no longer appears for a person without a pension fund.

### New, changed, fixed

- **CSV export (#108):** The yearly values can be saved as a table with «Save as CSV…».
- **Triggers of sales (#407):** A sale that is not the planned one names its trigger with the values in the event log (emergency sale threshold, affordability at the renewal, 3-bucket, entry into a nursing home).
- **Steps (#410):** The entries of the «Steps» form are kept when switching via «Factor».
- **Help (#411):** Only a click on the ⓘ opens the help; a click on the field or its name puts the cursor into the input field.
- **AI server (#405):** Identical labels of one-off amounts get the same neutral names in the event log as in the plan.

### Tests and development

- AI review of typical households: twelve invented personas with a coverage check, review guide, run script and follow-up tests (#295, #385–#387).
- Restructuring for better maintainability without a change in behavior completed: shared test helpers, inputs per person in one place, calculation logic moved from the user interface into the engine, large files split (#315, #392–#402).
- The background build after a commit also runs without a terminal (#403).

## Version 1.0.0-beta.5

Fifth pre-release of 1.0. The Windows installer `.msi` carries the version number 1.0.0.5; installers are built for macOS, Windows and Linux. The AI package for Claude Desktop now starts the engine of the installed app: if you have the package of 1.0.0-beta.4 or earlier, install the new package once; after that, restarting Claude Desktop is enough after every update of the app.

### May change results

Corrections from a review of the simulation; most of them only affect plans with the setting named.

- **Wealth tax (#360):** It uses the liquid wealth after the return of December (as of 31 December).
- **Start of the plan (#368):** The split at the start computes the gap after pensions and care home costs; retirees start with a smaller cash reserve.
- **Withdrawal (#361, #362, #377, #378):** With Guardrails and Endowment the first January inflation adjustment only counts from the month of retirement. With the withdrawal rate the spending factor only acts on the floor and the ceiling, in the simulation the same as when it is taken over into the plan. The withdrawal rate of the first year only adds the income and wealth tax back to the initial wealth, not the lump-sum tax. The planned consumption counts the contribution to pillar 3a like the key figure consumption.
- **3-bucket strategy (#364, #367):** The net need counts the 13th AHV pension and the indirect amortization like the tax assessment. With an emergency sale in the look-ahead, tax and interest fall due in the month of the sale and the proceeds go to bucket 3.
- **Real estate and mortgages (#359, #365, #369, #372, #373, #374):** The affordability of a purchase adjusts the fixed costs for inflation. The estimate of the emergency sale at a renewal includes care home costs, the contribution to pillar 3a and rent. Before the first mortgage period its interest rate applies. Proceeds reserved for a purchase in the following month stay reserved. The repayment from pillar 3a reaches the tranche also without an account of its own. Sales of a month are booked before the purchases, regardless of the order of the properties.
- **Optimization and comparison (#363, #375):** Courses with milestone rows are cut by their month; a comparison only takes over fixed returns of the base when they run the same.
- **Small fixes (#379):** Rounding of the 13th AHV pension; the taxable wealth in the preview is never negative.

### New, changed, fixed

- **AI package (#383, #384):** The package only contains a small starter that starts the engine of the installed app; an update of the app needs no new package. If the app is not in “Applications”, the new field “VivaPlan app folder” names its folder. The matching package comes with the app: if the installed package is too old, the app points this out at start and installs the new one with one click; *Help → Connect to AI …* offers the same button.
- **Warning “liquid wealth negative” (#366)** no longer appears when an emergency sale was triggered.
- **Mortgage without tranche (#371):** “80 % of the purchase price” without a tranche is reported as an error by the validation instead of computing without debt.
- **macOS (#358):** The program is signed ad hoc; macOS no longer reports the app from the DMG as damaged.
- **Security (#381):** Dependency `cookie` updated.

### Tests and development

- Review of the simulation with tests for every correction (#359–#380, #389); the limits of the living expenses are also checked with indirect amortization (#370), the memory needed for many runs stays small (#376).
- Restructuring for better maintainability without change of behaviour: validation, simulation and user interface split into smaller files, limits for functions and files (#315–#320, #388, #390).
- Check of the AI package with start of the app (#382); gate against silently weakened tests, checklist for requirements and architecture decisions (#391).

## Version 1.0.0-beta.4

Fourth pre-release of 1.0. The Windows installer `.msi` carries the version number 1.0.0.4; installers are built for macOS, Windows and Linux. The README links the packages directly.

### May change results

- **Taxes by place of residence (#354, #355, #356, #357, #338):** Geneva levies the supplementary wealth tax, Jura the church tax as a percentage of the cantonal tax, Vaud the reduction of the cantonal income tax by 5 % (2026), and Uri the church tax on the own simple tax of the national churches. In Valais the income tax of married couples with a small income is no longer negative.
- **Pillar 3a (#341):** Payout and contributions follow the reference age instead of the AHV payout: ordinary payout at the earliest five years before, with earned income deferral up to five years after.
- **Limits of the cost of living (#334):** They refer to the spending including housing.
- **Income and deductions in part of a year (#342, #344):** An entry in the middle of the year applies to the months until the next entry; a deduction from a month on counts pro rata in the tax year.

### New, changed, fixed

- **Negative liquid wealth (#340):** With home ownership and without an emergency sale the preview warns, the key figure shows the lowest value, the event is marked.
- **Spending in the editor (#335):** Note per month with the estimated taxes.
- **More room for the inputs (#336, #337):** The preview can be folded, the fields are as wide as their content.
- **Lists with a date (#343)** are sorted by date.
- **AI connection (#333, #345, #346, #347, #349, #350):** In a result the AI only changes fields the app shows and names changes, results and settings with the labels of the app; in the AI package only saving asks for confirmation, and it also starts with the plan folder «Documents».

### Tests and development

- Reference cases from the official tax calculators for all 26 cantons (#293); Ticino tariff for married couples confirmed (#339); the cases from the ESTV tax calculator are only a cross-check now (#283).
- Domain invariants and comparison tests on random plans (#294, #352, #353); tests of the AI texts independent of the system language (#351).

## Version 1.0.0-beta.3

Third pre-release of 1.0. It combines the unpublished pre-releases 1.0.0-beta.4 to 1.0.0-beta.6 and contains all changes since. The Windows installer `.msi` carries the version number 1.0.0.3; installers are built for macOS, Windows and Linux. From this version on, the app can look for new versions itself if you agree.

### May change results

- **Inflation (#306, #279):** Amounts that grow with inflation in reality always grow with the inflation of the path; exceptions for stress tests under «Expert». Inflation in the parametric model starts in 1950, the start year is adjustable. Existing plans compute as before.
- **AHV (#284, #280):** The AHV pension follows the mixed index every two years, also before the payout, with the new assumption «real wage growth»; in nominal terms it never falls below the previous year.
- **Mortgage interest (#307):** SARON and renewed fixed-rate mortgages follow the interest and inflation environment of the path; the margins are in the settings.
- **Tax data from the law (#287–#292, #296, #297):** Rates, deductions and rules of the Confederation and the cantons come from laws and ordinances instead of the ESTV tax calculator; Valais computes with indexation and the reduction for married couples.
- **New plans (#303):** They start with stocks «World (JST)» and short-term bonds.
- **Housing share of living costs (#264):** The deducted housing share covers rent, interest and ancillary costs, no longer amortization. Older plans are adjusted when opened (with a notice); their result stays the same.
- **Percentiles (#265):** Results open in today's purchasing power; percentiles are ordered by the chosen view (nominal or real).
- **Taxable income from assets (#149):** A rate per year for shares and bonds counts as taxable income. New plans start with 2 % and 1 %, existing ones with 0 %.
- **Without pension fund (#253):** The switch is now in the card «Pension fund» in the section Pensions. When set, the pension fund of this person counts as 0 (no assets, no contributions, no pension, no lump sum); the entered values stay saved, the fields are locked.
- **Optimization (#248):** For all course forms, the course before retirement is kept; the optimized value applies from retirement.
- **Married with one person (#250):** «Married» also applies without a second person; taxes are then calculated with the tariffs and deductions for married couples. Older plans with one person are taken over as unmarried when opened and calculate as before (note); new plans start unmarried.
- **Taxes by canton and municipality (#63, #64, #65, #66):** In the mode «Place of residence», income, wealth and lump-sum tax follow canton and municipality, the property gains tax the canton of the property. Tariffs grow with inflation, the second-earner deduction applies to employed persons.
- **Deductions and residence (#131, #151, #152, #228–#232):** Income deductions as proposed by the canton or as own rows, additional and one-off deductions, wealth deductions, tax value per property, earned income as an annual amount, residence changing over time and the large pillar 3a for persons without a pension fund.
- **AHV (#190, #191, #198):** The 13th AHV pension is paid in December and counts in the net need of the 3-pot strategy. Early withdrawal and deferral reduce or increase the pension; the cap for married couples follows the law.
- **Real estate and strategies (#199, #204, #239):** Unaffordable renovations under «Never sell real estate» are counted; the limits on living expenses apply to VPW and Endowment also in the comparison and the optimization; guardrails without liquid assets adjust nothing.
- **Earned income (#236):** On request, earned income ends with the pension fund withdrawal.

### New, changed, fixed

- **Pillar 3a (#300, #301, #310):** Payout in tranches from age 60 to 65 and early withdrawal for home ownership at any age.
- **Automatic updates (#309):** At the first start the app asks whether it may look for new versions; without consent it stays entirely without network. Updates are signed.
- **Settings in tabs (#308):** General, Pensions, Simulation and Real estate.
- **Taxes (#143, #281):** Tax year, source and origin of the deductions are visible everywhere, the check warns about old tax data; taxable income is a column next to the taxes.
- **AI connection (#302, #304, #298):** A new plan can be saved with a file name or `~/`; the AI knows the app's labels for all choice fields; note on incognito chats and privacy.
- **AHV pension in the help (#282):** explained as the expected pension at 65.
- **Beta token (#270):** App and AI package are activated once with a beta token.
- **Care home (#271):** Own building block with entry age, costs and sale of the home; notice when no housing costs remain after the sale of the last property.
- **Taxes (#272–#275):** New plans calculate taxes at the place of residence; the section first shows municipality and denomination, the other details as assumptions, details under «Expert». Deductions can be taken from the last tax bill, the tax value of real estate has a default in percent of the market value, a pension fund buy-in can be entered directly as a deduction.
- **Deductions from wealth (#249)** laid out like the deductions from income.
- **Affordability (#266):** Optionally with wealth drawdown and lower mortgage ratio from retirement.
- **AI connection (#263, #269):** The MCP server opens and saves plans only in the shared plan folder, optionally read-only; a new plan starts empty and the AI asks for the missing details.
- **README (#267, #277)** in four languages: the app is 100 % local, only the AI connection sends data to the chosen AI.
- **Display (#220):** Choice «Appearance» in the settings dialog with the theme's background.
- **Using VivaPlan with an AI (#208–#214, #216, #219):** The MCP server `vivaplan mcp` opens, changes, calculates and compares plans for Claude, ChatGPT, LM Studio and other AIs, with progress, cancelling and confirmation of long calculations. Menu «Help» › «Connect to AI» shows the setup; for Claude Desktop there is a one-click package `.mcpb` (#213). Data only goes to the AI you connect yourself.
- **Course forms and characteristic curves (#217, #218, #243):** Values can follow a line, a table or a factor and be edited in the editor; characteristic curves make parameters depend on the state.
- **Command line in the installer (#206):** `vivaplan` uses the same data folder as the app.
- **Display (#244, #255, #257, #259):** Number fields and the choice «Tax value» are no longer cut off in any language.
- **Taxable wealth in the card «Deductions from wealth» (#249):** A note with the estimated taxable wealth of the first tax year and the share of the properties, a warning when a tax value is missing; the details build it up per tax year as in the tax return and offer the field «Tax value» per property.
- **Input help from the assessment (#251):** New field «of which pillar 3a according to the assessment», so that pillar 3a is not deducted twice with «Deduct contributions to pillar 3a»; a note is shown while the field is empty.
- **Compare strategies (#196, #197, #200, #201, #205):** Strategies can be compared without optimization, optimization results saved and reopened; switch «Never sell real estate»; a hint when the lower limit determines spending; result table without horizontal scrolling.
- **Dark theme (#220, #235):** Setting «Appearance» with light and dark theme; better contrast in the menu.
- **Usability (#143, #227, #233, #234, #241):** Taxes marked as an estimate, recently opened plans in the «File» menu, affordability in the settings, readable engine messages, clearer card «Income deductions» with a text for the second-earner deduction.
- **Introductory videos (#240, #242):** «VivaPlan in 2 minutes» and «in 10 minutes» in four languages, from the «Help» menu, the welcome dialog and the help; they open the browser.
- **Support (#237):** Voluntary donation link «Buy me a coffee» in the «Help» menu, in the navigation and under «About VivaPlan»; it opens the browser.
- **Command line for AIs (#207, #215):** JSON output and changing values by field path; return paths are reused for several variants (faster).

### Tests and development

- Faster and more stable tests (#226, #305, #311), release notes and tests on Windows (#278), outdated references to the ESTV updated (#286).
- Linux package contains `vivaplan` again (#261), memory use of large calculations reduced (#249), Clippy rule (#260), measurement of the tax influence for more households (#276).
- User interface tests updated (#246, #247), time limit in the MCP test independent of the machine's speed (#258).
- Golden numbers compared in the push run (#195), change in property values recalculated independently (#194), requirement tracing of tests extended (#192).
- Robustness test of all engine commands (#221), property test findings as regression tests (#223), Rust tests on Windows (#225), skipped tests count as errors (#224), time limit per test (#226), rules for the test agent (#222).
- Release notes in four languages with a language-neutral title (#188); mutants-diff weekly (#202).

## Version 1.0.0-beta.2

Second pre-release of 1.0. The Windows installer `.msi` carries the version number 1.0.0.2.

### May change results

- **Lump-sum tax for unmarried couples (#150):** Lump-sum withdrawals of partners who are not married are taxed per person and no longer added up for the household. This may change the results of such plans.

### New, changed, fixed

- **Four languages (#170–#177):** User interface, menus, file dialogs, messages and help are available in German, English, French and Italian. On first start the system language applies, afterwards the choice under «View → Language». Numbers and dates keep the Swiss format in every language. Names from the optimization catalogue and the time series are translated as well.
- **Terms and translation check (#179–#182):** A glossary sets the official terms per language (e.g. AVS/LPP, caisse de pension, cassa pensione); an automatic check compares all translations with German. All texts fit in every language, also with the fonts on Linux and Windows.
- **Command line in English (#176):** `vivaplan` prints messages and reports in English. The numbers are unchanged.
- **New app icon (#185):** «Summit path – sunset glow», with its own version for small sizes and a matching favicon.
- **Example plan (#184):** The example plan opens in the language of the user interface.
- **Help (#183):** Contradictions about living expenses, combinations and 3a contributions removed.

### Tests and development

- Code internally in English (#165–#169), network freedom checked automatically (#157), shared tax test cases for user interface and engine (#155, #156, #158).
- Example files named in English and with fixed line endings (#186), tests for previously undetected mutants (#187).
- Release notes in four languages with automatic check (#188).

## Version 1.0.0-beta.1

First pre-release of 1.0. The Windows installer `.msi` carries the version number 1.0.0.1 because the MSI format has no pre-release such as «beta.1»; the other packages are named 1.0.0-beta.1.

### May change results

- **Return criterion of the 3-bucket strategy (#103):** Every return path carries the stock returns of the 12 months before the simulation start. The return criterion therefore covers a full 12 months even in the first 12 months. This may change the results of plans with the 3-bucket strategy in the first year.

### New, changed, fixed

- **Comparison of results (#115):** Comparing saved results offers the same options as a single result: nominal or in today's purchasing power, all charts and the yearly values, with a choice of run (percentile).
- **Reference line in the charts (#114):** The line at 0 (or at 100 in the performance chart) is clearly highlighted in all result charts.
- **Menu (#112):** A click in the menu on the left or in the checklist is no longer lost when a preview arrives at the same time.

### Tests and development

- User interface tests independent of machine load (#111), test quality overview with checked criteria (#113), memory limit for test processes in mutation runs (#116).
