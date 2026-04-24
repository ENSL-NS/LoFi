import numpy as np
import pandas as pd
from sklearn.model_selection import train_test_split
from sklearn.preprocessing import StandardScaler
from sklearn.tree import DecisionTreeClassifier
from sklearn.ensemble import RandomForestClassifier
from sklearn.model_selection import GridSearchCV
from sklearn.metrics import accuracy_score
import sys
import pickle 
import argparse, os

parser = argparse.ArgumentParser()
parser.add_argument('--path', help= 'path to dataset')
parser.add_argument('--nb_pkt', help= 'number of packet used')

args = parser.parse_args()

features_name = []
data = []  
target = []
nb_pkt = int(args.nb_pkt)
with open(args.path) as f:
    lines = f.readlines()
    max_val = lines[0].split(",").index(f"pkt_{nb_pkt-1}_udp_cksum_15")+1
    to_remove = [lines[0].split(",").index(f"pkt_{i}_rts") for i in range(0,nb_pkt)]
    features_name = lines[0].split(",")[1:max_val]
    for val in reversed(to_remove):
            features_name.pop(val-1)
    for line in lines[1:]:
        array_data = line.split(",")[1:max_val]
        for val in reversed(to_remove):
            array_data.pop(val-1)
        data.append([int(val) for val in array_data])
        target.append(1 if line.split(",")[-1].strip() == "netflix" else 0)

data_train, data_test, target_train, target_test = train_test_split(data, target, test_size=0.2)

param_grid = {
    'max_depth': [2, 4, 6, 8, 10],
    'min_samples_split': [2, 5, 10],
    'min_samples_leaf': [1, 2, 5],
    'max_leaf_nodes': [None, 5, 10, 20]
}


dt_model = DecisionTreeClassifier(**{'max_depth': 10, 'max_leaf_nodes': None, 'min_samples_leaf': 1, 'min_samples_split': 2})
dt_model.fit(data_train, target_train)
filename = f"DT_{nb_pkt}.pymodel"
pickle.dump(dt_model, open(filename, 'wb')) 

importance_df = pd.DataFrame({
    'Feature':  features_name,
    'Importance': dt_model.feature_importances_
}).sort_values(by='Importance', ascending=False)
with open(f"DT_{nb_pkt}.features", "w") as f:
    print(importance_df.to_string(header=False,index=False), file=f)


rf_model = RandomForestClassifier(**{'max_depth': 8, 'max_leaf_nodes': 20, 'min_samples_split': 5, 'n_estimators': 10})
rf_model.fit(data_train, target_train)
importance_rf = pd.DataFrame({
    'Feature':  features_name,
    'Importance': rf_model.feature_importances_
}).sort_values(by='Importance', ascending=False)

with open(f"RF_{nb_pkt}.features", "w") as f:
    print(importance_rf.to_string(header=False,index=False), file=f)

filename = f"RF_{nb_pkt}.pymodel"
pickle.dump(rf_model, open(filename, 'wb'))
target_pred_dt = dt_model.predict(data_test)
target_pred_rf = rf_model.predict(data_test)

accuracy_dt = accuracy_score(target_test, target_pred_dt)
accuracy_rf = accuracy_score(target_test, target_pred_rf)

print(f"\"DT {nb_pkt}\": {accuracy_dt:.4f}")
print(f"\"RF {nb_pkt}\": {accuracy_rf:.4f}")
