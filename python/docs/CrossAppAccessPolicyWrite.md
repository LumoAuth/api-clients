# CrossAppAccessPolicyWrite

Fields of POST /admin/cross-app-access/policies (clientId and targetAudience are required there) and PATCH /admin/cross-app-access/policies/{policyId} (only the fields that are sent change). An unknown field is refused.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_id** | **str** | client_id of one of the organization&#39;s clients. | [optional] 
**target_audience** | **str** | https issuer URL. One policy per client and target. | [optional] 
**target_client_id** | **str** | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional] 
**allowed_scopes** | **List[str]** |  | [optional] 
**active** | **bool** |  | [optional] [default to True]

## Example

```python
from lumoauth_api_client.models.cross_app_access_policy_write import CrossAppAccessPolicyWrite

# TODO update the JSON string below
json = "{}"
# create an instance of CrossAppAccessPolicyWrite from a JSON string
cross_app_access_policy_write_instance = CrossAppAccessPolicyWrite.from_json(json)
# print the JSON string representation of the object
print(CrossAppAccessPolicyWrite.to_json())

# convert the object into a dict
cross_app_access_policy_write_dict = cross_app_access_policy_write_instance.to_dict()
# create an instance of CrossAppAccessPolicyWrite from a dict
cross_app_access_policy_write_from_dict = CrossAppAccessPolicyWrite.from_dict(cross_app_access_policy_write_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


