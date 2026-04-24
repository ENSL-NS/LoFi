import pickle
import onnxmltools
from skl2onnx import convert_sklearn
import argparse, os


parser = argparse.ArgumentParser()
parser.add_argument('--path', help= 'path of the model')
parser.add_argument('--output', help= 'Converted model path')
args = parser.parse_args()

with open(args.path, "rb") as f:
    model = pickle.load(f)

from skl2onnx.common.data_types import FloatTensorType
if not hasattr(model, "predict"):
    raise ValueError("Loaded model is not a valid DecisionTreeClassifier.")

initial_type = [("input", FloatTensorType([None, model.n_features_in_]))]
onnx_model = convert_sklearn(model, initial_types=initial_type,options={'zipmap': False})
onnx_file = args.output
with open(onnx_file, "wb") as f:
    f.write(onnx_model.SerializeToString())
