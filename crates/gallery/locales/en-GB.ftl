# Banner identifying every page of the local setup exercise.
setup-sample = Local setup · Practice only · Nothing is saved
# First step of local setup.
setup-proof = 1. Check the one-time code
# Heading for the simulated code check.
setup-local = Code from the server
# Only simulated code checks are possible here.
setup-instructions = A code issued locally on the server is valid once for ten minutes. Try a sample result below.
# Continue using a valid example code.
setup-valid = Use valid sample code
# Exercise the expired state before confirming the administrator.
setup-expire = Simulate expiry
# Leave the exercise before any account is created.
setup-cancel = Cancel setup
# Second step of local setup.
setup-review = 2. Confirm the first administrator
# Name of the fictional local account.
setup-account = Local account · Demo 01
# Explain the separate server and inventory roles.
setup-rights = Demo 01 can manage this server and its users. This role grants no inventory access. Confirmation uses up the code.
# Confirm the first local administrator.
setup-confirm = Confirm Demo 01
# Optional step after confirmation.
setup-inventory = 3. Decide whether to create an inventory
# Acknowledge administrator confirmation before the inventory decision.
setup-ready = Demo 01 is the server administrator
# Optional private inventory with separate owner rights.
setup-offer = Create a private inventory for Demo 01 to manage, or skip this step and keep just the server role.
# Explicitly add a private inventory.
setup-create = Create private inventory
# Keep only the confirmed administrator role.
setup-skip = Skip for now
# Title when the code expires.
setup-expired = Code expired
# Explain how to proceed after expiry.
setup-retry = Request a new code locally on the server to try again.
# Title after cancellation.
setup-cancelled = Setup cancelled
# Result of cancellation or expiry.
setup-unchanged = No account or inventory created
# Outcome of leaving the practice flow early.
setup-discard = The example has ended. You can start again with a fresh code.
# Completion title after either inventory choice.
setup-done = Setup complete
# Summary of the server-only outcome.
setup-server = Demo 01 is a server administrator with no inventory access. You can create an inventory later.
# Summary of the private inventory outcome.
setup-private = Demo 01 administers the server and owns the new private inventory. Other inventories remain private.
# Begin another independent example.
setup-restart = Restart exercise

# Title of the sample track article.
track-article = Straight track · H0
# Scope of this offline trial.
track-sample = Practice inventory · Changes last only for this example.
# Whole pieces across all places.
track-total = Total stock
# First fictional storage place.
track-a = Box A
# Second fictional storage place.
track-b = Box B
# Stock outside the listed places.
track-rest = Unassigned
# Start the transfer by choosing its direction.
track-move = Move tracks
# Move from the first place to the second.
track-ab = From box A to box B
# Move from the second place to the first.
track-ba = From box B to box A
# Heading for the list of available quantities.
track-amount = How many tracks?
# Quantity link or review summary. $value is the number of pieces.
track-pieces = { $value ->
    [one] One track
   *[other] { $value } tracks
}
# Heading before applying a simulated movement.
track-review = Review transfer
# Describes the two columns of each place balance.
track-before = Current → proposed
# Return to unchanged stock.
track-cancel = Cancel
# Only button that opens the simulated result.
track-confirm = Confirm transfer
# Heading of the simulated result.
track-done = Transfer confirmed
# Reset the example to ten tracks in each box.
track-restart = Restart example
# Section above the total and the location balances.
track-places = Stock by location

# First keyboard link on every page, past the language and appearance controls.
skip-content = Skip to content

# Application name in the page banner.
vehicle-brand = Spurwerk Depot

# Start a single local scan from the trial box lookup.
scan-start = Scan

# The same control while waiting for the camera or reading a label.
scan-stop = Stop

# Announced while a capture is pending.
scan-active = Scanning a test label…

# Status after the browser refuses the permission request.
scan-refused = Camera access denied. Enter the box number or try again.

# Status when a scan cannot show an authorised result.
scan-manual = No box to show. Enter the number or scan again.

# Status after stopping the scan.
scan-cancelled = Scan stopped. Enter the box number or try again.

# Opens the appearance, control size and print settings in the banner.
appearance-and-print = Appearance and print

# Legend of the colour scheme radio group in the gallery banner.
scheme = Appearance

# Legend of the independent print palette in the banner. Light is first for paper.
print-palette = Print colours

# Legend of the A4 page orientation group in the banner.
page-orientation = Page orientation

# Default A4 orientation with the short edge across the top.
page-portrait = A4 portrait

# A4 orientation for wide tables with the long edge across the top.
page-landscape = A4 landscape

# Legend of the control size group in the banner.
control-size = Control size

# Default size follows the available input devices.
size-automatic = Automatic

# Small controls for a precise pointer without touch.
size-compact = Compact

# Default size for a precise pointer without touch.
size-comfortable = Comfortable

# Large controls for touch or mixed input.
size-touch = Touch

# Effective control size beside the selector when Compact applies.
size-using-compact = Compact controls are active.

# Effective control size beside the selector when Comfortable applies.
size-using-comfortable = Comfortable controls are active.

# Effective control size when the requested size is Touch.
size-using-touch = Touch controls are active.

# Explain the enforced size when touch is the only confirmed input.
size-touch-only = Touch controls are active. Only touch input is available.

# Dark choice for the screen or print palette.
scheme-dark = Dark

# Light choice for the screen or print palette.
scheme-light = Light

# Default appearance in the gallery. Follow device colour and contrast preferences.
scheme-system = System

# Reduced brightness option for a dark layout room in the appearance group.
scheme-dimmed = Dimmed

# High contrast appearance with a black page background.
scheme-contrast-dark = High contrast dark

# High contrast appearance with a white page background.
scheme-contrast-light = High contrast light

# Accessible name of the language navigation.
vehicle-languages = Language

# Language link in its own language.
vehicle-english = English

# Language link in its own language.
vehicle-german = Deutsch

# Record category above the page title.
vehicle-eyebrow = Rolling stock · Electric locomotive

# Page title and main heading.
vehicle-title = Vehicle dimensions and clearances

# How to read the sample measurements.
vehicle-intro = Compare the measured height above the rail head with the opening required for each pantograph position.

# Heading for measured dimensions.
vehicle-measurements = Measured dimensions

# Measurement between buffer faces.
vehicle-buffers = Length over buffers

# Measurement including both couplings.
vehicle-couplings = Length over couplings

# Maximum width of the vehicle itself.
vehicle-width = Maximum width

# Reference height for the working position.
vehicle-wire = Contact wire height

# Legend for the upper allowance options.
vehicle-margin = Extra space above the vehicle

# Effect of choosing a different upper allowance.
vehicle-hint = The allowance changes the required height only. The measurements stay the same.

# Heading for the results panel.
vehicle-openings = Required clearances

# Caption for vertical measurements.
vehicle-heights = Height above the rail head

# First column of the height table.
vehicle-position = Pantograph

# Column of physical dimensions.
vehicle-measured = Measured

# Height column header. $value is the extra space in whole millimetres.
vehicle-required = Required (+{ $value } mm)

# Pantograph position with the lowest height.
vehicle-lowered = Lowered

# Pantograph touching the wire.
vehicle-working = On the wire

# Pantograph raised to its mechanical limit.
vehicle-extended = Fully extended

# Caption for the horizontal clearance table.
vehicle-widths = Clear width from the track centre

# Track profile column heading.
vehicle-track = Track

# Left side of the opening.
vehicle-left = Left

# Right side of the opening.
vehicle-right = Right

# Total width of the opening.
vehicle-total = Total

# Track with no curvature.
vehicle-straight = Straight

# Track description. $value is the left curve radius in millimetres.
vehicle-curve = Left curve, R = { $value } mm

# Track description. $value is the right curve radius in millimetres.
vehicle-right-curve = Right curve, R = { $value } mm

# Below the width table. A measured curve only covers its own radius and direction.
vehicle-curve-limit = The left curve includes the side allowances. We need separate measurements to know whether the locomotive fits on the right curve or at other radii.

# Accessible name of the links between the two vehicle examples.
vehicle-examples = Vehicle examples

# Link from the wagon to the unfiltered locomotive list.
vehicle-locomotives = Show locomotives

# Link and page title for the sample wagon without a pantograph.
wagon-title = Wagon dimensions

# Explanation below the sample wagon measurements.
wagon-note = This wagon has no buffers or pantograph. Its maximum width has yet to be measured.

# Overall wagon height above the rail head in its normal running configuration.
wagon-running = Running height

# Overall height with the pantograph touching the contact wire.
wagon-working = Height on the wire

# Overall height with the pantograph at its mechanical limit.
wagon-extended = Height fully extended

# A measurement or required opening for which no value is known.
vehicle-unknown = Unknown

# A dimension that cannot apply to the current equipment.
vehicle-inapplicable = Not applicable

# Scope of the offline example.
vehicle-footer = Sample vehicle · No inventory data is saved.

# Measurement or option. $value is the number of millimetres.
vehicle-millimetres = { $value } mm

# Number of locomotives matching the filter. $value is the result count.
vehicle-count =
    { $value ->
        [one] { $value } locomotive
       *[other] { $value } locomotives
    }

# Submit button to find only locomotives with a confirmed pantograph drive.
vehicle-filter-drive = Fitted pantograph drives only

# Submit button to remove the pantograph drive filter.
vehicle-clear-filter = Show all

# Drive state in the result list.
vehicle-fitted = Pantograph drive fitted

# The vehicle has provision for the drive but none is installed.
vehicle-prepared = Prepared for a pantograph drive

# Source label for the selected locomotive’s length over couplings.
vehicle-coupling-source = Coupling length source

# The source is specific to the physical vehicle.
vehicle-individual = Measured on this locomotive

# The measurement comes from the article.
vehicle-inherited = Article default

# Single-box phone test. The browser validates either number without sending it.
phone-intro = Try box H0-017. The camera stays off until you choose Scan. Images stay on this device.
# Aiming instructions for one QR or Code 128 symbol in the camera strip.
phone-scan = Centre one code in the frame and hold still. Scanning stops after 20 seconds.
# Section label above the offline box lookup.
box-area = Storage · Trial label

# Page title for locating a single storage box.
box-title = Find a box

# Explains the read-only trial before entry.
box-intro = Check a printed label before moving any stock.

# Visible label for manual entry and a keyboard reader.
box-field = Box number

# Submit only the current number for review.
box-submit = Find box

# Description of the box number field.
box-hint = Type the short number or scan the code with a keyboard reader. Press Enter to search.

# Heading next to the matched box number.
box-found = Found box

# Review reminder after a match.
box-note = Check the number against the label. No stock has moved.

# Correction when the lookup cannot show a box.
box-error = Box unavailable. Check the number, including any leading zeroes, and try again.

# Short number of the synthetic wagon follows this page label.
move-wagon = Sample wagon

# Scope shown on every page of the offline movement example.
move-sample = Offline simulation · Nothing is saved or sent.

# Title of the unresolved location comparison.
move-pending = Conflicting wagon locations

# Title of the separate confirmation page.
move-review = Review your choice

# Page title after confirming a choice in the simulation.
move-result = Simulation result

# Field shared by the three entries in the comparison.
move-location = Location

# Location in the last revision shared by both devices.
move-base = Last saved on both devices

# Unsent destination chosen on the offline device.
move-local = Your pending edit

# Location already recorded through a phone.
move-current = Current in Depot

# Storage location alongside the short box number.
move-box = Box

# Proposed destination on the model railway.
move-layout = H0 layout

# Current recorded destination after a competing move.
move-workshop = Workshop

# Prompt above the two equally weighted review links.
move-question = Where is the wagon?

# Explains why the workshop remains current until confirmation.
move-conflict = You chose the H0 layout offline. A move to the workshop was recorded by phone. Your edit is still pending.

# Link to review the local destination without confirming it.
move-review-layout = Review H0 layout

# Link to review the recorded destination without confirming it.
move-review-workshop = Review workshop

# Question before simulating a move from the current location.
move-to-layout = Move the wagon from the workshop to the H0 layout?

# Question before dismissing the pending edit in the simulation.
move-keep-workshop = Keep the wagon in the workshop?

# Effect of confirming the local destination.
move-layout-effect = This replaces the workshop entry with your pending destination.

# Effect of retaining the recorded destination.
move-workshop-effect = This discards your pending move to the H0 layout. The recorded location stays the same.

# Safe link back to the same comparison and unsent edit.
move-cancel = Cancel and keep edit

# Button that simulates accepting the proposed move.
move-confirm-layout = Confirm simulated move

# Button that simulates keeping the workshop without a move.
move-confirm-workshop = Keep workshop in simulation

# Label for the single simulated location after confirmation.
move-outcome = Simulated location

# Outcome after simulating a move to the layout.
move-moved = The example wagon has moved from the workshop to the H0 layout.

# Outcome after choosing to keep Depot’s location.
move-kept = The pending edit was discarded. The example wagon stayed in the workshop.

# Link back to the original pending conflict.
move-reset = Restart example

# Link and title for the table of individual vehicles.
results = Vehicle list
# Instructions above the local results. No selection is stored.
result-note = Sort before ticking rows. The selection applies to this page only. Open a vehicle number to inspect its dimensions.
# Table caption identifying the length compared in each row.
result-caption = Length over couplings by vehicle
# First header, also names each checkbox together with the vehicle number.
result-pick = Select
# Sort button for the inventory number.
result-number = Number
# Sort button for the length over couplings.
result-length = Length
# Accessible column name when sorted by vehicle number, lowest first.
result-number-ascending = Number, ascending
# Accessible column name when sorted by vehicle number, highest first.
result-number-descending = Number, descending
# Accessible column name when sorted by length, shortest first.
result-length-ascending = Length, ascending
# Accessible column name when sorted by length, longest first.
result-length-descending = Length, descending
# Accessible number button name for ascending order.
result-lowest = Number, sort lowest first
# Accessible number button name for descending order.
result-highest = Number, sort highest first
# Accessible length button name for ascending order.
result-shortest = Length, sort shortest first
# Accessible length button name for descending order.
result-longest = Length, sort longest first

# Manual lookup for a wagon. $value is the printed short number of the trial box.
locate-hint = Enter { $value } or scan its label with a keyboard reader. Keep any leading zeroes. This only opens the position check.
# Submit the box lookup. $value is a compartment number with a leading zero.
check-slot = Check compartment { $value }
# Heading of the simulated storage check.
place-title = Check the storage position
# Label for the compartment number in the box.
place-slot = Compartment
# Available length in the selected position.
place-usable = Usable length
# Result of the length check only.
place-fits = The wagon fits lengthways.
# Warning before the separate overlength confirmation.
place-short = The wagon is longer than the usable space. Check the actual position before confirming.
# Missing compartment measurement.
place-unknown = Fit unknown. The usable length has not been measured.
# Booking is blocked without revealing the occupant.
place-occupied = This single position is occupied. It cannot hold a second vehicle.
# Overlength checkbox in both placement forms. Keep the required status in the label.
place-accept = I have checked the overlength and want to record this position. (required)
# Return to the wagon without placing it.
place-cancel = Cancel
# Button confirming the trial placement.
place-confirm = Confirm placement
# Navigation between alternative starting states of the same compartment.
place-cases = Try another example
# Example link for an empty position with a measured length.
place-free-case = Vacant
# Example link for the shorter compartment. $value is its usable length in millimetres.
place-shorter-case = Shorter compartment ({ $value } mm)
# Example link for a position without a length.
place-unknown-case = Length unknown
# Example link for an occupied position.
place-occupied-case = Occupied
# Outcome of a simulated placement.
place-done = Wagon placed in storage
# Return to the original unplaced wagon.
place-undo = Undo placement
# Start the separate example of a concurrent movement from this box.
place-conflict = Simulate a conflicting move

# Article category for a passenger vehicle.
coach = Passenger coach
# Article category for a freight vehicle.
freight = Goods wagon
# Catalogue name shared by individual wagons.
designation = Article name
# Article classification on the wagon detail page.
category = Category
# Explain why another wagon of the same article has different dimensions.
unmeasured-note = This wagon has not been measured. Measurements on other examples do not apply automatically.
# Placement decision when the wagon has no measured length.
place-unmeasured = Fit unknown. The wagon length has not been measured.

# Heading of the local coupling length trial.
length-title = Check a wagon measurement
# Text field with millimetres as the default unit.
length-label = Length over couplings (mm)
# Examples for the coupling field. Match the decimal mark to the language.
length-hint = Enter a length such as 208.125 mm, 1 in or 3/4 in. Use a point for decimals.
# Syntax correction in the length form. Use the local decimal mark.
length-syntax = Check the digits, decimal point and unit. Only mm and in are supported.
# Primary form submission without a step.
length-check = Check length
# Small negative step from the entered value.
length-less = Subtract 0.1 mm
# Small positive step from the entered value.
length-more = Add 0.1 mm
# Large negative step from the entered value.
length-down = Subtract 1 mm
# Large positive step from the entered value.
length-up = Add 1 mm
# Precision correction. Match the decimal mark to the language.
length-inexact = This length needs rounding. Enter a whole number of micrometres, for example 0.001 mm.
# Correction for a fraction with a zero denominator.
length-divisor = Use a denominator greater than zero.
# Range correction for model lengths after checking or stepping. Localise decimal marks.
length-model-range = Enter a length between 0.001 and 999999999.999 mm.
# Correction for an oversized value.
length-limit = Shorten the number or simplify the fraction.
# Checked result. $value is the localised number of millimetres.
length-result = The length over couplings is { $value } mm.

# Heading of the local wagon rehearsal.
trial-title = Add a wagon
# Correction for a blank wagon designation.
trial-blank = Enter a name with at least one visible character.
# Label for the example article name.
trial-name = Wagon name
# Continues to the length form with a synthetic wagon.
trial-create = Create sample wagon
# Returns to the name and category fields.
trial-edit = Edit wagon
# Explains how to keep the length unknown.
trial-skip = Leave the field empty if the length is unknown.
# Language change on the name page with an unresolved length draft.
trial-draft = Complete the wagon details and correct or clear the length before changing language.

# Title of the inventory search workspace.
find-title = Find articles
# Marks the gallery as a read-only demonstration.
find-sample = Sample data · Read only
# Selects the inventory to search.
find-inventory = Inventory
# Name of the private sample inventory.
find-private = Private collection
# Name of the second sample inventory.
find-club = Club collection
# Visible label for the query field.
find-query = Name, article number or GTIN
# Runs a search in the selected inventory.
find-submit = Search
# Clears all filters in the selected inventory.
find-clear = Clear filters
# Table caption or empty status. $value counts matching article variants.
find-count =
    { $value ->
        [one] { $value } result
       *[other] { $value } results
    }
# Table heading for links to article details.
find-item = Article
# Table heading for the catalogue number of the manufacturer.
find-number = Article number
# Trade item number label.
find-barcode = GTIN
# Recovery hint when the search returns no articles.
find-empty = Change your search or clear the filters.
# Returns from the opened article to its result list.
find-back = Back to results

# Group of optional tags that must all match.
find-tags = All selected tags
# Visible and spoken cue on the result link targeted on return from details.
find-selected = Selected

# Header indicating the offline preview uses fictitious articles.
pair-sample = Sample inventory · No changes are saved
# Heading for the initial comparison of two potential duplicates.
pair-compare = Compare articles
# Source heading. $value is the sample article ID.
pair-source = Source article { $value }
# Destination heading. $value is the sample article ID.
pair-target = Target article { $value }
# Shared fields in the article comparison.
pair-same = Matching details
# Choice of designation for the target.
pair-name = Choose the designation
# Keep the destination designation. $value is the article name.
pair-keep = Keep { $value }
# Adopt the source designation. $value is the article name.
pair-take = Use { $value }
# Offer the missing manufacturer article number.
pair-number = Suggested addition
# Adopt the manufacturer article number. $value is the complete identifier.
pair-add = Add article number { $value }
# Decline the manufacturer article number.
pair-skip = Leave article number blank
# Value for an absent manufacturer number.
pair-empty = Empty
# Instruction when one or both decisions are missing.
pair-pending = Choose a designation and decide whether to add the article number to open the preview.
# Go to the preview after completing both choices.
pair-open = Open preview
# Heading before confirmation.
pair-preview = Review the target article
# Return to the choices without losing the selections.
pair-change = Change choices
# Discard all choices and leave the records separate.
pair-cancel = Cancel and keep separate
# Confirmation button. $source and $target are article IDs in merge order.
pair-confirm = Merge { $source } into { $target }
# Heading after simulated confirmation.
pair-joined = Articles merged
# Explanation of the result for a duplicate pair.
pair-links = Both histories and existing links are retained. Access rights stay the same.
# Restart the synthetic duplicate trial.
pair-reset = Restart example
# Heading for a blocked reversal of an adopted designation.
pair-blocked-name = Undo blocked by changes to the designation
# Heading for a blocked reversal of an adopted number.
pair-blocked-number = Undo blocked by changes to the article number
# Link after adopting the source designation.
pair-later-name = Simulate later edits to the designation
# Link after adopting the source number.
pair-later-number = Simulate later edits to the article number
# Field value at confirmation. $value is the article revision at that time.
pair-then = At merge · Revision { $value }
# Current field value. $value is the latest article revision.
pair-now = Current · Revision { $value }
# Explain the source conflict without offering a forced reversal.
pair-changed = The source changed after the merge. Both articles remain linked.
# Explain why an identical destination value still blocks reversal.
pair-returned = The destination returned to the same value after two edits. The newer revision prevents undo.
