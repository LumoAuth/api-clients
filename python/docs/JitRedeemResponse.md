# JitRedeemResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | **bool** |  | [optional] 
**grant_id** | **str** |  | [optional] 
**agent_id** | **str** |  | [optional] 
**task_id** | **str** |  | [optional] 
**authorization_details** | **object** | What was approved. | [optional] 
**call_sha256** | **str** |  | [optional] 
**amount** | **str** |  | [optional] 
**currency** | **str** |  | [optional] 
**use** | **int** | Number of this use, counted from 1. | [optional] 
**max_uses** | **int** | Absent for a grant without a use count. | [optional] 
**uses_remaining** | **int** | Absent for a grant without a use count. | [optional] 
**expires_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.jit_redeem_response import JitRedeemResponse

# TODO update the JSON string below
json = "{}"
# create an instance of JitRedeemResponse from a JSON string
jit_redeem_response_instance = JitRedeemResponse.from_json(json)
# print the JSON string representation of the object
print(JitRedeemResponse.to_json())

# convert the object into a dict
jit_redeem_response_dict = jit_redeem_response_instance.to_dict()
# create an instance of JitRedeemResponse from a dict
jit_redeem_response_from_dict = JitRedeemResponse.from_dict(jit_redeem_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


