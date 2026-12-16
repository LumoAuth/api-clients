# CrossAppAccessPolicy

Lets one client obtain identity assertions for one authorization server.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  | 
**client_id** | **str** | client_id of the requesting client in this organization. | 
**target_audience** | **str** | Issuer URL of the target authorization server. | 
**target_client_id** | **str** | The client ID that this client has at the target; the client_id of the assertions. | 
**allowed_scopes** | **List[str]** | The most that an assertion may carry; [] &#x3D; no scopes. | 
**active** | **bool** |  | 
**created_at** | **datetime** |  | 

## Example

```python
from lumoauth_api_client.models.cross_app_access_policy import CrossAppAccessPolicy

# TODO update the JSON string below
json = "{}"
# create an instance of CrossAppAccessPolicy from a JSON string
cross_app_access_policy_instance = CrossAppAccessPolicy.from_json(json)
# print the JSON string representation of the object
print(CrossAppAccessPolicy.to_json())

# convert the object into a dict
cross_app_access_policy_dict = cross_app_access_policy_instance.to_dict()
# create an instance of CrossAppAccessPolicy from a dict
cross_app_access_policy_from_dict = CrossAppAccessPolicy.from_dict(cross_app_access_policy_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


