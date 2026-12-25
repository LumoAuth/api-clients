# AgentApprovalRedeemRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**call_sha256** | **str** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the approval is bound to a call. | [optional] 
**amount** | **str** | Amount of the call that is about to run. Required when the approval carries an amount and is not bound to a call. | [optional] 
**currency** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.agent_approval_redeem_request import AgentApprovalRedeemRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AgentApprovalRedeemRequest from a JSON string
agent_approval_redeem_request_instance = AgentApprovalRedeemRequest.from_json(json)
# print the JSON string representation of the object
print(AgentApprovalRedeemRequest.to_json())

# convert the object into a dict
agent_approval_redeem_request_dict = agent_approval_redeem_request_instance.to_dict()
# create an instance of AgentApprovalRedeemRequest from a dict
agent_approval_redeem_request_from_dict = AgentApprovalRedeemRequest.from_dict(agent_approval_redeem_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


