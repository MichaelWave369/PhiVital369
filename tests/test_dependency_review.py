from pathlib import Path
import importlib.util
import unittest

path=Path(__file__).resolve().parents[1]/'scripts/review_dependencies.py'
spec=importlib.util.spec_from_file_location('dependency_review',path)
module=importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class DependencyReview(unittest.TestCase):
    def fixture(self):
        cargo={'workspace':{'dependencies':{'serde':'=1.0.228'}}}
        npm={'devDependencies':{'playwright':'1.62.1'}}
        lock={'package':[{'name':'serde','version':'1.0.228','source':'registry+https://github.com/rust-lang/crates.io-index','checksum':'a'*64}]}
        node={'packages':{'node_modules/playwright':{'version':'1.62.1','resolved':'https://registry.npmjs.org/playwright/-/playwright.tgz','integrity':'sha512-YWJj'}}}
        return cargo,npm,lock,node

    def test_new_exact_pins_are_reported(self):
        cargo,npm,lock,node=self.fixture();report=module.review(cargo,npm,{},lock,{},node)
        self.assertEqual(len(report['cargo_added']),1)
        self.assertEqual(report['immutable_checksums'],'PASS')

    def test_unpinned_direct_dependency_is_refused(self):
        cargo,npm,lock,node=self.fixture();cargo['workspace']['dependencies']['serde']='^1.0'
        with self.assertRaises(ValueError):module.review(cargo,npm,{},lock,{},node)

    def test_existing_checksum_cannot_change(self):
        cargo,npm,lock,node=self.fixture();old={'package':[{**lock['package'][0],'checksum':'b'*64}]}
        with self.assertRaises(ValueError):module.review(cargo,npm,old,lock,{},node)

    def test_unapproved_registry_is_refused(self):
        cargo,npm,lock,node=self.fixture();node['packages']['node_modules/playwright']['resolved']='https://untrusted.invalid/package'
        with self.assertRaises(ValueError):module.review(cargo,npm,{},lock,{},node)
