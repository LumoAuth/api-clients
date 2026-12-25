# AgentApprovalRedeemResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**redeemed** | **bool** |  | [optional] 
**agent_id** | **str** |  | [optional] 
**task_id** | **str** |  | [optional] 
**authorization_details** | **object** | What was approved; absent for a request without a structured action. | [optional] 
**call_sha256** | **str** |  | [optional] 
**amount** | **str** |  | [optional] 
**currency** | **str** |  | [optional] 
**use** | **int** |  | [optional] 
**max_uses** | **int** |  | [optional] 
**uses_remaining** | **int** |  | [optional] 
**expires_at** | **datetime** | Until when the remaining uses can be redeemed. | [optional] 

## Example

```python
from lumoauth_api_client.models.agent_approval_redeem_response import AgentApprovalRedeemResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AgentApprovalRedeemResponse from a JSON string
agent_approval_redeem_response_instance = AgentApprovalRedeemResponse.from_json(json)
# print the JSON string representation of the object
print(AgentApprovalRedeemResponse.to_json())

# convert the object into a dict
agent_approval_redeem_response_dict = agent_approval_redeem_response_instance.to_dict()
# create an instance of AgentApprovalRedeemResponse from a dict
agent_approval_redeem_response_from_dict = AgentApprovalRedeemResponse.from_dict(agent_approval_redeem_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


