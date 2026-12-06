import { fail, redirect } from "@sveltejs/kit";

export const actions = {
	default: async ({ request }) => {
		const formData = await request.formData();
		const title = formData.get("title")?.toString().trim();
		const artist = formData.get("artist")?.toString().trim();
		const discogs_uri = formData.get("discogs_uri")?.toString().trim();

		if (!title || !artist) {
			return fail(400, {
				error: "Title and artist are required.",
				data: { title, artist, discogs_uri },
			});
		}

		// Insert into your DB here...
		// const newId = await db.insertRecord({ title, artist, discogs_uri });

		redirect(303, "/");
	},
};
