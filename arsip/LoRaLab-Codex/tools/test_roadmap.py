"""Uji pemilihan pada salinan memori. Tidak memberi status lulus pada progres proyek."""
import unittest
from roadmap import ROOT, choose, read_tasks


class RoadmapTests(unittest.TestCase):
    def setUp(self):
        self.t = read_tasks(ROOT)
        for row in self.t.values():
            if row.kind != "REF":
                row.state = "TODO"

    def through(self, stage):
        for row in self.t.values():
            if 1 < row.stage <= stage:
                row.state = "PASS"

    def test_first(self):
        self.assertEqual(choose(self.t)[1].key, "V02-01")

    def test_resume(self):
        self.t["V02-01"].state = self.t["V02-02"].state = "PASS"
        self.t["V02-04"].state = "DOING"
        self.assertEqual(choose(self.t)[1].key, "V02-04")
        self.t["V02-04"].state = "FAIL"
        self.assertEqual(choose(self.t)[1].key, "V02-04")

    def test_independent_task(self):
        self.t["V02-01"].state = self.t["V02-02"].state = "PASS"
        self.t["V02-03"].state = "WAIT"
        self.assertEqual(choose(self.t)[1].key, "V02-04")

    def test_blocked(self):
        self.t["V02-01"].state = "WAIT"
        self.assertEqual(choose(self.t), (2,None))

    def test_field_wait(self):
        self.through(2)
        self.t["V02-08"].state = "WAIT"
        self.assertEqual(choose(self.t)[1].key, "V03-01")
        self.through(9)
        self.t["V02-08"].state = "WAIT"
        self.t["V09-06"].state = "TODO"
        self.assertEqual(choose(self.t), (9,None))

    def test_operator_and_finish(self):
        self.through(10)
        self.t["V10-05"].state = "WAIT"
        self.t["V10-06"].state = "TODO"
        self.assertEqual(choose(self.t), (10,None))
        self.through(10)
        self.assertEqual(choose(self.t), (None,None))

    def test_all_tasks_reachable(self):
        visited = []
        while True:
            stage, task = choose(self.t)
            if stage is None:
                break
            self.assertIsNotNone(task)
            self.assertNotIn(task.key, visited)
            visited.append(task.key)
            task.state = "PASS"
        self.assertEqual(len(visited), sum(x.kind != "REF" for x in self.t.values()))


if __name__ == "__main__":
    unittest.main()
