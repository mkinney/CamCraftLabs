"""Job publication/privacy regressions; our own cases for CamCraftLabs#631."""

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("report", Path(__file__).with_name("report.py"))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)


class Reports(unittest.TestCase):
    def sample(self, **kwargs):
        args = dict(job="loop", result="done", outputs=[report.BASE + "/pull/123"],
                    needs="none", key="0123456789abcdef")
        args.update(kwargs)
        return report.body(**args)

    def test_blocked(self):
        self.assertIn("needs-owner: desktop", self.sample(result="blocked", needs="desktop"))
        with self.assertRaises(ValueError):
            self.sample(result="blocked")

    def test_private_or_foreign_data_rejected(self):
        for url in ["/tmp/private", "https://example.org/a", report.BASE + "/pull/1?token=x",
                    report.BASE + "/issues/1\nprivate", report.BASE + "/issues/1#private"]:
            with self.subTest(url=url), self.assertRaises(ValueError):
                self.sample(outputs=[url])
        for field in [dict(key="private-host"), dict(job="private-host"), dict(needs="private-path")]:
            with self.assertRaises(ValueError):
                self.sample(**field)

    def test_retry_and_conflict(self):
        text = self.sample()
        comment = dict(body=text, html_url="comment-url")
        with patch.object(report, "gh", return_value=[comment]) as gh:
            self.assertEqual(report.publish(text), "comment-url")
            self.assertEqual(gh.call_count, 1)
            with self.assertRaises(ValueError):
                report.publish(text.replace("Result: done", "Result: failed"))

    def test_job_identity_and_feed_limit(self):
        self.assertIn("Job: loop (pull/123)", self.sample())
        with self.assertRaises(ValueError):
            self.sample(outputs=[report.BASE + "/actions/runs/123"])
        with patch.object(report, "FEED_LIMIT", 1), patch.object(
            report, "gh", return_value=[dict(body="unrelated")]
        ) as gh:
            with self.assertRaises(ValueError):
                report.publish(self.sample())
            self.assertEqual(gh.call_count, 1)

    def test_paginated_publication(self):
        with patch.object(report, "gh", side_effect=[[dict(body="other")] * 100, [], {"html_url": "new-url"}]) as gh:
            self.assertEqual(report.publish(self.sample()), "new-url")
            self.assertEqual(gh.call_args.kwargs["data"]["body"], self.sample())
            self.assertIn("page=2", gh.call_args_list[1].args[1])

    def test_completion_subscription_covers_workflows_without_itself(self):
        root = Path(__file__).resolve().parents[2] / ".github" / "workflows"
        workflow = (root / "job-results.yml").read_text()
        subscribed = {line.strip()[3:-1] for line in workflow.splitlines()
                      if line.startswith("      - '")}
        expected = {line[6:] for path in root.glob("*.yml")
                    if path.name != "job-results.yml"
                    for line in path.read_text().splitlines() if line.startswith("name: ")}
        self.assertEqual(subscribed, expected)
        self.assertEqual(subscribed, set(report.WORKFLOWS))
        self.assertNotIn("Job results", subscribed)
        self.assertIn("queue: max", workflow)

    def test_cli_invalid_input_has_no_traceback(self):
        import subprocess
        result = subprocess.run(
            ["python3", "-I", str(Path(__file__).with_name("report.py")),
             "--job", "loop", "--result", "done", "--key", "private-path"],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout, "")
        self.assertNotIn("private-path", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_workflow_never_copies_names_or_logs(self):
        event = dict(repository=dict(full_name=report.REPO), workflow_run=dict(
            path=".github/workflows/ci.yml", name="CI", event="push", head_branch="main", id=123,
            run_attempt=2, conclusion="failure"))
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "event.json"
            path.write_text(json.dumps(event))
            result = report.workflow(path)
            self.assertIn("Result: failed", result)
            self.assertIn("run-123-2", result)
            self.assertIn("workflow (CI)", result)
            event["workflow_run"]["event"] = "pull_request"
            event["workflow_run"]["conclusion"] = "success"
            path.write_text(json.dumps(event))
            self.assertIsNone(report.workflow(path))
            event["workflow_run"]["event"] = "push"
            path.write_text(json.dumps(event))
            self.assertIsNone(report.workflow(path))
            event["workflow_run"]["event"] = "schedule"
            path.write_text(json.dumps(event))
            self.assertIn("Result: done", report.workflow(path))
            event["workflow_run"].update(path=".github/workflows/nclint-release.yml",
                                          name="nc-lint release", event="push",
                                          head_branch="nc-lint-v1.0.0")
            for conclusion, expected in [("success", "done"), ("failure", "failed")]:
                event["workflow_run"]["conclusion"] = conclusion
                path.write_text(json.dumps(event))
                self.assertIn("Result: " + expected, report.workflow(path))
            event["workflow_run"]["name"] = "private-name"
            path.write_text(json.dumps(event))
            with self.assertRaises(ValueError):
                report.workflow(path)
            event["workflow_run"]["path"] = ".github/workflows/job-results.yml"
            path.write_text(json.dumps(event))
            self.assertIsNone(report.workflow(path))


if __name__ == "__main__":
    unittest.main()
