# UpdateExternalUserIssuerRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | Pointer to **string** | A name for your own lists and the audit log, at most 100 characters. | [optional] 
**Jwks** | Pointer to **map[string]interface{}** | The public keys as a JSON Web Key Set (RSA and EC keys; a private or shared key is refused). Send null to use jwksUri or the metadata of the issuer instead. | [optional] 
**JwksUri** | Pointer to **NullableString** | The https address of the JSON Web Key Set. Used when jwks is null. When both are null the keys are read from the metadata of the issuer, and only when that document names the same issuer. | [optional] 
**Audiences** | Pointer to **[]string** | One to ten exact strings. The aud claim of a token must hold one of them. | [optional] 
**AuthorizedParties** | Pointer to **[]string** | Exact strings. When the list is not empty, the azp claim of a token must be one of them. | [optional] 
**RequiredClaims** | Pointer to [**[]CreateExternalUserIssuerRequestRequiredClaimsItem**](CreateExternalUserIssuerRequestRequiredClaimsItem.md) | At most five pairs {\&quot;claim\&quot;: …, \&quot;value\&quot;: …}. A token must carry each claim with exactly this text value. | [optional] 
**AgentIds** | Pointer to **[]string** | The agents of this organization that may exchange a token of this issuer. An empty list means that no agent can. Each agent needs \&quot;Act on behalf of users\&quot; switched on before it is added. | [optional] 
**Scopes** | Pointer to **[]string** | One to one hundred scope values in the form resource:action, without wildcards. An agent gets a scope only when its own capabilities cover it and this list names it. You can list only scopes that you may give to an agent yourself. | [optional] 
**MaxTokenAgeSeconds** | Pointer to **int32** | A token that was issued longer ago than this is refused: 60 to 3,600, default 600. | [optional] 
**TokenLifetimeSeconds** | Pointer to **int32** | The longest lifetime of a token that an agent gets: 60 to 3,600, default 900. | [optional] 
**MaxUsers** | Pointer to **int32** | The most accounts that this registration may create: 1 to 100,000, default 1,000. | [optional] 
**DisplayClaim** | Pointer to **NullableString** | null (default), email, name or preferred_username: one claim that is kept as text beside the user, marked as stated by the identity provider. It is never used to find or link an account. | [optional] 
**Enabled** | Pointer to **bool** | A JSON boolean. false: the token endpoint refuses every token of this issuer, and the tokens that agents hold for its users are ended. | [optional] 

## Methods

### NewUpdateExternalUserIssuerRequest

`func NewUpdateExternalUserIssuerRequest() *UpdateExternalUserIssuerRequest`

NewUpdateExternalUserIssuerRequest instantiates a new UpdateExternalUserIssuerRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewUpdateExternalUserIssuerRequestWithDefaults

`func NewUpdateExternalUserIssuerRequestWithDefaults() *UpdateExternalUserIssuerRequest`

NewUpdateExternalUserIssuerRequestWithDefaults instantiates a new UpdateExternalUserIssuerRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *UpdateExternalUserIssuerRequest) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *UpdateExternalUserIssuerRequest) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *UpdateExternalUserIssuerRequest) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *UpdateExternalUserIssuerRequest) HasName() bool`

HasName returns a boolean if a field has been set.

### GetJwks

`func (o *UpdateExternalUserIssuerRequest) GetJwks() map[string]interface{}`

GetJwks returns the Jwks field if non-nil, zero value otherwise.

### GetJwksOk

`func (o *UpdateExternalUserIssuerRequest) GetJwksOk() (*map[string]interface{}, bool)`

GetJwksOk returns a tuple with the Jwks field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJwks

`func (o *UpdateExternalUserIssuerRequest) SetJwks(v map[string]interface{})`

SetJwks sets Jwks field to given value.

### HasJwks

`func (o *UpdateExternalUserIssuerRequest) HasJwks() bool`

HasJwks returns a boolean if a field has been set.

### SetJwksNil

`func (o *UpdateExternalUserIssuerRequest) SetJwksNil(b bool)`

 SetJwksNil sets the value for Jwks to be an explicit nil

### UnsetJwks
`func (o *UpdateExternalUserIssuerRequest) UnsetJwks()`

UnsetJwks ensures that no value is present for Jwks, not even an explicit nil
### GetJwksUri

`func (o *UpdateExternalUserIssuerRequest) GetJwksUri() string`

GetJwksUri returns the JwksUri field if non-nil, zero value otherwise.

### GetJwksUriOk

`func (o *UpdateExternalUserIssuerRequest) GetJwksUriOk() (*string, bool)`

GetJwksUriOk returns a tuple with the JwksUri field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJwksUri

`func (o *UpdateExternalUserIssuerRequest) SetJwksUri(v string)`

SetJwksUri sets JwksUri field to given value.

### HasJwksUri

`func (o *UpdateExternalUserIssuerRequest) HasJwksUri() bool`

HasJwksUri returns a boolean if a field has been set.

### SetJwksUriNil

`func (o *UpdateExternalUserIssuerRequest) SetJwksUriNil(b bool)`

 SetJwksUriNil sets the value for JwksUri to be an explicit nil

### UnsetJwksUri
`func (o *UpdateExternalUserIssuerRequest) UnsetJwksUri()`

UnsetJwksUri ensures that no value is present for JwksUri, not even an explicit nil
### GetAudiences

`func (o *UpdateExternalUserIssuerRequest) GetAudiences() []string`

GetAudiences returns the Audiences field if non-nil, zero value otherwise.

### GetAudiencesOk

`func (o *UpdateExternalUserIssuerRequest) GetAudiencesOk() (*[]string, bool)`

GetAudiencesOk returns a tuple with the Audiences field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAudiences

`func (o *UpdateExternalUserIssuerRequest) SetAudiences(v []string)`

SetAudiences sets Audiences field to given value.

### HasAudiences

`func (o *UpdateExternalUserIssuerRequest) HasAudiences() bool`

HasAudiences returns a boolean if a field has been set.

### GetAuthorizedParties

`func (o *UpdateExternalUserIssuerRequest) GetAuthorizedParties() []string`

GetAuthorizedParties returns the AuthorizedParties field if non-nil, zero value otherwise.

### GetAuthorizedPartiesOk

`func (o *UpdateExternalUserIssuerRequest) GetAuthorizedPartiesOk() (*[]string, bool)`

GetAuthorizedPartiesOk returns a tuple with the AuthorizedParties field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuthorizedParties

`func (o *UpdateExternalUserIssuerRequest) SetAuthorizedParties(v []string)`

SetAuthorizedParties sets AuthorizedParties field to given value.

### HasAuthorizedParties

`func (o *UpdateExternalUserIssuerRequest) HasAuthorizedParties() bool`

HasAuthorizedParties returns a boolean if a field has been set.

### GetRequiredClaims

`func (o *UpdateExternalUserIssuerRequest) GetRequiredClaims() []CreateExternalUserIssuerRequestRequiredClaimsItem`

GetRequiredClaims returns the RequiredClaims field if non-nil, zero value otherwise.

### GetRequiredClaimsOk

`func (o *UpdateExternalUserIssuerRequest) GetRequiredClaimsOk() (*[]CreateExternalUserIssuerRequestRequiredClaimsItem, bool)`

GetRequiredClaimsOk returns a tuple with the RequiredClaims field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequiredClaims

`func (o *UpdateExternalUserIssuerRequest) SetRequiredClaims(v []CreateExternalUserIssuerRequestRequiredClaimsItem)`

SetRequiredClaims sets RequiredClaims field to given value.

### HasRequiredClaims

`func (o *UpdateExternalUserIssuerRequest) HasRequiredClaims() bool`

HasRequiredClaims returns a boolean if a field has been set.

### GetAgentIds

`func (o *UpdateExternalUserIssuerRequest) GetAgentIds() []string`

GetAgentIds returns the AgentIds field if non-nil, zero value otherwise.

### GetAgentIdsOk

`func (o *UpdateExternalUserIssuerRequest) GetAgentIdsOk() (*[]string, bool)`

GetAgentIdsOk returns a tuple with the AgentIds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentIds

`func (o *UpdateExternalUserIssuerRequest) SetAgentIds(v []string)`

SetAgentIds sets AgentIds field to given value.

### HasAgentIds

`func (o *UpdateExternalUserIssuerRequest) HasAgentIds() bool`

HasAgentIds returns a boolean if a field has been set.

### GetScopes

`func (o *UpdateExternalUserIssuerRequest) GetScopes() []string`

GetScopes returns the Scopes field if non-nil, zero value otherwise.

### GetScopesOk

`func (o *UpdateExternalUserIssuerRequest) GetScopesOk() (*[]string, bool)`

GetScopesOk returns a tuple with the Scopes field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetScopes

`func (o *UpdateExternalUserIssuerRequest) SetScopes(v []string)`

SetScopes sets Scopes field to given value.

### HasScopes

`func (o *UpdateExternalUserIssuerRequest) HasScopes() bool`

HasScopes returns a boolean if a field has been set.

### GetMaxTokenAgeSeconds

`func (o *UpdateExternalUserIssuerRequest) GetMaxTokenAgeSeconds() int32`

GetMaxTokenAgeSeconds returns the MaxTokenAgeSeconds field if non-nil, zero value otherwise.

### GetMaxTokenAgeSecondsOk

`func (o *UpdateExternalUserIssuerRequest) GetMaxTokenAgeSecondsOk() (*int32, bool)`

GetMaxTokenAgeSecondsOk returns a tuple with the MaxTokenAgeSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxTokenAgeSeconds

`func (o *UpdateExternalUserIssuerRequest) SetMaxTokenAgeSeconds(v int32)`

SetMaxTokenAgeSeconds sets MaxTokenAgeSeconds field to given value.

### HasMaxTokenAgeSeconds

`func (o *UpdateExternalUserIssuerRequest) HasMaxTokenAgeSeconds() bool`

HasMaxTokenAgeSeconds returns a boolean if a field has been set.

### GetTokenLifetimeSeconds

`func (o *UpdateExternalUserIssuerRequest) GetTokenLifetimeSeconds() int32`

GetTokenLifetimeSeconds returns the TokenLifetimeSeconds field if non-nil, zero value otherwise.

### GetTokenLifetimeSecondsOk

`func (o *UpdateExternalUserIssuerRequest) GetTokenLifetimeSecondsOk() (*int32, bool)`

GetTokenLifetimeSecondsOk returns a tuple with the TokenLifetimeSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTokenLifetimeSeconds

`func (o *UpdateExternalUserIssuerRequest) SetTokenLifetimeSeconds(v int32)`

SetTokenLifetimeSeconds sets TokenLifetimeSeconds field to given value.

### HasTokenLifetimeSeconds

`func (o *UpdateExternalUserIssuerRequest) HasTokenLifetimeSeconds() bool`

HasTokenLifetimeSeconds returns a boolean if a field has been set.

### GetMaxUsers

`func (o *UpdateExternalUserIssuerRequest) GetMaxUsers() int32`

GetMaxUsers returns the MaxUsers field if non-nil, zero value otherwise.

### GetMaxUsersOk

`func (o *UpdateExternalUserIssuerRequest) GetMaxUsersOk() (*int32, bool)`

GetMaxUsersOk returns a tuple with the MaxUsers field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxUsers

`func (o *UpdateExternalUserIssuerRequest) SetMaxUsers(v int32)`

SetMaxUsers sets MaxUsers field to given value.

### HasMaxUsers

`func (o *UpdateExternalUserIssuerRequest) HasMaxUsers() bool`

HasMaxUsers returns a boolean if a field has been set.

### GetDisplayClaim

`func (o *UpdateExternalUserIssuerRequest) GetDisplayClaim() string`

GetDisplayClaim returns the DisplayClaim field if non-nil, zero value otherwise.

### GetDisplayClaimOk

`func (o *UpdateExternalUserIssuerRequest) GetDisplayClaimOk() (*string, bool)`

GetDisplayClaimOk returns a tuple with the DisplayClaim field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDisplayClaim

`func (o *UpdateExternalUserIssuerRequest) SetDisplayClaim(v string)`

SetDisplayClaim sets DisplayClaim field to given value.

### HasDisplayClaim

`func (o *UpdateExternalUserIssuerRequest) HasDisplayClaim() bool`

HasDisplayClaim returns a boolean if a field has been set.

### SetDisplayClaimNil

`func (o *UpdateExternalUserIssuerRequest) SetDisplayClaimNil(b bool)`

 SetDisplayClaimNil sets the value for DisplayClaim to be an explicit nil

### UnsetDisplayClaim
`func (o *UpdateExternalUserIssuerRequest) UnsetDisplayClaim()`

UnsetDisplayClaim ensures that no value is present for DisplayClaim, not even an explicit nil
### GetEnabled

`func (o *UpdateExternalUserIssuerRequest) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *UpdateExternalUserIssuerRequest) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *UpdateExternalUserIssuerRequest) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *UpdateExternalUserIssuerRequest) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


