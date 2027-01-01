# CreateExternalUserIssuerRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **str** | A name for your own lists and the audit log, at most 100 characters. | 
**issuer** | **str** | The iss value of the tokens: an https address without query or fragment, at most 255 characters. It is compared with a token character for character and cannot be changed later. An issuer of LumoAuth itself is refused. | 
**jwks** | **object** | The public keys as a JSON Web Key Set (RSA and EC keys; a private or shared key is refused). Send null to use jwksUri or the metadata of the issuer instead. | [optional] 
**jwks_uri** | **str** | The https address of the JSON Web Key Set. Used when jwks is null. When both are null the keys are read from the metadata of the issuer, and only when that document names the same issuer. | [optional] 
**audiences** | **List[str]** | One to ten exact strings. The aud claim of a token must hold one of them. | 
**authorized_parties** | **List[str]** | Exact strings. When the list is not empty, the azp claim of a token must be one of them. | [optional] 
**required_claims** | [**List[CreateExternalUserIssuerRequestRequiredClaimsItem]**](CreateExternalUserIssuerRequestRequiredClaimsItem.md) | At most five pairs {\&quot;claim\&quot;: …, \&quot;value\&quot;: …}. A token must carry each claim with exactly this text value. | [optional] 
**agent_ids** | **List[str]** | The agents of this organization that may exchange a token of this issuer. An empty list means that no agent can. Each agent needs \&quot;Act on behalf of users\&quot; switched on before it is added. | [optional] 
**scopes** | **List[str]** | One to one hundred scope values in the form resource:action, without wildcards. An agent gets a scope only when its own capabilities cover it and this list names it. You can list only scopes that you may give to an agent yourself. | 
**max_token_age_seconds** | **int** | A token that was issued longer ago than this is refused: 60 to 3,600, default 600. | [optional] 
**token_lifetime_seconds** | **int** | The longest lifetime of a token that an agent gets: 60 to 3,600, default 900. | [optional] 
**max_users** | **int** | The most accounts that this registration may create: 1 to 100,000, default 1,000. | [optional] 
**display_claim** | **str** | null (default), email, name or preferred_username: one claim that is kept as text beside the user, marked as stated by the identity provider. It is never used to find or link an account. | [optional] 
**enabled** | **bool** | A JSON boolean. false: the token endpoint refuses every token of this issuer, and the tokens that agents hold for its users are ended. | [optional] 

## Example

```python
from lumoauth_api_client.models.create_external_user_issuer_request import CreateExternalUserIssuerRequest

# TODO update the JSON string below
json = "{}"
# create an instance of CreateExternalUserIssuerRequest from a JSON string
create_external_user_issuer_request_instance = CreateExternalUserIssuerRequest.from_json(json)
# print the JSON string representation of the object
print(CreateExternalUserIssuerRequest.to_json())

# convert the object into a dict
create_external_user_issuer_request_dict = create_external_user_issuer_request_instance.to_dict()
# create an instance of CreateExternalUserIssuerRequest from a dict
create_external_user_issuer_request_from_dict = CreateExternalUserIssuerRequest.from_dict(create_external_user_issuer_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


