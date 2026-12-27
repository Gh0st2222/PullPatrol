# Security

Please report a security problem privately: open the **Security** tab of this repository and choose **Report a vulnerability**. Say what happens, how to repeat it, and which version you use. Don't open a public issue for it.

What matters most here:

- A pull request, an issue or a comment that makes PullPatrol post, approve, merge, run or read something the user didn't ask for.
- Text or files from GitHub that run code in the window.
- A key or token that ends up in a file, a log, a prompt or on GitHub.
- An update that is installed without a click, or that comes from somewhere else.

Updates come only from the releases of this repository. PullPatrol compares the size and the SHA-256 of the installer with what GitHub says about it before it starts it. The installer isn't signed, so this protects against a broken or swapped download, not against someone who has taken over the repository.

Agents run commands from a repository on your computer with your rights. That is how they test a fix, and the README says so. A way around the questions they have to ask first is a security problem.
