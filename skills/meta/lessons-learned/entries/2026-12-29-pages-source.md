# Match the publisher to the Pages source

Two workflows attempted to deploy from main while the fork accepted deployments only from gh-pages. Both were rejected before any steps ran. The configured branch already contained the correct site tree. Updating that source and requesting the branch build kept its deployment rules intact.

When inspecting an empty job log, read the check annotations before changing build steps. Compare the resulting published commit and live asset with the intended source.
