# JitRedeemRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**grant_id** | **str** | Only when the caller authenticates with the agent credential: the &#x60;grant_id&#x60; of the token response (the token&#39;s &#x60;jti&#x60;). Leave it out when the Authorization header carries the just-in-time token itself. | [optional] 
**call_sha256** | **str** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the grant is bound to a call. | [optional] 
**amount** | **str** | Amount of the call that is about to run, as a decimal string. Required when the grant carries an amount and is not bound to a call. | [optional] 
**currency** | **str** | ISO 4217 code of &#x60;amount&#x60;. | [optional] 

## Example

```python
from lumoauth_api_client.models.jit_redeem_request import JitRedeemRequest

# TODO update the JSON string below
json = "{}"
# create an instance of JitRedeemRequest from a JSON string
jit_redeem_request_instance = JitRedeemRequest.from_json(json)
# print the JSON string representation of the object
print(JitRedeemRequest.to_json())

# convert the object into a dict
jit_redeem_request_dict = jit_redeem_request_instance.to_dict()
# create an instance of JitRedeemRequest from a dict
jit_redeem_request_from_dict = JitRedeemRequest.from_dict(jit_redeem_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


