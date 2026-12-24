# Import the object saver - Purpose: Python's own saver writes the instruction stream
import pickle
# Import the archive writer - Purpose: A saved checkpoint is an archive
import zipfile
# Import the stream buffer - Purpose: Save into memory
import io
# Import the ordered dictionary - Purpose: Model states use it
import collections
# Import the module tools - Purpose: Stand in for PyTorch, which is not needed
import sys, types, pathlib


# Define a stand in storage block - Purpose: Saved by reference, as PyTorch does
class Storage:
    # Hold nothing - Purpose: Only its identity matters
    pass


# Define the stand in tensor builder - Purpose: Only its name is written to the stream
def _rebuild_tensor_v2(*arguments):
    # Do nothing - Purpose: It is never called
    return None


# Create the stand in modules - Purpose: The saver records names under torch
torch, utilities = types.ModuleType("torch"), types.ModuleType("torch._utils")
# Register them - Purpose: The saver imports by name
sys.modules.update({"torch": torch, "torch._utils": utilities})
# Give the builder its PyTorch name - Purpose: Match a real stream
_rebuild_tensor_v2.__module__, utilities._rebuild_tensor_v2 = "torch._utils", _rebuild_tensor_v2


# Define a stand in tensor - Purpose: It saves itself the way a tensor does
class Tensor:
    # Keep the shape - Purpose: Written into the stream
    def __init__(self, *shape):
        # Store the shape - Purpose: Used when saving
        self.shape = shape

    # Describe how to rebuild - Purpose: A call with a storage, offset, shape, and stride
    def __reduce__(self):
        # Return the call - Purpose: Same argument order as PyTorch
        return _rebuild_tensor_v2, (Storage(), 0, self.shape, (1,) * len(self.shape), False, collections.OrderedDict())


# Define a saver that writes storages by reference - Purpose: As PyTorch does
class Saver(pickle.Pickler):
    # Name a storage instead of writing it - Purpose: The data lives in another entry
    def persistent_id(self, item):
        # Answer for storages only - Purpose: Everything else is written normally
        return ("storage", "FloatStorage", "0", "cpu", 4) if isinstance(item, Storage) else None


# Build a checkpoint shaped like a real training save - Purpose: Nested keys, tensors, and counters
checkpoint = {
    # Add the model - Purpose: Two tensors
    "model": collections.OrderedDict([("layer.weight", Tensor(3, 2)), ("layer.bias", Tensor(3))]),
    # Add the optimizer - Purpose: State and settings
    "optimizer": {"state": {0: {"step": Tensor(), "exp_avg": Tensor(3, 2)}}, "param_groups": [{"lr": 0.1, "betas": (0.9, 0.999), "params": [0, 1]}]},
    # Add an empty schedule - Purpose: It must be marked empty
    "scheduler": {},
    # Add the counter - Purpose: A plain number
    "step": 5000,
}

# Write one fixture per protocol - Purpose: PyTorch writes protocol two, and newer ones may appear
for protocol in (2, 4):
    # Save into memory - Purpose: Get the stream
    stream = io.BytesIO()
    # Save the checkpoint - Purpose: With storage references
    Saver(stream, protocol=protocol).dump(checkpoint)
    # Open the archive beside this script - Purpose: The test reads it
    with zipfile.ZipFile(pathlib.Path(__file__).with_name(f"protocol_{protocol}.pt"), "w") as archive:
        # Write the stream entry with a fixed date - Purpose: The same bytes every time
        archive.writestr(zipfile.ZipInfo("archive/data.pkl"), stream.getvalue())
